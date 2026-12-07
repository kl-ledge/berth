//! App bars: reserves a strip along the top or bottom edge of a screen for one window, so
//! that maximized windows stop beside it.
//!
//! An [`AppBar`] registers a window with `SHAppBarMessage`, sets its rectangle and
//! subclasses the window to forward what the system needs and to report the notices
//! the caller acts on. It does not decide the rectangle, the window's z-order or when to
//! hide the bar, and it never gives the window `WS_EX_TOOLWINDOW`: ManagedShell reports
//! that this style stops `WM_DPICHANGED` on Windows 11.
//! Source (`ABE_TOP`, `ABE_BOTTOM`):
//! <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars>

use std::cell::Cell;
use std::io;
use std::rc::Rc;

use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Shell::{
    DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass, ABE_BOTTOM, ABE_TOP, ABM_ACTIVATE,
    ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABM_WINDOWPOSCHANGED, ABN_FULLSCREENAPP,
    ABN_POSCHANGED, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, RegisterWindowMessageW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
    WINDOWPOS, WM_ACTIVATE, WM_NCDESTROY, WM_WINDOWPOSCHANGED, WM_WINDOWPOSCHANGING,
};

use crate::desktop_layer::{set_window_pos, WindowHandle};
use crate::monitors::rect_tuple;

/// Something the system told an app bar, that its owner may need to act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppBarNotice {
    /// The taskbar or another app bar on the same edge changed; the owner should call
    /// [`AppBar::set_rect`] again (`ABN_POSCHANGED`).
    PosChanged,
    /// A fullscreen application opened (`open == true`) or the last one closed
    /// (`ABN_FULLSCREENAPP`). The system does not say on which screen.
    FullscreenApp {
        /// Whether a fullscreen application is opening.
        open: bool,
    },
}

/// The screen edge an app bar sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The top edge (`ABE_TOP`).
    Top,
    /// The bottom edge (`ABE_BOTTOM`).
    Bottom,
}

impl Edge {
    /// The `uEdge` value of this edge.
    fn abe(self) -> u32 {
        match self {
            Edge::Top => ABE_TOP,
            Edge::Bottom => ABE_BOTTOM,
        }
    }
}

/// A window registered as an app bar on one edge of its screen.
///
/// Every method must run on the thread that owns the window: the subclass cannot be
/// installed or removed from another thread, which is also why the value is neither
/// `Send` nor `Sync`. Dropping it sends `ABM_REMOVE`, which releases the reserved space,
/// and removes the subclass.
/// Source: <https://learn.microsoft.com/windows/win32/controls/subclassing-overview>
pub struct AppBar {
    window: WindowHandle,
    edge: Edge,
    /// Shared with the installed subclass, which holds its own strong count (see
    /// [`Subclass::hooked`]), so dropping the bar never frees what a running
    /// [`subclass_proc`] reads.
    state: Rc<Subclass>,
}

/// What the subclass procedure needs; shared between [`AppBar`] and [`subclass_proc`].
struct Subclass {
    callback_message: u32,
    edge: Edge,
    on_notice: Box<dyn Fn(AppBarNotice)>,
    /// Whether the subclass is installed and owns one strong count of this `Rc`, given as
    /// its reference data by `Rc::into_raw`. Cleared by [`unhook`], on `Drop` or on
    /// `WM_NCDESTROY` (the handle is then dead and may be reused by another window, which
    /// `Drop` must leave alone).
    hooked: Cell<bool>,
    /// The origin the window was last placed on by [`AppBar::place`] (the granted
    /// rectangle's, through [`AppBar::set_rect`]); every move of the window is kept on it
    /// (see [`geometry::pinned_origin`]).
    origin: Cell<Option<(i32, i32)>>,
}

/// Identifies Berth's subclass among others on the same window.
const SUBCLASS_ID: usize = 0xBE27;

