//! Per-monitor widget grid and placement rules.
//!
//! `grid` converts cells to physical pixels for one monitor; `place` decides
//! which cells a widget may occupy; `resolve` maps stored instances onto the
//! monitors that exist right now; `allowed` holds the sizes a widget may take.
//! Nothing here touches Windows or Tauri.

mod allowed;
mod grid;
mod place;
mod resolve;

pub use allowed::Allowed;
pub use grid::{window_margin, BadSize, Cell, Grid, Rect, Size, SHADOW_MARGIN};
pub use place::{
    first_free, fits, is_free, nearest_free, Instance, InstanceId, MonitorId, WidgetKind,
};
pub(crate) use resolve::shown_size;
pub use resolve::{grid_of, primary_of, resolve, MonitorInfo, Placed};
