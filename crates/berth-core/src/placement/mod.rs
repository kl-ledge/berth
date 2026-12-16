//! Pure geometry for placing a window on a screen: keyboard places, drag
//! zones and mouse placement all resolve to the rectangles computed here.
//!
//! `thirds` cuts a zone in thirds along the screen's orientation; `zone`
//! decides where a window may go and what each place covers; `frame` converts
//! between visible frames and the outer rectangle Windows wants; `plan` ties
//! them together for one window; `step` says where a Win+arrow sends it;
//! `edges` says which place each screen edge gives a dragged window, `drop`
//! which place a pointer gives under Ctrl, `cells` cuts the free zone into the
//! pieces drawn under Ctrl, and `drag` follows one drag; `glide` eases a placed
//! window's rectangle to its zone (`Glide`, and `glides`: only under full
//! motion). Nothing here touches Windows or Tauri, and nothing moves a window.

mod cells;
mod drag;
mod drop;
mod edges;
mod frame;
mod glide;
mod plan;
mod step;
mod thirds;
mod zone;

pub use cells::{drop_cells, DropCell};
pub use drag::{cancelled, DragTracker, SHARED_EDGE_DWELL_MS};
pub use drop::{drop_zone, drop_zone_at, screen_at};
pub use edges::{edge_px, zone_at, DragZone};
pub use frame::{fixed_in, outer_for, screen_of};
pub use glide::{glides, Glide};
pub use plan::{place_frame, plan_move, Move, WindowState};
pub use step::{step, Direction, Step};
pub use thirds::Orientation;
pub use zone::{free_zone, margin_px, target_rect, PlaceKey};

#[cfg(test)]
pub(crate) mod fixtures {
    use crate::layout::{MonitorId, MonitorInfo, Rect};

    /// Primary screen at 125 %, dock strip not reserved in `work`.
    pub fn primary() -> MonitorInfo {
        MonitorInfo {
            id: MonitorId("primary".into()),
            bounds: Rect {
                x: 0,
                y: 0,
                w: 3840,
                h: 2160,
            },
            work: Rect {
                x: 0,
                y: 40,
                w: 3840,
                h: 2120,
            },
            dpi_scale: 1.25,
            primary: true,
        }
    }

    /// Portrait screen at 150 % left of the primary.
    pub fn portrait() -> MonitorInfo {
        MonitorInfo {
            id: MonitorId("portrait".into()),
            bounds: Rect {
                x: -2160,
                y: 0,
                w: 2160,
                h: 3840,
            },
            work: Rect {
                x: -2160,
                y: 48,
                w: 2160,
                h: 3792,
            },
            dpi_scale: 1.5,
            primary: false,
        }
    }

    /// Dock strip along the bottom of the primary screen.
    pub const DOCK: Rect = Rect {
        x: 0,
        y: 2075,
        w: 3840,
        h: 85,
    };
}
