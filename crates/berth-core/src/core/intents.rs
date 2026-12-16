//! Intents that add, remove, resize and move tiles.

use crate::layout::{
    first_free, nearest_free, Cell, Instance, InstanceId, MonitorId, Size, WidgetKind,
};

use super::{Core, Refusal};

impl Core {
    /// Adds a tile near `near` (nearest free cell on that monitor), or at the
    /// first free cell of the primary monitor. Allowed while locked.
    ///
    /// # Errors
    ///
    /// [`Refusal::NoRoom`] when no free cell can hold the tile.
    pub fn add(
        &mut self,
        kind: WidgetKind,
        size: Size,
        near: Option<(MonitorId, Cell)>,
    ) -> Result<InstanceId, Refusal> {
        let others = self.effective();
        let (monitor, wanted) = match near {
            Some((id, cell)) => (self.monitor_or_primary(&id), Some(cell)),
            None => (self.primary(), None),
        };
        let grid = self.grid(monitor);
        let cell = match wanted {
            Some(w) => nearest_free(&others, &monitor.id, &grid, w, size, None),
            None => first_free(&others, &monitor.id, &grid, size),
        }
        .ok_or(Refusal::NoRoom)?;
        let id = InstanceId(self.settings.next_id);
        let monitor = monitor.id.clone();
        self.settings.next_id += 1;
        self.settings.instances.push(Instance {
            id,
            kind,
            size,
            monitor,
            cell,
        });
        Ok(id)
    }

    /// Removes a tile.
    ///
    /// # Errors
    ///
    /// [`Refusal::Locked`] while locked, [`Refusal::UnknownInstance`] for a
    /// missing id.
    pub fn remove(&mut self, id: InstanceId) -> Result<(), Refusal> {
        self.check(id)?;
        self.settings.instances.retain(|i| i.id != id);
        Ok(())
    }

    /// Changes a tile's size, keeping its cell when the new size fits there
    /// and otherwise taking the nearest free cell. Like a drop, it adopts where
    /// the tile is shown: both the monitor and the cell are stored.
    ///
    /// # Errors
    ///
    /// [`Refusal::Locked`], [`Refusal::UnknownInstance`], or
    /// [`Refusal::NoRoom`] (nothing changes).
    pub fn resize(&mut self, id: InstanceId, size: Size) -> Result<(), Refusal> {
        self.check(id)?;
        let monitor = self.shown(id).ok_or(Refusal::UnknownInstance)?.0.id.clone();
        let cell = self.room_for(id, size).ok_or(Refusal::NoRoom)?;
        let inst = self.instance_mut(id);
        inst.size = size;
        inst.monitor = monitor;
        inst.cell = cell;
        Ok(())
    }

    /// Drops a tile with its top-left corner at `top_left` (physical pixels)
    /// on `monitor`, snapping to the nearest free cell. An unknown monitor
    /// means the primary one.
    ///
    /// # Errors
    ///
    /// [`Refusal::Locked`], [`Refusal::UnknownInstance`], or
    /// [`Refusal::NoRoom`] (nothing changes).
    pub fn drop_at(
        &mut self,
        id: InstanceId,
        monitor: &MonitorId,
        top_left: (i32, i32),
    ) -> Result<Cell, Refusal> {
        self.check(id)?;
        let size = self.instance_mut(id).size;
        let target = self.monitor_or_primary(monitor);
        let grid = self.grid(target);
        let wanted = grid.cell_at(top_left, size);
        let cell = nearest_free(&self.effective(), &target.id, &grid, wanted, size, Some(id))
            .ok_or(Refusal::NoRoom)?;
        let target = target.id.clone();
        let inst = self.instance_mut(id);
        inst.monitor = target;
        inst.cell = cell;
        Ok(cell)
    }

    /// Drops a tile whose window's top-left corner is at `window_top_left`
    /// (physical pixels): like [`Core::drop_at`], after adding the window margin of
    /// the current surface as scaled on the target monitor.
    ///
    /// # Errors
    ///
    /// As [`Core::drop_at`].
    pub fn drop_window_at(
        &mut self,
        id: InstanceId,
        monitor: &MonitorId,
        window_top_left: (i32, i32),
    ) -> Result<Cell, Refusal> {
        let grid = self.grid(self.monitor_or_primary(monitor));
        let origin = Cell { col: 0, row: 0 };
        let tile = grid.tile_rect(origin, Size::Small);
        let window = grid.window_rect(origin, Size::Small, self.settings.surface());
        let tile_top_left = (
            window_top_left.0 + tile.x - window.x,
            window_top_left.1 + tile.y - window.y,
        );
        self.drop_at(id, monitor, tile_top_left)
    }

    fn check(&self, id: InstanceId) -> Result<(), Refusal> {
        if self.settings.locked {
            return Err(Refusal::Locked);
        }
        if self.settings.instances.iter().any(|i| i.id == id) {
            Ok(())
        } else {
            Err(Refusal::UnknownInstance)
        }
    }

    fn instance_mut(&mut self, id: InstanceId) -> &mut Instance {
        self.settings
            .instances
            .iter_mut()
            .find(|i| i.id == id)
            .expect("checked by `check`")
    }
}
