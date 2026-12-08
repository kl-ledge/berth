//! Tests of [`super`]: payloads read from bytes, click packing, the forwarding decisions,
//! and bench tests that need the owner's desktop.

use std::sync::mpsc;
use std::time::Duration;

use windows::Win32::UI::WindowsAndMessaging::{
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_USER,
};

use super::click::{click_messages, pack};
use super::data::{
    forwards_posted, icon_position_reply, parse_icon_position, parse_notify, Command, CopyData,
    Entry, NOTIFY_LEN, POSITION_LEN, SIGNATURE,
};
use super::{TrayClick, TrayEvent, TrayHost, TrayIconId};

const NIF_MESSAGE: u32 = 0x1;
const NIF_ICON: u32 = 0x2;
const NIF_TIP: u32 = 0x4;
const NIF_STATE: u32 = 0x8;
const NIF_GUID: u32 = 0x20;
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIM_SETFOCUS: u32 = 3;
const NIM_SETVERSION: u32 = 4;

/// A `Shell_NotifyIcon` payload as the shell copies it, built field by field at the offsets
/// of the 32-bit-handle `NOTIFYICONDATAW` that follows the 8-byte header.
struct Payload(Vec<u8>);

impl Payload {
    fn new(message: u32, window: u32, uid: u32, flags: u32) -> Payload {
        let mut p = Payload(vec![0; NOTIFY_LEN]);
        p.u32(0, SIGNATURE);
        p.u32(4, message);
        p.u32(8, 956); // cbSize of the full NOTIFYICONDATAW with 32-bit handles
        p.u32(8 + 4, window);
        p.u32(8 + 8, uid);
        p.u32(8 + 12, flags);
        p
    }

    fn u32(&mut self, at: usize, value: u32) -> &mut Payload {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
        self
    }

    fn tip(&mut self, text: &str) -> &mut Payload {
        for (n, unit) in text.encode_utf16().enumerate() {
            let at = 8 + 24 + 2 * n;
            self.0[at..at + 2].copy_from_slice(&unit.to_le_bytes());
        }
        self
    }
}

#[test]
fn parses_nim_add_with_icon_tip_and_message() {
    let mut p = Payload::new(NIM_ADD, 0x0001_0A2C, 7, NIF_MESSAGE | NIF_ICON | NIF_TIP);
    p.u32(8 + 16, WM_USER + 5)
        .u32(8 + 20, 0x0004_1234)
        .tip("Discord\r\nonline");
    let n = parse_notify(&p.0).unwrap();
    assert_eq!(n.command, Command::Add);
    assert_eq!((n.window, n.uid), (0x0001_0A2C, 7));
    assert_eq!(n.callback, Some(WM_USER + 5));
    // hIcon is read at offset 20 of the structure, as a 32-bit value: not at 24, where a
    // 64-bit layout would put it.
    assert_eq!(n.icon, Some(0x0004_1234));
    assert_eq!(n.tip.as_deref(), Some("Discord\nonline"));
    assert_eq!((n.guid, n.hidden, n.version), (None, None, None));
}

#[test]
fn ignores_fields_whose_flag_is_absent() {
    let mut p = Payload::new(NIM_MODIFY, 0x10, 1, 0);
    p.u32(8 + 16, WM_USER + 5)
        .u32(8 + 20, 0x1234)
        .tip("ignored");
    p.u32(8 + 280, 1).u32(8 + 284, 1);
    p.u32(8 + 936, 0xDEAD_BEEF);
    let n = parse_notify(&p.0).unwrap();
    assert_eq!(n.command, Command::Modify);
    assert_eq!(n.callback, None);
    assert_eq!(n.icon, None);
    assert_eq!(n.tip, None);
    assert_eq!(n.hidden, None);
    assert_eq!(n.guid, None);
}

#[test]
fn hidden_state_marks_icon_invisible() {
    let mut p = Payload::new(NIM_MODIFY, 0x10, 1, NIF_STATE);
    p.u32(8 + 280, 1).u32(8 + 284, 1);
    assert_eq!(parse_notify(&p.0).unwrap().hidden, Some(true));
    p.u32(8 + 280, 0);
    assert_eq!(parse_notify(&p.0).unwrap().hidden, Some(false));
    // A state whose mask leaves NIS_HIDDEN out says nothing about it.
    p.u32(8 + 280, 1).u32(8 + 284, 0);
    assert_eq!(parse_notify(&p.0).unwrap().hidden, None);
}

