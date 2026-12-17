//! The Network widget's source: download and upload rates over the physical cards, every
//! second, while a Network widget is shown or the status bubble shows the network
//! (`Core::wants`).
//!
//! Its data never outlives its measure: when nothing wants it any more, it drops it from
//! the snapshot ([`Publisher::clear`]), and a restart publishes only after a full step, so
//! the first value after a pause is a real measure of the last second.

use std::sync::Arc;
use std::time::{Duration, Instant};

use berth_core::bar::NetworkView;
use berth_core::meters::{counted, rates, History, IfSample, Link, NetworkData, NETWORK_KIND};
use tauri::Manager;

use super::{Publisher, Source};
use crate::app::Shared;

/// Time between two measures.
const STEP: Duration = Duration::from_secs(1);

/// Values kept for each curve (one minute).
const HISTORY: usize = 60;

/// Feeds the `network` widget and the status bubble; measures only while one wants it.
pub struct NetworkSource;

/// The counters of the cards that count.
fn samples() -> Vec<IfSample> {
    berth_shell::if_counters()
        .into_iter()
        .filter(|&(_, _, _, hardware, up)| counted(hardware, up))
        .map(|(luid, rx, tx, _, _)| IfSample { luid, rx, tx })
        .collect()
}

fn link_of(view: &NetworkView) -> Link {
    match view {
        NetworkView::Wired => Link::Wired,
        NetworkView::Wifi { .. } => Link::Wifi,
        NetworkView::Offline => Link::Offline,
        NetworkView::Unknown => Link::Unknown,
    }
}

impl Source for NetworkSource {
    fn kind(&self) -> &'static str {
        NETWORK_KIND
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        loop {
            publisher.wait_wanted();
            let mut down_history = History::new(HISTORY);
            let mut up_history = History::new(HISTORY);
            let mut prev = samples();
            let mut at = Instant::now();
            while publisher.wanted() {
                std::thread::sleep(STEP);
                let now = samples();
                let elapsed = at.elapsed();
                at = Instant::now();
                let (down, up) = rates(&prev, &now, elapsed);
                prev = now;
                down_history.push(down as f64);
                up_history.push(up as f64);
                let view = publisher.app().state::<Shared>().lock().network();
                let data = NetworkData {
                    link: link_of(&view),
                    name: berth_shell::connection_name(),
                    down,
                    up,
                    down_history: down_history.to_vec(),
                    up_history: up_history.to_vec(),
                };
                if let Ok(value) = serde_json::to_value(&data) {
                    publisher.publish(value);
                }
            }
            publisher.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_is_network() {
        assert_eq!(NetworkSource.kind(), "network");
    }

    #[test]
    fn every_view_maps_to_its_link() {
        assert_eq!(link_of(&NetworkView::Wifi { bars: 2 }), Link::Wifi);
        assert_eq!(link_of(&NetworkView::Wired), Link::Wired);
        assert_eq!(link_of(&NetworkView::Offline), Link::Offline);
        assert_eq!(link_of(&NetworkView::Unknown), Link::Unknown);
    }
}
