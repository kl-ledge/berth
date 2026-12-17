//! Pure calculations behind the System and Network widgets: CPU percent between two
//! readings, GPU load across per-process engine counters, byte rates over physical cards,
//! a bounded history, and the published data. The Windows reads live in `berth-shell`.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use serde::Serialize;

/// Cumulative CPU times as `GetSystemTimes` reports them (`kernel` includes `idle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    /// Time spent idle.
    pub idle: u64,
    /// Time spent in kernel mode, idle included.
    pub kernel: u64,
    /// Time spent in user mode.
    pub user: u64,
}

/// Share of busy time between two readings, 0 to 100; `None` when no time has passed.
pub fn cpu_percent(prev: CpuTimes, now: CpuTimes) -> Option<u8> {
    let total = now
        .kernel
        .saturating_sub(prev.kernel)
        .saturating_add(now.user.saturating_sub(prev.user));
    if total == 0 {
        return None;
    }
    let idle = now.idle.saturating_sub(prev.idle).min(total);
    let busy = total - idle;
    Some(((busy as f64 * 100.0 / total as f64).round() as u8).min(100))
}

/// Extracts the physical engine key (`luid_..._phys_..._eng_...`) from a Windows
/// `\GPU Engine(*)\Utilization Percentage` instance name, stripping the per-process
/// `pid_<N>_` prefix and any `_engtype_<...>` suffix.
fn gpu_engine_key(instance: &str) -> Option<&str> {
    let start = instance.find("luid_")?;
    let tail = &instance[start..];
    let key = tail
        .split_once("_engtype_")
        .map_or(tail, |(before, _)| before);
    (key.contains("_phys_") && key.contains("_eng_")).then_some(key)
}

/// Overall GPU utilization 0 to 100 from per-process `\GPU Engine(*)\Utilization Percentage`
/// readings: sums processes sharing the same adapter and physical engine, then takes the
/// busiest engine (matching Windows Task Manager). `None` when no valid engine sample was
/// read.
pub fn gpu_percent<S: AsRef<str>>(samples: &[(S, f64)]) -> Option<u8> {
    let mut totals: BTreeMap<&str, f64> = BTreeMap::new();
    for (instance, value) in samples {
        if !value.is_finite() || *value < 0.0 {
            continue;
        }
        let Some(key) = gpu_engine_key(instance.as_ref()) else {
            continue;
        };
        *totals.entry(key).or_insert(0.0) += *value;
    }
    let max = totals.values().copied().reduce(f64::max)?;
    Some((max.clamp(0.0, 100.0).round() as u8).min(100))
}

/// Whether a card counts toward the network rate: a physical card that is up; the app applies
/// it to the rows `berth_shell::if_counters` reports. Virtual
/// cards (WSL, Hyper-V) and the loopback are not hardware, and would double the count.
pub fn counted(hardware: bool, up: bool) -> bool {
    hardware && up
}

/// Byte counters of one network card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IfSample {
    /// Locally unique id of the card.
    pub luid: u64,
    /// Bytes received so far.
    pub rx: u64,
    /// Bytes sent so far.
    pub tx: u64,
}

/// Bytes per second `(down, up)` summed over the cards in both readings. A card missing
/// from `prev`, or whose counter went back, counts 0.
pub fn rates(prev: &[IfSample], now: &[IfSample], elapsed: Duration) -> (u64, u64) {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return (0, 0);
    }
    let (mut down, mut up) = (0u64, 0u64);
    for card in now {
        if let Some(before) = prev.iter().find(|p| p.luid == card.luid) {
            down = down.saturating_add(card.rx.saturating_sub(before.rx));
            up = up.saturating_add(card.tx.saturating_sub(before.tx));
        }
    }
    ((down as f64 / secs) as u64, (up as f64 / secs) as u64)
}

/// The last `cap` values pushed.
#[derive(Debug, Clone)]
pub struct History {
    cap: usize,
    values: VecDeque<f64>,
}

impl History {
    /// An empty history keeping at most `cap` values.
    pub fn new(cap: usize) -> History {
        History {
            cap,
            values: VecDeque::with_capacity(cap),
        }
    }

    /// Adds a value, dropping the oldest beyond the cap.
    pub fn push(&mut self, v: f64) {
        if self.cap == 0 {
            return;
        }
        if self.values.len() == self.cap {
            self.values.pop_front();
        }
        self.values.push_back(v);
    }

    /// The values, oldest first.
    pub fn to_vec(&self) -> Vec<f64> {
        self.values.iter().copied().collect()
    }
}

/// One drive shown by the System widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskData {
    /// Drive root, such as `"C:"`.
    pub root: String,
    /// Free bytes.
    pub free: u64,
    /// Total bytes.
    pub total: u64,
}

/// The second drive the System widget shows, after the system drive.
pub const DATA_DRIVE: &str = "D:";

/// The roots the System widget reads, in display order: the system drive, then
/// [`DATA_DRIVE`] unless it is the system drive.
pub fn drive_roots(system: &str) -> Vec<String> {
    let mut roots = vec![system.to_owned()];
    if !system.eq_ignore_ascii_case(DATA_DRIVE) {
        roots.push(DATA_DRIVE.to_owned());
    }
    roots
}

/// Data published to the System widget.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemData {
    /// CPU load 0 to 100; `None` before the second reading.
    pub cpu: Option<u8>,
    /// The last CPU readings.
    pub cpu_history: Vec<f64>,
    /// GPU load 0 to 100 (busiest physical engine); `None` before the second reading or without GPU counters.
    pub gpu: Option<u8>,
    /// The last GPU readings.
    pub gpu_history: Vec<f64>,
    /// Memory in use, bytes.
    pub mem_used: u64,
    /// Total memory, bytes.
    pub mem_total: u64,
    /// The drives that could be read: the system drive first, then `D:`.
    pub disks: Vec<DiskData>,
}