#[test]
fn guid_is_read_in_registry_form_only_with_its_flag() {
    let mut p = Payload::new(NIM_ADD, 0x10, 1, NIF_GUID);
    let guid = [
        0x78, 0x56, 0x34, 0x12, 0xBC, 0x9A, 0xF0, 0xDE, 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD,
        0xEF,
    ];
    p.0[8 + 936..8 + 952].copy_from_slice(&guid);
    assert_eq!(
        parse_notify(&p.0).unwrap().guid.as_deref(),
        Some("{12345678-9ABC-DEF0-0123-456789ABCDEF}")
    );
}

#[test]
fn delete_removes_and_set_version_keeps_versions_1_to_4() {
    let p = Payload::new(NIM_DELETE, 0x10, 1, 0);
    assert_eq!(parse_notify(&p.0).unwrap().command, Command::Remove);
    let mut p = Payload::new(NIM_SETVERSION, 0x10, 1, 0);
    for (version, read) in [(0, None), (3, Some(3)), (4, Some(4)), (5, None)] {
        p.u32(8 + 800, version);
        let n = parse_notify(&p.0).unwrap();
        assert_eq!((n.command, n.version), (Command::Modify, read));
    }
    assert_eq!(
        parse_notify(&Payload::new(NIM_SETFOCUS, 0x10, 1, 0).0),
        None
    );
    assert_eq!(parse_notify(&Payload::new(9, 0x10, 1, 0).0), None);
}

#[test]
fn handles_are_sign_extended_from_32_bits() {
    let p = Payload::new(NIM_ADD, 0xFFFF_FFF0, 1, 0);
    assert_eq!(parse_notify(&p.0).unwrap().window, -16);
}

#[test]
fn a_modify_keeps_what_it_does_not_change() {
    let id = TrayIconId {
        window: 0x10,
        uid: 1,
    };
    let mut entry = Entry::new(id, r"C:\Apps\Discord.exe".into(), "Discord".into(), 0, 0);
    assert!(!entry.info.clickable);
    let mut add = Payload::new(NIM_ADD, 0x10, 1, NIF_MESSAGE | NIF_TIP);
    add.u32(8 + 16, WM_USER + 5).tip("Discord");
    entry.apply(&parse_notify(&add.0).unwrap(), Some(Some(vec![1])));
    let mut version = Payload::new(NIM_SETVERSION, 0x10, 1, 0);
    version.u32(8 + 800, 4);
    entry.apply(&parse_notify(&version.0).unwrap(), None);
    let mut hide = Payload::new(NIM_MODIFY, 0x10, 1, NIF_STATE);
    hide.u32(8 + 280, 1).u32(8 + 284, 1);
    entry.apply(&parse_notify(&hide.0).unwrap(), None);
    assert_eq!(entry.info.tip, "Discord");
    assert_eq!(entry.info.png, Some(vec![1]));
    assert_eq!(entry.info.exe_path, r"C:\Apps\Discord.exe");
    assert_eq!(entry.info.app_name, "Discord");
    assert!(!entry.info.visible);
    assert_eq!((entry.callback, entry.version), (Some(WM_USER + 5), 4));
    // The callback message, given once, keeps the icon clickable through later calls.
    assert!(entry.info.clickable);
    // An icon that could not be read replaces the old image: it is no longer that one.
    entry.apply(&parse_notify(&hide.0).unwrap(), Some(None));
    assert_eq!(entry.info.png, None);
}

/// The same bytes every run: a linear congruential generator.
fn noise(len: usize, mut seed: u32) -> Vec<u8> {
    (0..len)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        })
        .collect()
}

#[test]
fn short_or_garbage_buffer_is_rejected_not_read_past() {
    assert_eq!(parse_notify(&[]), None);
    assert_eq!(parse_notify(&noise(10, 1)), None);
    assert_eq!(parse_notify(&noise(900, 2)), None);
    // A full-length buffer of noise lacks the signature.
    assert_eq!(parse_notify(&noise(NOTIFY_LEN, 3)), None);
    // A valid start cut short is still refused.
    let p = Payload::new(NIM_ADD, 0x10, 1, NIF_TIP | NIF_GUID);
    assert_eq!(parse_notify(&p.0[..NOTIFY_LEN - 1]), None);
    assert!(parse_notify(&p.0).is_some());
    for len in [0, 10, 39] {
        assert_eq!(parse_icon_position(&noise(len, 4)), None);
    }
}