impl AppBar {
    /// Registers `window` as an app bar on `edge` (`ABM_NEW`) and subclasses it.
    /// `on_notice` runs on the window's thread, inside its window procedure.
    ///
    /// The bar reserves nothing until [`AppBar::reserve`] or [`AppBar::set_rect`] is called.
    ///
    /// # Requirements
    /// Call on the thread that owns `window`. Dropping the `AppBar` from inside
    /// `on_notice` is allowed.
    ///
    /// # Errors
    /// Fails when called from another thread, or when the callback message, the
    /// subclass or the registration cannot be made (`ABM_NEW` also refuses a window that
    /// is already registered).
    ///
    /// # Panics
    /// A panic inside `on_notice` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn register(
        window: WindowHandle,
        edge: Edge,
        on_notice: impl Fn(AppBarNotice) + 'static,
    ) -> io::Result<AppBar> {
        let bar = AppBar::subclass(window, edge, on_notice)?;
        bar.add()?;
        Ok(bar)
    }

    /// Subclasses `window` without registering it; [`AppBar::register`] does both.
    fn subclass(
        window: WindowHandle,
        edge: Edge,
        on_notice: impl Fn(AppBarNotice) + 'static,
    ) -> io::Result<AppBar> {
        let hwnd = window.hwnd();
        // SAFETY: no pointer arguments (the process id out-parameter is omitted).
        if unsafe { GetWindowThreadProcessId(hwnd, None) != GetCurrentThreadId() } {
            return Err(io::Error::other(
                "an app bar must be registered on its window's thread",
            ));
        }
        // SAFETY: static string.
        let callback_message = unsafe { RegisterWindowMessageW(w!("BerthAppBar")) };
        if callback_message == 0 {
            return Err(io::Error::last_os_error());
        }
        let state = Rc::new(Subclass {
            callback_message,
            edge,
            on_notice: Box::new(on_notice),
            hooked: Cell::new(false),
            origin: Cell::new(None),
        });
        let data = Rc::into_raw(Rc::clone(&state));
        // SAFETY: on the window's thread (checked above); `subclass_proc` matches
        // SUBCLASSPROC for the program's lifetime; `data` keeps its strong count until
        // `unhook` releases it.
        if !unsafe { SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, data as usize) }
            .as_bool()
        {
            let error = io::Error::last_os_error();
            // SAFETY: from Rc::into_raw above, never handed to Windows, released once.
            drop(unsafe { Rc::from_raw(data) });
            return Err(error);
        }
        state.hooked.set(true);
        Ok(AppBar {
            window,
            edge,
            state,
        })
    }

    /// Asks for `rect` = (x, y, width, height) in physical pixels on the bar's edge and
    /// returns what the system grants (`ABM_QUERYPOS` then `ABM_SETPOS`), without moving
    /// the window.
    ///
    /// `ABM_QUERYPOS` may move the inner side of the rectangle past the taskbar or another
    /// bar, and adjusts "purely by rectangle subtraction", so the requested thickness is put
    /// back before `ABM_SETPOS`. Physical pixels are what ManagedShell, YASB and Seelen UI
    /// pass; no documentation says so, and the lot 2 bench measures it.
    /// Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#setting-the-appbar-size-and-position>
    pub fn reserve(&self, rect: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
        let mut data = self.data();
        data.rc = to_rect(rect);
        self.send(ABM_QUERYPOS, &mut data);
        data.rc = keep_thickness(data.rc, rect.3, self.edge);
        self.send(ABM_SETPOS, &mut data);
        rect_tuple(&data.rc)
    }

    /// [`AppBar::reserve`]s `rect`, [`AppBar::place`]s the window on what the system grants
    /// and returns that rectangle.
    pub fn set_rect(&self, rect: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
        let granted = self.reserve(rect);
        self.place(granted);
        granted
    }

    /// Moves the window to `rect` = (x, y, width, height) in physical pixels; from then on
    /// the subclass keeps every other move of the window on that origin, since Windows
    /// moves an app bar out of the space it reserves (on its first show, and for a top bar
    /// when its reservation grows). Its size may still change. Used directly by a window
    /// narrower than its strip and placed apart from it, such as the dock.
    ///
    /// The window is moved twice: a move onto a monitor of another scale makes Windows
    /// send `WM_DPICHANGED`, on which the window library resizes the window to keep its
    /// logical size; the second move puts back the physical size, and changes nothing
    /// otherwise.
    /// Source: <https://learn.microsoft.com/windows/win32/hidpi/wm-dpichanged>
    pub fn place(&self, rect: (i32, i32, i32, i32)) {
        self.state.origin.set(Some((rect.0, rect.1)));
        for _ in 0..2 {
            set_window_pos(self.window, None, rect, SWP_NOACTIVATE | SWP_NOZORDER);
        }
    }

    /// Registers the window again (`ABM_REMOVE` then `ABM_NEW`), as needed after Explorer
    /// restarts and forgets every app bar. Ask for the strip again afterwards:
    /// [`AppBar::set_rect`], or [`AppBar::reserve`] for a window placed apart from its strip
    /// (its pinned origin is kept).
    ///
    /// # Errors
    /// Fails when `ABM_NEW` refuses the window.
    pub fn reregister(&self) -> io::Result<()> {
        self.send(ABM_REMOVE, &mut self.data());
        self.add()
    }

    fn add(&self) -> io::Result<()> {
        if self.send(ABM_NEW, &mut self.data()) == 0 {
            return Err(io::Error::other("ABM_NEW refused the window"));
        }
        Ok(())
    }

    fn data(&self) -> APPBARDATA {
        APPBARDATA {
            uCallbackMessage: self.state.callback_message,
            ..bar_data(self.window.hwnd(), self.edge)
        }
    }

    fn send(&self, message: u32, data: &mut APPBARDATA) -> usize {
        app_bar_message(message, data)
    }
}

