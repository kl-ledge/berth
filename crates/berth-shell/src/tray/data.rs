//! What applications send the notification area, read from bytes; no Win32 call.
//!
//! `Shell_NotifyIcon` reaches the window of class `Shell_TrayWnd` as `WM_COPYDATA`. This
//! module reads those payloads and decides what the spy does with each message; it never
//! touches a window, an icon or a process. The layouts are not documented by Microsoft:
//! they are the ones Zebar (`crates/systray-util`), YASB (`systray_monitor.py`) and
//! ManagedShell (`TrayService.cs`) read, technique only.

use windows::Win32::UI::Shell::{
    NIF_GUID, NIF_ICON, NIF_MESSAGE, NIF_STATE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NIM_SETVERSION, NIS_HIDDEN,
};
use windows::Win32::UI::WindowsAndMessaging::WM_USER;

use super::{TrayIconId, TrayIconInfo};

/// First field of every payload the shell sends the tray (`0x34753423`).
pub(super) const SIGNATURE: u32 = 0x3475_3423;

/// `dwSignature` and `dwMessage`, before the `NOTIFYICONDATAW`.
const HEADER: usize = 8;
/// Offsets inside `NOTIFYICONDATAW` as the shell copies it: handles are 32 bits wide, even
/// in a 64-bit process, so the fields after `hWnd` sit 4 bytes apart.
const WINDOW: usize = 4;
const UID: usize = 8;
const FLAGS: usize = 12;
const CALLBACK: usize = 16;
const ICON: usize = 20;
const TIP: usize = 24;
const TIP_CHARS: usize = 128;
const STATE: usize = 280;
const STATE_MASK: usize = 284;
const VERSION: usize = 800;
const GUID: usize = 936;
/// Length of a payload that holds every field read here, up to the end of `guidItem`.
pub(super) const NOTIFY_LEN: usize = HEADER + GUID + 16;

/// Length of the icon position request: magic, message, size, padding, `hWnd`, `uID`, GUID.
pub(super) const POSITION_LEN: usize = 40;
/// Side of the square answered to an icon position request, at 100 % scale.
const POSITION_SIDE_PX: f64 = 16.0;

/// What a `Shell_NotifyIcon` call asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Command {
    /// `NIM_ADD`: the icon is created with these fields.
    Add,
    /// `NIM_MODIFY` or `NIM_SETVERSION`: the icon exists with these fields.
    Modify,
    /// `NIM_DELETE`: the icon is gone.
    Remove,
}

/// One `Shell_NotifyIcon` call. A field is `Some` only when its flag was set: the others
/// keep the value the icon already had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Notify {
    /// What the call asks for.
    pub command: Command,
    /// The application window that owns the icon, sign-extended from 32 bits as Windows
    /// does for handles shared between 32- and 64-bit processes.
    pub window: isize,
    /// The application's identifier of the icon.
    pub uid: u32,
    /// The message the icon's clicks are sent with (`NIF_MESSAGE`).
    pub callback: Option<u32>,
    /// The icon handle (`NIF_ICON`), sign-extended like `window`.
    pub icon: Option<isize>,
    /// The tooltip (`NIF_TIP`), without carriage returns.
    pub tip: Option<String>,
    /// The icon's GUID in registry form (`NIF_GUID`).
    pub guid: Option<String>,
    /// Whether the icon is hidden (`NIF_STATE` with `NIS_HIDDEN` in the mask).
    pub hidden: Option<bool>,
    /// The click protocol version, 1 to 4 (`NIM_SETVERSION`).
    pub version: Option<u32>,
}

