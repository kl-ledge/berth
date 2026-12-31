//! Resizing a tile by its corner: the size the pointer asks for, and the drop.
//!
//! Unlike [`Core::resize`], which finds room elsewhere, the corner never moves the tile: a
//! size without room at its cell is refused.

use serde::Serialize;

use crate::layout::{fits, is_free, Cell, Grid, InstanceId, MonitorInfo, Rect, Size};

use super::{Core, Refusal};

/// Whether the size under the pointer may be dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit {
    /// It may.
    Ok,
    /// The widget allows it, but it covers another tile.
    NoRoom,
    /// The widget does not allow it, whatever the room.
    NotAllowed,
}

/// What a dragged corner aims at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResizeTarget {
    /// The size under the pointer.
    pub size: Size,
    /// The card the tile would have at that size, in physical pixels.
    pub tile: Rect,
    /// Whether it may be dropped.
    pub fit: Fit,
    /// The scale factor of the tile's screen.
    pub dpi_scale: f64,
}

impl Core {
    /// The size that a corner dragged to `pointer` (physical pixels) gives tile `id`, from
    /// its shown cell: one cell at least, [`Size::MAX`] and the edge of its own grid at
    /// most, wherever the pointer is. `None` when the layout is locked, or the tile is not
    /// shown or has a single size.
    pub fn resize_target(&self, id: InstanceId, pointer: (i32, i32)) -> Option<ResizeTarget> {
        if self.settings.locked {
            return None;
        }
        let placed = self.placed().into_iter().find(|p| p.instance.id == id)?;
        let allowed = self.allowed(&placed.instance.kind)?;
        if allowed.is_single() {
            return None;
        }
        let monitor = self.monitor_or_primary(&placed.shown_on);
        let grid = self.grid(monitor);
        let size = size_at(&grid, placed.cell, pointer)?;
        let fit = if !allowed.contains(size) {
            Fit::NotAllowed
        } else if self.has_room_at(id, monitor, placed.cell, size) {
            Fit::Ok
        } else {
            Fit::NoRoom
        };
        Some(ResizeTarget {
            size,
            tile: grid.tile_rect(placed.cell, size),
            fit,
            dpi_scale: monitor.dpi_scale,
        })
    }

    /// Changes a tile's size at the cell it is shown at, stored with its screen. The size
    /// already shown stores nothing: a click on the corner is not a choice.
    ///
    /// # Errors
    ///
    /// [`Refusal::Locked`], [`Refusal::UnknownInstance`], [`Refusal::BadValue`] for a size
    /// the widget does not allow, or [`Refusal::NoRoom`] when it covers another tile or
    /// leaves the grid (nothing changes).
    pub fn resize_in_place(&mut self, id: InstanceId, size: Size) -> Result<(), Refusal> {
        self.check(id)?;
        self.check_size(id, size)?;
        let placed = self.placed().into_iter().find(|p| p.instance.id == id);
        // Without a cell on screen there is no place to keep.
        let placed = placed.ok_or(Refusal::NoRoom)?;
        if placed.size == size {
            return Ok(());
        }
        let monitor = self.monitor_or_primary(&placed.shown_on);
        if !self.has_room_at(id, monitor, placed.cell, size) {
            return Err(Refusal::NoRoom);
        }
        let inst = self.instance_mut(id);
        inst.size = size;
        inst.monitor = placed.shown_on;
        inst.cell = placed.cell;
        Ok(())
    }

    /// Whether tile `id` could have `size` at `cell` without touching another tile.
    pub(super) fn has_room_at(
        &self,
        id: InstanceId,
        monitor: &MonitorInfo,
        cell: Cell,
        size: Size,
    ) -> bool {
        fits(&self.grid(monitor), cell, size)
            && is_free(&self.effective(), &monitor.id, cell, size, Some(id))
    }
}

/// The size from the corner of `cell` to `pointer`, in rounded pitches, kept inside `grid`.
fn size_at(grid: &Grid, cell: Cell, pointer: (i32, i32)) -> Option<Size> {
    let corner = grid.tile_rect(cell, Size::SMALL);
    let axis = |pointer: i32, corner: i32, pitch: i32, left: u16| {
        let pitches = (f64::from(pointer) - f64::from(corner)) / f64::from(pitch);
        let most = left.clamp(1, Size::MAX);
        pitches.round().clamp(1.0, f64::from(most)) as u16
    };
    Size::new(
        axis(
            pointer.0,
            corner.x,
            grid.pitch.0,
            grid.cols.saturating_sub(cell.col),
        ),
        axis(
            pointer.1,
            corner.y,
            grid.pitch.1,
            grid.rows.saturating_sub(cell.row),
        ),
    )
}