impl Drop for AppBar {
    fn drop(&mut self) {
        if self.state.hooked.get() {
            // An app bar must be removed before its window is destroyed, or its space may
            // stay reserved.
            // Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#registration>
            self.send(ABM_REMOVE, &mut self.data());
            // On the window's thread: the value is not Send.
            unhook(self.window.hwnd(), &self.state);
        }
    }
}

/// Removes the subclass and releases its strong count, once.
///
/// `state` is the caller's own `Rc` (the bar's, or the one `subclass_proc` takes for its
/// call), so the value stays alive until this returns.
fn unhook(hwnd: HWND, state: &Rc<Subclass>) {
    if state.hooked.replace(false) {
        // SAFETY: on the window's thread (both callers are); same procedure and id as
        // installed.
        let removed = unsafe { RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID) };
        // If the removal failed the subclass may still be installed and read its reference
        // data, so its count is leaked rather than released.
        if removed.as_bool() {
            // SAFETY: `Rc::as_ptr` gives the same pointer, with the same provenance, as the
            // `Rc::into_raw` that gave the subclass its count; `hooked` was true, so that
            // count was not released before; `state` keeps the value alive.
            unsafe { Rc::decrement_strong_count(Rc::as_ptr(state)) };
        }
    }
}

/// An APPBARDATA for `hwnd` on `edge`; the system always reads `cbSize` and `hWnd`.
fn bar_data(hwnd: HWND, edge: Edge) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uEdge: edge.abe(),
        ..Default::default()
    }
}

/// Reads the callback message's notification code (`wParam`) and argument (`lParam`).
/// `ABN_STATECHANGE` and `ABN_WINDOWARRANGE` are of no use to Berth and give `None`.
/// Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#appbar-notification-messages>
fn decode_notice(code: usize, lparam: isize) -> Option<AppBarNotice> {
    match u32::try_from(code).ok()? {
        ABN_POSCHANGED => Some(AppBarNotice::PosChanged),
        ABN_FULLSCREENAPP => Some(AppBarNotice::FullscreenApp { open: lparam != 0 }),
        _ => None,
    }
}

/// # Safety
/// Installed by [`AppBar::register`]; Windows calls it on the window's thread with a
/// pointer from `Rc::into_raw` as `data`, whose strong count lasts while the subclass is
/// installed.
unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let data = data as *const Subclass;
    // A count of our own for this call: `on_notice` may drop the bar, which removes the
    // subclass and releases its count, while this frame still reads the state.
    // SAFETY: see the function's contract above; the new count is released when `state`
    // goes out of scope.
    let state = unsafe {
        Rc::increment_strong_count(data);
        Rc::from_raw(data)
    };
    if msg == state.callback_message {
        if let Some(notice) = decode_notice(wparam.0, lparam.0) {
            (state.on_notice)(notice);
        }
        return LRESULT(0);
    }
    if msg == WM_WINDOWPOSCHANGING {
        // SAFETY: for this message `lParam` points to the WINDOWPOS of the coming change,
        // which the procedure may edit.
        // Source: <https://learn.microsoft.com/windows/win32/winmsg/wm-windowposchanging>
        let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
        let moves = !pos.flags.contains(SWP_NOMOVE);
        if let Some((x, y)) = geometry::pinned_origin(moves, state.origin.get()) {
            (pos.x, pos.y) = (x, y);
        }
    }
    // The system needs these two to keep autohide bars on the same edge in order.
    // Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#appbar-size-and-position>
    let forward = match msg {
        WM_ACTIVATE => Some(ABM_ACTIVATE),
        WM_WINDOWPOSCHANGED => Some(ABM_WINDOWPOSCHANGED),
        WM_NCDESTROY => {
            // The subclass must go before the window does.
            // Source: <https://learn.microsoft.com/windows/win32/controls/subclassing-overview>
            unhook(hwnd, &state);
            Some(ABM_REMOVE)
        }
        _ => None,
    };
    if let Some(message) = forward {
        app_bar_message(message, &mut bar_data(hwnd, state.edge));
    }
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

mod geometry;
mod message;
#[cfg(test)]
mod tests;

use geometry::{keep_thickness, to_rect};

pub(crate) use message::app_bar_message;