/// Reads a `Shell_NotifyIcon` payload (`dwData` 1). `None` when it is too short, does not
/// start with [`SIGNATURE`] or asks for something the tray does not keep (`NIM_SETFOCUS`).
pub(super) fn parse_notify(bytes: &[u8]) -> Option<Notify> {
    if bytes.len() < NOTIFY_LEN || read_u32(bytes, 0)? != SIGNATURE {
        return None;
    }
    let nid = &bytes[HEADER..];
    let field = |at: usize| read_u32(nid, at);
    let message = read_u32(bytes, 4)?;
    let command = match message {
        m if m == NIM_ADD.0 => Command::Add,
        m if m == NIM_MODIFY.0 || m == NIM_SETVERSION.0 => Command::Modify,
        m if m == NIM_DELETE.0 => Command::Remove,
        _ => return None,
    };
    let flags = field(FLAGS)?;
    let has = |flag: u32| flags & flag != 0;
    let hidden_bit = NIS_HIDDEN.0;
    Some(Notify {
        command,
        window: handle(field(WINDOW)?),
        uid: field(UID)?,
        callback: has(NIF_MESSAGE.0).then(|| field(CALLBACK)).flatten(),
        icon: has(NIF_ICON.0).then(|| field(ICON).map(handle)).flatten(),
        tip: has(NIF_TIP.0).then(|| read_tip(nid)).flatten(),
        guid: has(NIF_GUID.0).then(|| read_guid(nid)).flatten(),
        hidden: if has(NIF_STATE.0) && field(STATE_MASK)? & hidden_bit != 0 {
            Some(field(STATE)? & hidden_bit != 0)
        } else {
            None
        },
        version: (message == NIM_SETVERSION.0)
            .then(|| field(VERSION))
            .flatten()
            .filter(|v| (1..=4).contains(v)),
    })
}

/// An icon as the spy keeps it: what is reported, and what its clicks need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// What [`super::TrayEvent::Upsert`] reports.
    pub info: TrayIconInfo,
    /// The message clicks are sent with; `None` until the application gives one.
    pub callback: Option<u32>,
    /// The click protocol version; 0 until `NIM_SETVERSION`.
    pub version: u32,
    /// Kept out of Berth's list while it lives, whatever its callback (see
    /// [`super::sweep::Sweep::hold`]).
    pub held: bool,
}

impl Entry {
    /// A new, visible icon of the application at `exe_path`, named `app_name`, with
    /// nothing else known.
    pub(super) fn new(id: TrayIconId, exe_path: String, app_name: String) -> Entry {
        Entry {
            info: TrayIconInfo {
                id,
                guid: None,
                exe_path,
                app_name,
                tip: String::new(),
                png: None,
                visible: true,
                clickable: false,
            },
            callback: None,
            version: 0,
            held: false,
        }
    }

    /// What names the icon across windows: see [`super::identity::identity`].
    pub(super) fn identity(&self) -> String {
        super::identity::identity(
            self.info.guid.as_deref(),
            &self.info.exe_path,
            self.info.id.uid,
        )
    }

    /// Keeps the icon out of Berth's list while it lives; its callback stays known.
    pub(super) fn hold(&mut self) {
        self.held = true;
        self.info.clickable = false;
    }

    /// The icon as the run log names it: its application, then its tooltip's first line.
    pub(super) fn name(&self) -> String {
        format!(
            "{} ({})",
            self.info.app_name,
            self.info.tip.lines().next().unwrap_or("")
        )
    }

    /// Takes the fields `notify` carries and keeps the others. `png` is the image read from
    /// `notify.icon`: `None` when the call gave no icon, `Some(None)` when it could not be
    /// read.
    pub(super) fn apply(&mut self, notify: &Notify, png: Option<Option<Vec<u8>>>) {
        if let Some(png) = png {
            self.info.png = png;
        }
        if let Some(tip) = &notify.tip {
            self.info.tip.clone_from(tip);
        }
        if let Some(guid) = &notify.guid {
            self.info.guid = Some(guid.clone());
        }
        if let Some(hidden) = notify.hidden {
            self.info.visible = !hidden;
        }
        self.callback = notify.callback.or(self.callback);
        self.info.clickable = self.callback.is_some() && !self.held;
        self.version = notify.version.unwrap_or(self.version);
    }
}

