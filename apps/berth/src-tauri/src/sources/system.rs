//! The System widget's source: CPU, GPU, memory, the system drive and `D:`, every 2 s.

use std::sync::Arc;
use std::time::Duration;

use berth_core::meters::{
    cpu_percent, drive_roots, gpu_percent, CpuTimes, DiskData, History, SystemData,
};

use super::{Publisher, Source};

/// Time between two measures.
const STEP: Duration = Duration::from_secs(2);

/// Values kept for the CPU and GPU curves (two minutes).
const HISTORY: usize = 60;

/// Feeds the `system` widget; measures only while a tile or bar widget of it is shown.
pub struct SystemSource;

fn read_cpu() -> Option<CpuTimes> {
    berth_shell::cpu_times().map(|(idle, kernel, user)| CpuTimes { idle, kernel, user })
}

/// CPU percent between two readings; `None` while either is missing.
fn cpu_between(prev: Option<CpuTimes>, now: Option<CpuTimes>) -> Option<u8> {
    cpu_percent(prev?, now?)
}

/// The drives of [`drive_roots`] that answer; a missing `D:` is left out.
fn read_disks() -> Vec<DiskData> {
    drive_roots(&berth_shell::system_drive())
        .into_iter()
        .filter_map(|root| {
            let (free, total) = berth_shell::disk_space(&root)?;
            Some(DiskData { root, free, total })
        })
        .collect()
}

impl Source for SystemSource {
    fn kind(&self) -> &'static str {
        "system"
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        loop {
            publisher.wait_wanted();
            let mut cpu_history = History::new(HISTORY);
            let mut gpu_history = History::new(HISTORY);
            let mut gpu_meter = berth_shell::GpuMeter::open();
            // No earlier reading yet: the first publish carries no CPU or GPU value, and
            // the next one is measured over a full step.
            let mut prev = None;
            while publisher.wanted() {
                let now = read_cpu();
                let cpu = cpu_between(prev, now);
                prev = now.or(prev);
                if let Some(percent) = cpu {
                    cpu_history.push(f64::from(percent));
                }
                let gpu = gpu_meter
                    .as_mut()
                    .and_then(berth_shell::GpuMeter::samples)
                    .and_then(|samples| gpu_percent(&samples));
                if let Some(percent) = gpu {
                    gpu_history.push(f64::from(percent));
                }
                let (mem_used, mem_total) = berth_shell::memory().unwrap_or((0, 0));
                let data = SystemData {
                    cpu,
                    cpu_history: cpu_history.to_vec(),
                    gpu,
                    gpu_history: gpu_history.to_vec(),
                    mem_used,
                    mem_total,
                    disks: read_disks(),
                };
                if let Ok(value) = serde_json::to_value(&data) {
                    publisher.publish(value);
                }
                std::thread::sleep(STEP);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_no_cpu_value_without_an_earlier_reading() {
        let t = |idle, kernel, user| Some(CpuTimes { idle, kernel, user });
        assert_eq!(cpu_between(None, t(1, 2, 3)), None);
        assert_eq!(cpu_between(t(1, 2, 3), None), None);
        assert_eq!(cpu_between(t(0, 0, 0), t(50, 100, 0)), Some(50));
    }

    #[test]
    fn the_kind_is_system() {
        assert_eq!(SystemSource.kind(), "system");
    }
}
