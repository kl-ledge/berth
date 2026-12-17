//! Paints the accent frame: a rounded rectangle filled with the accent at
//! [`FrameStyle::fill_alpha`], its edge stroked with the accent at full strength, as
//! premultiplied BGRA pixels for `UpdateLayeredWindow`.
//!
//! Each pixel's coverage comes from its centre's signed distance to the rounded
//! rectangle, so the rounded edge is antialiased on one pixel and the straight edges stay
//! sharp. It draws no shadow and no glass, and decides neither colour nor size.

use super::FrameStyle;

/// The pixels of a `width × height` frame in `style`: premultiplied BGRA, one `u32` per
/// pixel (`0xAARRGGBB`), rows top to bottom. Every pixel outside the rounded rectangle is
/// 0; inside, the band of `stroke_px` along the edge is the accent at 255 and the rest the
/// accent at `fill_alpha`. Empty when either side is not positive.
pub fn paint_frame(width: i32, height: i32, style: FrameStyle) -> Vec<u32> {
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let shape = Shape::new(width, height, style);
    let w = width as usize;
    let mut pixels = Vec::with_capacity(w * height as usize);
    // Rows at least `band` from the top and bottom lie past the corners and past the
    // stroke's antialiasing, so they are all the same row: it is computed once.
    let band = shape.radius.ceil().max(f64::from(style.stroke_px) + 1.0) as i32;
    let mut interior: Option<Vec<u32>> = None;
    for y in 0..height {
        if y >= band && y < height - band {
            let row = interior.get_or_insert_with(|| shape.row(y));
            pixels.extend_from_slice(row);
        } else {
            pixels.extend(shape.row(y));
        }
    }
    pixels
}

/// The rounded rectangle being painted, with its radius bound to half the shorter side.
struct Shape {
    width: i32,
    half_w: f64,
    half_h: f64,
    radius: f64,
    style: FrameStyle,
}

impl Shape {
    fn new(width: i32, height: i32, style: FrameStyle) -> Shape {
        let half_w = f64::from(width) / 2.0;
        let half_h = f64::from(height) / 2.0;
        let radius = f64::from(style.radius_px.max(0)).min(half_w.min(half_h));
        Shape {
            width,
            half_w,
            half_h,
            radius,
            style,
        }
    }

    fn row(&self, y: i32) -> Vec<u32> {
        (0..self.width).map(|x| self.pixel(x, y)).collect()
    }

    /// The pixel at (`x`, `y`), from its centre's depth inside the rounded rectangle.
    fn pixel(&self, x: i32, y: i32) -> u32 {
        let depth = self.depth(f64::from(x) + 0.5, f64::from(y) + 0.5);
        let outer = coverage(depth);
        let inner = coverage(depth - f64::from(self.style.stroke_px));
        let alpha = 255.0 * (outer - inner) + f64::from(self.style.fill_alpha) * inner;
        premultiplied(self.style.rgb, alpha.round() as u8)
    }

    /// How far (`px`, `py`) lies inside the rounded rectangle: positive inside, negative
    /// outside (the rounded box's signed distance, negated).
    fn depth(&self, px: f64, py: f64) -> f64 {
        let qx = (px - self.half_w).abs() - (self.half_w - self.radius);
        let qy = (py - self.half_h).abs() - (self.half_h - self.radius);
        let outside = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - self.radius;
        -outside
    }
}

/// The share of a pixel covered when its centre lies `depth` inside an edge.
fn coverage(depth: f64) -> f64 {
    (depth + 0.5).clamp(0.0, 1.0)
}

/// `rgb` at `alpha`, premultiplied (`c · a / 255`, rounded), as `0xAARRGGBB`.
fn premultiplied(rgb: [u8; 3], alpha: u8) -> u32 {
    let a = u32::from(alpha);
    let channel = |c: u8| (u32::from(c) * a + 127) / 255;
    (a << 24) | (channel(rgb[0]) << 16) | (channel(rgb[1]) << 8) | channel(rgb[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORAL: [u8; 3] = [0xd6, 0x54, 0x3d];

    fn pixel(pixels: &[u32], width: i32, x: i32, y: i32) -> u32 {
        pixels[(y * width + x) as usize]
    }

    #[test]
    fn at_scale_follows_the_screen() {
        let large = FrameStyle::at_scale(CORAL, 1.5);
        assert_eq!(
            (large.stroke_px, large.radius_px, large.fill_alpha),
            (3, 21, 31)
        );
        let normal = FrameStyle::at_scale(CORAL, 1.0);
        assert_eq!(
            (normal.stroke_px, normal.radius_px, normal.fill_alpha),
            (2, 14, 31)
        );
        assert_eq!(normal.rgb, CORAL);
    }

    #[test]
    fn the_corner_outside_the_radius_is_clear() {
        let pixels = paint_frame(100, 60, FrameStyle::at_scale(CORAL, 1.0));
        assert_eq!(pixel(&pixels, 100, 0, 0), 0);
    }

    #[test]
    fn the_stroke_is_the_accent_at_full_strength() {
        let pixels = paint_frame(100, 60, FrameStyle::at_scale(CORAL, 1.0));
        assert_eq!(pixel(&pixels, 100, 50, 0), 0xFFD6_543D);
    }

    #[test]
    fn the_fill_is_the_accent_at_12_percent_premultiplied() {
        let pixels = paint_frame(100, 60, FrameStyle::at_scale(CORAL, 1.0));
        assert_eq!(pixel(&pixels, 100, 50, 30), 0x1F1A_0A07);
    }

    #[test]
    fn a_frame_has_width_times_height_pixels() {
        let style = FrameStyle::at_scale(CORAL, 1.0);
        assert_eq!(paint_frame(100, 60, style).len(), 6000);
        assert_eq!(paint_frame(3, 1, style).len(), 3);
        assert!(paint_frame(0, 60, style).is_empty());
    }

    #[test]
    fn interior_rows_match_the_shape() {
        for (width, height, scale) in [(100, 60, 1.0), (90, 33, 1.5), (7, 40, 3.0)] {
            let style = FrameStyle::at_scale(CORAL, scale);
            let pixels = paint_frame(width, height, style);
            let shape = Shape::new(width, height, style);
            for y in 0..height {
                for x in 0..width {
                    assert_eq!(pixel(&pixels, width, x, y), shape.pixel(x, y), "({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn the_rounded_edge_is_antialiased() {
        let pixels = paint_frame(100, 60, FrameStyle::at_scale(CORAL, 1.0));
        let alphas: Vec<u32> = (0..14).map(|x| pixel(&pixels, 100, x, 2) >> 24).collect();
        assert!(alphas.iter().any(|&a| a > 0 && a < 255), "{alphas:?}");
    }
}
