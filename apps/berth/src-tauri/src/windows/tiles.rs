//! The open tile windows, by instance: what any thread reads to restack or find a tile,
//! and what [`super::sync`] keeps up to date.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::layout::{InstanceId, Rect};
use berth_core::settings::Surface;
use berth_shell::WindowHandle;

/// An open tile window: its native handle, the surface it wears, the rectangle it was
/// last asked to stand on.
#[derive(Debug, Clone, Copy)]
pub struct OpenTile {
    /// Native handle.
    pub handle: WindowHandle,
    /// Surface it wears.
    pub surface: Surface,
    /// Its place, in physical pixels (a glide may still be on its way there).
    pub rect: Rect,
}

/// The open tile windows, by instance.
///
/// Kept apart from Tauri so that any thread can restack the tiles without
/// asking the main thread for a handle.
#[derive(Default)]
pub struct Tiles(Mutex<HashMap<InstanceId, OpenTile>>);

impl Tiles {
    /// The map itself, locked.
    pub(super) fn map(&self) -> MutexGuard<'_, HashMap<InstanceId, OpenTile>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records tile `id`'s window, the surface it wears and its place.
    pub(super) fn put(&self, id: InstanceId, handle: WindowHandle, surface: Surface, rect: Rect) {
        let tile = OpenTile {
            handle,
            surface,
            rect,
        };
        self.map().insert(id, tile);
    }

    /// Returns the window handle of a tile, if its window is open.
    pub fn handle(&self, id: InstanceId) -> Option<WindowHandle> {
        self.map().get(&id).map(|tile| tile.handle)
    }

    /// Returns the handles of every open tile window.
    pub fn all(&self) -> Vec<WindowHandle> {
        self.map().values().map(|tile| tile.handle).collect()
    }
}
