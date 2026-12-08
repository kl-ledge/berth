use super::*;

fn png_size(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (be(16), be(20))
}

#[test]
fn pixels_are_encoded_as_a_png_of_their_size() {
    let png = encode_png(&[0x80; 3 * 2 * 4], 3, 2).unwrap();
    assert_eq!(png_size(&png), (3, 2));
}

#[test]
fn a_buffer_of_the_wrong_length_is_not_encoded() {
    assert_eq!(encode_png(&[0; 15], 2, 2), None);
    assert_eq!(encode_png(&[], 0, 0), None);
}

#[test]
fn colour_is_swapped_and_alpha_kept_when_present() {
    let mut px = vec![1, 2, 3, 0, 4, 5, 6, 200];
    to_rgba(&mut px, Some(&[0xFF; 8]));
    assert_eq!(px, [3, 2, 1, 0, 6, 5, 4, 200]);
}

#[test]
fn missing_alpha_comes_from_the_mask() {
    let mut px = vec![1, 2, 3, 0, 4, 5, 6, 0];
    let mask = [0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0];
    to_rgba(&mut px, Some(&mask));
    assert_eq!(px, [3, 2, 1, 255, 6, 5, 4, 0]);
}

#[test]
fn a_system_icon_comes_out_as_a_png() {
    use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, IDI_APPLICATION};

    // SAFETY: a shared system icon, which must not be destroyed and is not.
    let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap();
    let (width, height) = png_size(&icon_png(icon).unwrap());
    assert!(width >= 16 && width == height, "{width} x {height}");
}

#[test]
fn a_handle_that_is_no_icon_gives_no_image() {
    assert_eq!(icon_png(HICON(std::ptr::null_mut())), None);
}

#[test]
fn premultiplied_colour_is_divided_by_its_alpha() {
    let mut px = vec![10, 20, 64, 128, 0, 0, 0, 0, 1, 2, 3, 255];
    premultiplied_to_rgba(&mut px);
    assert_eq!(px, [128, 40, 20, 128, 0, 0, 0, 0, 3, 2, 1, 255]);
}

#[test]
fn a_bitmap_without_alpha_is_opaque() {
    let mut px = vec![1, 2, 3, 0, 4, 5, 6, 0];
    premultiplied_to_rgba(&mut px);
    assert_eq!(px, [3, 2, 1, 255, 6, 5, 4, 255]);
}

#[test]
fn colour_above_its_alpha_is_kept_straight() {
    let mut px = vec![200, 20, 10, 100, 1, 1, 1, 50];
    premultiplied_to_rgba(&mut px);
    assert_eq!(px, [10, 20, 200, 100, 1, 1, 1, 50]);
}

#[test]
fn a_handle_that_is_no_bitmap_gives_no_image() {
    assert_eq!(bitmap_png(HBITMAP(std::ptr::null_mut())), None);
}
