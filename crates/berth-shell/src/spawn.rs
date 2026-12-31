//! One launch at a time. A process inherits every handle that can be inherited when it is
//! created, whoever made it: without this lock, `wsl.exe` or the guard could take the end of
//! a widget's pipe, and hold it open.
//!
//! Source: <https://learn.microsoft.com/windows/win32/procthread/inheritance>

use std::io;
use std::process::{Child, Command};
use std::sync::{Mutex, MutexGuard, PoisonError};

static LAUNCHING: Mutex<()> = Mutex::new(());

/// Held from the creation of an inheritable handle until it is closed.
pub(crate) fn launching() -> MutexGuard<'static, ()> {
    LAUNCHING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts `command`. Every process that Berth starts with [`Command`] goes through here.
///
/// # Errors
/// Those of [`Command::spawn`].
pub fn spawn(command: &mut Command) -> io::Result<Child> {
    let _launching = launching();
    command.spawn()
}