#[test]
fn icon_position_request_names_a_corner() {
    let mut request = vec![0; POSITION_LEN];
    request[..4].copy_from_slice(&SIGNATURE.to_le_bytes());
    for (message, corner) in [(1, Some(1)), (2, Some(2)), (3, None)] {
        request[4..8].copy_from_slice(&u32::to_le_bytes(message));
        assert_eq!(parse_icon_position(&request), corner);
    }
    assert_eq!(parse_icon_position(&noise(POSITION_LEN, 5)), None);
}

#[test]
fn icon_position_is_a_scaled_square_around_the_cursor() {
    let unpack = |packed: isize| (packed as u16 as i16, (packed >> 16) as u16 as i16);
    // 16 px at 125 % = 20 px: 10 on each side of the cursor.
    assert_eq!(unpack(icon_position_reply(1, (100, 50), 1.25)), (90, 40));
    assert_eq!(unpack(icon_position_reply(2, (100, 50), 1.25)), (110, 60));
    // The portrait screen sits at negative x.
    assert_eq!(unpack(icon_position_reply(1, (-1000, 8), 1.5)), (-1012, -4));
}

#[test]
fn version_4_click_packs_point_and_message() {
    assert_eq!(
        pack(4, 7, WM_RBUTTONUP, (100, 20)),
        (0x0014_0064, 0x0007_0205)
    );
    // Negative coordinates keep their 16 bits, as GET_X_LPARAM reads them back.
    assert_eq!(pack(4, 7, WM_RBUTTONUP, (-2, 20)).0, 0x0014_FFFE);
}

#[test]
fn legacy_click_sends_uid_and_message() {
    for version in [0, 3] {
        assert_eq!(
            pack(version, 7, WM_RBUTTONUP, (100, 20)),
            (7, WM_RBUTTONUP as isize)
        );
    }
}

#[test]
fn clicks_add_the_version_3_notice_after_the_buttons() {
    use windows::Win32::UI::Shell::NIN_SELECT;
    use windows::Win32::UI::WindowsAndMessaging::WM_CONTEXTMENU;

    assert_eq!(
        click_messages(TrayClick::Left, 0),
        [WM_LBUTTONDOWN, WM_LBUTTONUP]
    );
    assert_eq!(
        click_messages(TrayClick::Left, 3),
        [WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT]
    );
    assert_eq!(
        click_messages(TrayClick::Right, 4),
        [WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU]
    );
    assert_eq!(
        click_messages(TrayClick::Right, 2),
        [WM_RBUTTONDOWN, WM_RBUTTONUP]
    );
    assert_eq!(click_messages(TrayClick::Double, 4), [WM_LBUTTONDBLCLK]);
}

#[test]
fn copy_data_is_read_answered_or_passed_on_by_its_kind() {
    assert_eq!(CopyData::of(1), CopyData::NotifyIcon);
    assert_eq!(CopyData::of(3), CopyData::IconPosition);
    // 0 is an SHAppBarMessage call, from another app or from Berth itself.
    assert_eq!(CopyData::of(0), CopyData::Forward);
    assert_eq!(CopyData::of(2), CopyData::Forward);
    assert_eq!(CopyData::NotifyIcon.reply_without_explorer(), 1);
    assert_eq!(CopyData::Forward.reply_without_explorer(), 0);
}

#[test]
fn posted_tray_messages_are_passed_on_but_not_taskbar_created() {
    let taskbar_created = 0xC0F1;
    assert!(forwards_posted(WM_USER, taskbar_created));
    assert!(forwards_posted(WM_USER + 372, taskbar_created));
    assert!(forwards_posted(0xC0F2, taskbar_created));
    assert!(!forwards_posted(taskbar_created, taskbar_created));
    assert!(!forwards_posted(WM_USER - 1, taskbar_created));
}

#[test]
#[ignore = "bench: needs the owner's desktop"]
fn the_spy_collects_the_icons_of_running_applications() {
    let (sent, got) = mpsc::channel();
    let host = TrayHost::spawn(move |event| {
        let _ = sent.send(event);
    })
    .unwrap();
    let first = got.recv_timeout(Duration::from_secs(5));
    drop(host);
    assert!(matches!(first, Ok(TrayEvent::Upsert(_))), "{first:?}");
}