/// Which corner an icon position request (`dwData` 3) asks for: 1 = top-left,
/// 2 = bottom-right. `None` for any other payload.
pub(super) fn parse_icon_position(bytes: &[u8]) -> Option<u32> {
    if bytes.len() < POSITION_LEN || read_u32(bytes, 0)? != SIGNATURE {
        return None;
    }
    read_u32(bytes, 4).filter(|corner| matches!(corner, 1 | 2))
}

/// The answer to an icon position request: the asked corner of a square of 16 px times
/// `scale`, centred on `cursor`, packed as `MAKELONG(x, y)`. The tray has no icon rectangle
/// of its own, so the square stands where the user clicked, as YASB answers.
pub(super) fn icon_position_reply(corner: u32, cursor: (i32, i32), scale: f64) -> isize {
    // At most a few hundred pixels for any real scale.
    let side = (POSITION_SIDE_PX * scale).round() as i32;
    let (mut x, mut y) = (cursor.0 - side / 2, cursor.1 - side / 2);
    if corner == 2 {
        x += side;
        y += side;
    }
    make_long(x as u16, y as u16) as isize
}

/// What the spy does with a `WM_COPYDATA`, by its `dwData`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CopyData {
    /// 1: a `Shell_NotifyIcon` call. Read it, then pass it on to Explorer.
    NotifyIcon,
    /// 3: where is the icon. Answered by the spy, not passed on.
    IconPosition,
    /// 0 (an `SHAppBarMessage` call) and anything else: passed on to Explorer unchanged.
    Forward,
}

impl CopyData {
    /// The decision for `dw_data`.
    pub(super) fn of(dw_data: usize) -> CopyData {
        match dw_data {
            1 => CopyData::NotifyIcon,
            3 => CopyData::IconPosition,
            _ => CopyData::Forward,
        }
    }

    /// What the spy answers when Explorer did not (no taskbar, or it timed out): an icon
    /// call counts as done, since the spy keeps it; anything else as refused.
    pub(super) fn reply_without_explorer(self) -> isize {
        isize::from(self == CopyData::NotifyIcon)
    }
}

/// Whether a posted message `msg` is passed on to Explorer: the tray's private messages
/// start at `WM_USER`. `TaskbarCreated` is excluded: it is a broadcast every top-level
/// window gets, the spy included, and Explorer must not be told of its own taskbar.
pub(super) fn forwards_posted(msg: u32, taskbar_created: u32) -> bool {
    msg >= WM_USER && msg != taskbar_created
}

/// `MAKELONG(low, high)`.
pub(super) fn make_long(low: u16, high: u16) -> u32 {
    u32::from(low) | (u32::from(high) << 16)
}

/// The little-endian `u32` at `at`; `None` past the end.
fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    Some(u32::from_le_bytes(bytes.get(at..end)?.try_into().ok()?))
}

/// A 32-bit handle value as Windows widens it for a 64-bit process: sign-extended.
/// Source: <https://learn.microsoft.com/windows/win32/winprog64/interprocess-communication>
fn handle(value: u32) -> isize {
    value as i32 as isize
}

/// The tooltip: UTF-16 up to the first NUL, within its 128 characters, without `\r`.
fn read_tip(nid: &[u8]) -> Option<String> {
    let units: Vec<u16> = nid
        .get(TIP..TIP + 2 * TIP_CHARS)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .take_while(|&unit| unit != 0)
        .collect();
    Some(String::from_utf16_lossy(&units).replace('\r', ""))
}

/// `guidItem` in registry form, `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`.
fn read_guid(nid: &[u8]) -> Option<String> {
    let g = nid.get(GUID..GUID + 16)?;
    let data1 = u32::from_le_bytes(g[0..4].try_into().ok()?);
    let data2 = u16::from_le_bytes([g[4], g[5]]);
    let data3 = u16::from_le_bytes([g[6], g[7]]);
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02X}")).collect::<String>();
    Some(format!(
        "{{{data1:08X}-{data2:04X}-{data3:04X}-{}-{}}}",
        hex(&g[8..10]),
        hex(&g[10..16])
    ))
}
