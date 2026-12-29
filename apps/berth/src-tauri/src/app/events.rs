//! The system events the shell's listener reports, applied to the core and the windows:
//! screens, the foreground (which may close the bar's panel), menus, the taskbar's
//! windows, fullscreen windows and Explorer restarts. It runs on the listener thread and
//! never waits on the main thread.

use std::sync::atomic::Ordering;

use berth_core::bar::{Observation, WindowId};
use berth_core::layout::MonitorId;
use berth_shell::{ShellEvent, WindowHandle};
use tauri::{AppHandle, Manager};

use super::{catchup, current_monitors, sync_and_publish_later, Shared};
use crate::bar;
use crate::bar::hold::{self, Seen};
use crate::brightness;
use crate::dock;
use crate::foreground;
use crate::front;
use crate::menu;
use crate::panel;
use crate::taskbar;
use crate::whats_new;
use crate::windows::Tiles;

/// Reacts to a system event; runs on the listener thread.
pub(super) fn on_event(app: &AppHandle, event: ShellEvent) {
    // First, and never waiting: « Fenêtre qui le touche » reads the window in front again.
    if bar::front_rect::follows(&event) {
        bar::front_rect::wake();
    }
    let shared = app.state::<Shared>();
    match event {
        ShellEvent::DisplaysChanged => {
            // Its dock may be gone, or the primary one now, whose « Fermer » closes every window.
            menu::later(app, menu::close);
            // Places the tiles only once the strips are out of the work area.
            catchup::settle_monitors(app);
            let ids: Vec<MonitorId> = current_monitors().iter().map(|m| m.id.clone()).collect();
            // A screen that came back, or changed mode, may answer DDC/CI differently.
            brightness::read(app, ids);
            // Windows moves the windows of a screen that went away, some after this event.
            dock::running::refresh_and_settle(app);
        }
        ShellEvent::ForegroundChanged {
            window, own: true, ..
        } => {
            hold::seen(
                app,
                Seen::Foreground {
                    own: true,
                    pid: None,
                },
            );
            // After the hold: a tray menu that ended may give the panel the foreground back.
            panel::later(app, panel::foreground_changed);
            front::own_later(app, window, berth_shell::secondary_button_down());
            // Last: it may read an application's executable.
            foreground::own(app);
        }
        ShellEvent::ForegroundChanged {
            window,
            desktop,
            fullscreen_on,
            ..
        } => {
            let pid = berth_shell::window_process(window);
            hold::seen(app, Seen::Foreground { own: false, pid });
            panel::later(app, panel::foreground_changed);
            crate::placement::front_changed(window);
            observe(app, window, fullscreen_on);
            front::foreign_later(app, window);
            menu::later(app, |app| menu::foreground_changed(app, false));
            shared.desktop_in_front.store(desktop, Ordering::SeqCst);
            berth_shell::set_layer(&app.state::<Tiles>().all(), desktop);
            dock::running::refresh(app);
            // Last: it reads the application's executable.
            foreground::foreign(app, window, desktop);
        }
        // At every step of a drag; `bar::front_rect`, above, reads it too.
        ShellEvent::ForegroundMoved { window } => dock::running::moved(app, window),
        ShellEvent::MenuEnded => hold::seen(app, Seen::MenuEnded),
        ShellEvent::Attention { window } => dock::running::attention(app, window),
        // Windows may end the process as soon as this returns.
        ShellEvent::SessionEnding => taskbar::session_ending(app),
        ShellEvent::WindowObserved { window, covers } => observe(app, window, covers),
        ShellEvent::WindowsChanged => {
            dock::running::refresh(app);
            foreground::recheck(app);
        }
        ShellEvent::ExplorerRestarted => {
            // Before the bars are registered again: a display event in between must
            // not place the tiles from the work area that still covers the strips.
            catchup::strips_reserving(app);
            taskbar::explorer_restarted(app);
            shared.desktop_in_front.store(false, Ordering::SeqCst);
            berth_shell::set_layer(&app.state::<Tiles>().all(), false);
        }
    }
}

/// Tells the core what `window` covers, and where the window in front is maximized
/// (`window` is not always the one in front); syncs and publishes only when that shows or
/// hides a bar or the dock, since a foreground change is observed too and most change
/// nothing. Once no fullscreen window holds it back, a pending « Quoi de neuf » window
/// opens.
fn observe(app: &AppHandle, window: WindowHandle, covers: Option<String>) {
    let observation = Observation {
        window: WindowId(window.0),
        covers: covers.map(MonitorId),
        // The window in front, not necessarily the one observed; read before the lock,
        // as no Win32 call runs under it.
        maximized_on: bar::maximized_in_front(),
    };
    let shared = app.state::<Shared>();
    let (changed, whats_new_due) = {
        let mut core = shared.lock();
        let before = (core.bar_layout(), core.dock_layouts());
        core.observe_window(observation);
        (
            (core.bar_layout(), core.dock_layouts()) != before,
            core.whats_new_due().is_some(),
        )
    };
    if changed {
        sync_and_publish_later(app);
    }
    if whats_new_due && !whats_new::shown() {
        whats_new::try_open_later(app);
    }
}
