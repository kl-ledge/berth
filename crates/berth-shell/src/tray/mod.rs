//! The notification area: the icons applications register with `Shell_NotifyIcon`, read
//! through a spy window, and clicks sent back to them.
//!
//! The spy is a never-shown window of class `Shell_TrayWnd`, kept topmost so that
//! applications looking the tray up find it before Explorer's. It reads every icon message,
//! passes it on to Explorer, whose own notification area therefore keeps its icons, and
//! reports what changed. It does not draw icons, keep them across runs or decide where they
//! are shown. See ADR 0006.

mod click;
mod data;
mod identity;
mod notify;
mod relay;
mod restart;
mod spy;
mod sweep;
mod window;

use std::io;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;

use spy::{Request, WM_REQUESTS, WM_STOP};

/// An icon, named as its application names it: its window and its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrayIconId {
    /// The application window that receives the icon's clicks (a raw `HWND`).
    pub window: isize,
    /// The application's identifier of the icon (`uID`).
    pub uid: u32,
}

/// What is known of an icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayIconInfo {
    /// The icon.
    pub id: TrayIconId,
    /// The icon's GUID in registry form (`{XXXXXXXX-…}`), when the application gives one.
    pub guid: Option<String>,
    /// Full path of the owning application's executable; empty when Windows does not say.
    pub exe_path: String,
    /// The owning application's name: its executable's description, else its file name
    /// without extension; empty when Windows does not say which executable it is.
    pub app_name: String,
    /// The tooltip, without carriage returns; empty when there is none.
    pub tip: String,
    /// The image as PNG; `None` when the application gave none or it cannot be read.
    pub png: Option<Vec<u8>>,
    /// Whether the application shows the icon (`NIS_HIDDEN` not set).
    pub visible: bool,
    /// Whether a click can reach the application: it gave a callback message
    /// (`NIF_MESSAGE`). Explorer's own icons (volume, Bluetooth…) give none.
    pub clickable: bool,
}

/// A change of the notification area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayEvent {
    /// An icon appeared or changed; it carries everything known of it.
    Upsert(TrayIconInfo),
    /// An icon is gone.
    Remove(TrayIconId),
}

/// A click on an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayClick {
    /// Left button: usually opens the application.
    Left,
    /// Right button: usually opens its menu.
    Right,
    /// Left double click.
    Double,
}

/// The running notification area: a thread of its own and its spy window.
///
/// While it lives, applications send their icons to the spy, which passes every message on
/// to Explorer. Dropping it destroys the window and broadcasts `TaskbarCreated`, so that
/// the applications give their icons to Explorer alone again.
pub struct TrayHost {
    thread_id: u32,
    requests: Sender<Request>,
    thread: Option<JoinHandle<()>>,
}

impl TrayHost {
    /// Starts the tray thread and its spy window, then broadcasts `TaskbarCreated` so that
    /// every application sends its icons again. `on_event` runs on the tray thread, once
    /// per change.
    ///
    /// Do not drop the host from inside `on_event`: `Drop` joins the tray thread, which
    /// would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread or the spy window cannot be created.
    ///
    /// # Panics
    /// A panic inside `on_event` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn spawn(on_event: impl Fn(TrayEvent) + Send + 'static) -> io::Result<TrayHost> {
        let (requests, received) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-tray".into())
            .spawn(move || spy::run(Box::new(on_event), &received, &ready))?;
        match started.recv() {
            Ok(Ok(thread_id)) => Ok(TrayHost {
                thread_id,
                requests,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                let _ = thread.join();
                Err(io::Error::other("tray thread ended early"))
            }
        }
    }

    /// Sends `click` to the icon `id` as if the user clicked it at `at` (physical pixels),
    /// without waiting. An icon that is gone, or that never gave a callback message, is
    /// left alone.
    pub fn click(&self, id: TrayIconId, click: TrayClick, at: (i32, i32)) {
        self.request(Request::Click(id, click, at));
    }

    /// Marks the icons known now as from before an Explorer restart. Call it as soon as the
    /// restart is seen, before the applications answer Explorer's own `TaskbarCreated`.
    pub fn mark_restart(&self) {
        self.request(Request::MarkRestart);
    }

    /// Broadcasts `TaskbarCreated` so that the applications send their icons again, then,
    /// 5 s later, removes ([`TrayEvent::Remove`]) the icons no application sent since
    /// [`TrayHost::mark_restart`] (or since this call, without one). An icon sent only to
    /// Explorer's own broadcast is kept: some applications answer only the first.
    pub fn recollect(&self) {
        self.request(Request::Recollect);
    }

    fn request(&self, request: Request) {
        if self.requests.send(request).is_ok() {
            self.post(WM_REQUESTS);
        }
    }

    fn post(&self, message: u32) {
        // SAFETY: posting to a thread id touches no memory of ours; if the thread has
        // ended, the call fails.
        let _ = unsafe { PostThreadMessageW(self.thread_id, message, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for TrayHost {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.post(WM_STOP);
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod restart_tests;
#[cfg(test)]
mod tests;
