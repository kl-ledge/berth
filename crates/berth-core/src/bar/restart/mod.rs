//! Pure rules of an Explorer restart for the notification area.
//!
//! Which icons a restart left behind, which call names an icon, and whether a
//! later call may keep the entry already stored for a window handle. No window,
//! no process and no clock: the caller passes what it measured.
//!
//! Nothing here logs, broadcasts or drops an icon. That stays in `berth-shell`.

mod rules;
mod sweep;

pub use rules::{
    early_re_adds, identity, restart_call_line, reuses_entry, stale, Known, RestartCall,
    EARLY_WINDOW_MS, RESTART_CALL_LOG_CAP,
};
pub use sweep::{Phase, Sweep, Swept};

/// An icon, named as its application names it: its window and its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconId {
    /// The application window that receives the icon's clicks (a raw `HWND`).
    pub window: isize,
    /// The application's identifier of the icon (`uID`).
    pub uid: u32,
}

/// What a `Shell_NotifyIcon` call asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    /// `NIM_ADD`: the icon is created with these fields.
    Add,
    /// `NIM_MODIFY` or `NIM_SETVERSION`: the icon exists with these fields.
    Modify,
    /// `NIM_DELETE`: the icon is gone.
    Remove,
}