/// Kind of connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    /// Wi-Fi.
    Wifi,
    /// Cable.
    Wired,
    /// No internet.
    Offline,
    /// Not known.
    Unknown,
}

/// The Network widget's kind: its source publishes [`NetworkData`] under it, and the
/// status bubble wants it while it shows the network.
pub const NETWORK_KIND: &str = "network";

/// Data published to the Network widget.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkData {
    /// Kind of connection.
    pub link: Link,
    /// Network name, when there is one.
    pub name: Option<String>,
    /// Bytes per second received.
    pub down: u64,
    /// Bytes per second sent.
    pub up: u64,
    /// The last download rates.
    pub down_history: Vec<f64>,
    /// The last upload rates.
    pub up_history: Vec<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_percent_is_busy_time_over_total_time() {
        let a = CpuTimes {
            idle: 100,
            kernel: 150,
            user: 50,
        };
        let b = CpuTimes {
            idle: 160,
            kernel: 230,
            user: 70,
        }; // total +100, idle +60
        assert_eq!(cpu_percent(a, b), Some(40));
        assert_eq!(cpu_percent(a, a), None);
    }

    #[test]
    fn gpu_percent_sums_processes_per_engine_and_picks_the_busiest() {
        let samples = [
            ("pid_100_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 44.0),
            ("pid_200_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 34.0),
            ("pid_300_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 13.0),
            // Different engine on the same adapter: must not be added to 3D.
            ("pid_100_luid_0x0_0xA_phys_0_eng_2_engtype_Copy", 50.0),
            // Second adapter: independent from adapter A.
            ("pid_400_luid_0x0_0xB_phys_0_eng_0_engtype_3D", 60.0),
        ];
        assert_eq!(gpu_percent(&samples), Some(91));
    }

    #[test]
    fn gpu_percent_handles_edge_cases_and_invalid_samples() {
        assert_eq!(gpu_percent::<&str>(&[]), None);
        assert_eq!(gpu_percent(&[("unrelated", 50.0)]), None);
        assert_eq!(
            gpu_percent(&[
                ("pid_1_luid_0x0_0xA_phys_0_eng_0_engtype_", f64::NAN),
                ("pid_2_luid_0x0_0xA_phys_0_eng_0_engtype_3D", -5.0),
            ]),
            None
        );
        // Idle GPU still reports 0 %, not None; spaces and empty engtype parse cleanly.
        assert_eq!(
            gpu_percent(&[
                ("pid_1_luid_0x0_0xA_phys_0_eng_0_engtype_GDI Render", 0.0),
                ("pid_2_luid_0x0_0xA_phys_0_eng_1_engtype_", 0.0),
            ]),
            Some(0)
        );
        // Sums over 100 % clamp to 100.
        assert_eq!(
            gpu_percent(&[
                ("pid_1_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 70.0),
                ("pid_2_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 45.0),
            ]),
            Some(100)
        );
    }

    #[test]
    fn rates_ignore_new_cards_and_counters_that_went_back() {
        let prev = [
            IfSample {
                luid: 1,
                rx: 1_000,
                tx: 500,
            },
            IfSample {
                luid: 2,
                rx: 9_000,
                tx: 9_000,
            },
        ];
        let now = [
            IfSample {
                luid: 1,
                rx: 3_000,
                tx: 700,
            },
            IfSample {
                luid: 2,
                rx: 10,
                tx: 10,
            }, // reset
            IfSample {
                luid: 3,
                rx: 5_000_000,
                tx: 1,
            }, // new card
        ];
        assert_eq!(rates(&prev, &now, Duration::from_secs(2)), (1_000, 100));
    }

    #[test]
    fn history_keeps_the_last_cap_values() {
        let mut h = History::new(3);
        for v in [1.0, 2.0, 3.0, 4.0] {
            h.push(v);
        }
        assert_eq!(h.to_vec(), vec![2.0, 3.0, 4.0]);
    }

    #[test]
    fn the_system_drive_comes_first_then_d() {
        assert_eq!(drive_roots("C:"), vec!["C:", "D:"]);
        assert_eq!(drive_roots("d:"), vec!["d:"]);
    }

    #[test]
    fn system_data_json_matches_the_spec() {
        let d = SystemData {
            cpu: None,
            cpu_history: vec![],
            gpu: None,
            gpu_history: vec![],
            mem_used: 1,
            mem_total: 2,
            disks: vec![],
        };
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            serde_json::json!({
                "cpu": null,
                "cpuHistory": [],
                "gpu": null,
                "gpuHistory": [],
                "memUsed": 1,
                "memTotal": 2,
                "disks": []
            })
        );
    }

    #[test]
    fn only_physical_cards_that_are_up_count() {
        assert!(counted(true, true));
        assert!(!counted(false, true));
        assert!(!counted(true, false));
    }

    #[test]
    fn link_serializes_in_camel_case() {
        assert_eq!(serde_json::to_value(Link::Offline).unwrap(), "offline");
        assert_eq!(serde_json::to_value(Link::Unknown).unwrap(), "unknown");
    }

    #[test]
    fn network_data_json_matches_the_spec() {
        let d = NetworkData {
            link: Link::Wifi,
            name: None,
            down: 1,
            up: 2,
            down_history: vec![1.0],
            up_history: vec![],
        };
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            serde_json::json!({"link": "wifi", "name": null, "down": 1, "up": 2, "downHistory": [1.0], "upHistory": []})
        );
    }
}
