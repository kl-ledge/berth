//! Each screen's brightness, from berth-shell's [`BrightnessWorker`] to the core and back.
//!
//! Every reading is stored in the core as a [`Brightness`] and published; the last raw
//! range of each screen is kept here, since a percentage from the view is written in the
//! screen's own scale. Screens are read at start, whenever the monitors change and when a
//! bar asks. Nothing here waits for a screen: the worker asks them on its own thread.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use berth_core::bar::{percent_of, raw_of, Brightness};
use berth_core::layout::MonitorId;
use berth_shell::{BrightnessReading, BrightnessWorker};
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::log;

/// The range `(min, max)` of each screen whose last reading was raw, by screen id.
#[derive(Default)]
struct Ranges(HashMap<String, (u32, u32)>);

impl Ranges {
    /// Keeps the range of a raw reading; a screen that no longer answers loses its range.
    fn record(&mut self, monitor: &str, reading: &BrightnessReading) {
        match *reading {
            BrightnessReading::Raw { min, max, .. } => {
                self.0.insert(monitor.to_owned(), (min, max));
            }
            BrightnessReading::Unsupported => {
                self.0.remove(monitor);
            }
        }
    }

    /// The raw value to write for `percent` on `monitor`, if its range is known.
    fn raw_for(&self, monitor: &str, percent: u8) -> Option<u32> {
        let &(min, max) = self.0.get(monitor)?;
        Some(raw_of(min, max, percent))
    }
}

/// The ranges, as app state; filled on the worker thread, read by the commands.
#[derive(Default)]
struct Known(Mutex<Ranges>);

/// Starts the worker, keeps it for the life of the app and reads `monitors`. When it
/// cannot start, the cause is logged and every screen shows as unsupported.
pub fn start(app: &AppHandle, monitors: impl IntoIterator<Item = MonitorId>) {
    app.manage(Known::default());
    let handle = app.clone();
    match BrightnessWorker::spawn(move |monitor, reading| on_read(&handle, monitor, reading)) {
        Ok(worker) => {
            app.manage(worker);
        }
        Err(e) => log::line(&format!("brightness: worker not started: {e}")),
    }
    read(app, monitors);
}

/// Asks for the brightness of `monitors`; the answers reach the core through the worker.
pub fn read(app: &AppHandle, monitors: impl IntoIterator<Item = MonitorId>) {
    if let Some(worker) = app.try_state::<BrightnessWorker>() {
        for monitor in monitors {
            worker.read(monitor.0);
        }
        return;
    }
    {
        let shared = app.state::<Shared>();
        let mut core = shared.lock();
        for monitor in monitors {
            core.set_brightness(&monitor, Brightness::Unsupported);
        }
    }
    sync_and_publish_later(app);
}

/// Sets `monitor` to `percent` (over 100 counts as 100), in its own scale; nothing
/// happens while its range is unknown (not read yet, or no answer).
pub fn set(app: &AppHandle, monitor: &MonitorId, percent: u8) {
    let raw = lock(&app.state::<Known>()).raw_for(&monitor.0, percent);
    if let (Some(raw), Some(worker)) = (raw, app.try_state::<BrightnessWorker>()) {
        worker.write(monitor.0.clone(), raw);
    }
}

/// Runs on the worker thread after each read and each write.
fn on_read(app: &AppHandle, monitor: String, reading: BrightnessReading) {
    lock(&app.state::<Known>()).record(&monitor, &reading);
    app.state::<Shared>()
        .lock()
        .set_brightness(&MonitorId(monitor), view_of(&reading));
    sync_and_publish_later(app);
}

/// The core's view of a reading.
fn view_of(reading: &BrightnessReading) -> Brightness {
    match *reading {
        BrightnessReading::Unsupported => Brightness::Unsupported,
        BrightnessReading::Raw { min, current, max } => Brightness::Level {
            percent: percent_of(min, current, max),
        },
    }
}

fn lock(known: &Known) -> std::sync::MutexGuard<'_, Ranges> {
    known.0.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raw_reading_becomes_a_level() {
        let reading = BrightnessReading::Raw {
            min: 20,
            current: 70,
            max: 120,
        };
        assert_eq!(view_of(&reading), Brightness::Level { percent: 50 });
    }

    #[test]
    fn unsupported_stays_unsupported() {
        assert_eq!(
            view_of(&BrightnessReading::Unsupported),
            Brightness::Unsupported
        );
    }

    #[test]
    fn a_percent_is_written_only_to_a_screen_read_raw() {
        let mut ranges = Ranges::default();
        assert_eq!(ranges.raw_for("a", 50), None);
        ranges.record(
            "a",
            &BrightnessReading::Raw {
                min: 0,
                current: 10,
                max: 200,
            },
        );
        assert_eq!(ranges.raw_for("a", 50), Some(100));
        assert_eq!(ranges.raw_for("a", 150), Some(200));
        ranges.record("a", &BrightnessReading::Unsupported);
        assert_eq!(ranges.raw_for("a", 50), None);
    }
}
