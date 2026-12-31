//! Paints the accent frame: a rounded rectangle filled with the accent at
//! [`FrameStyle::fill_alpha`], its edge stroked with the accent at full strength, as
//! premultiplied BGRA pixels for `UpdateLayeredWindow`.
//!
//! Each pixel's coverage comes from its centre's signed distance to the rounded
//! rectangle, so the rounded edge is antialiased on one pixel and the straight edges stay
//! sharp. It draws no shadow and no glass, and decides neither colour nor size.

use std::f64::consts::FRAC_PI_2;

use super::FrameStyle;

/// A dash and the gap after it, in stroke widths: 6 and 4 px for the 2 px stroke of 100 %.
const DASH_STROKES: f64 = 3.0;
const GAP_STROKES: f64 = 2.0;

/// The pixels of a `width × height` frame in `style`: premultiplied BGRA, one `u32` per
/// pixel (`0xAARRGGBB`), rows top to bottom. Every pixel outside the rounded rectangle is
/// 0; inside, the band of `stroke_px` along the edge is the accent at 255 and the rest the
/// accent at `fill_alpha`. Dashed, the band is cut into dashes and the rest is 0. Empty when
/// either side is not positive.
pub fn paint_frame(width: i32, height: i32, style: FrameStyle) -> Vec<u32> {
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let shape = Shape::new(width, height, style);
    let w = width as usize;
    let mut pixels = Vec::with_capacity(w * height as usize);
    // Rows at least `band` from the top and bottom lie past the corners and past the
    // stroke's antialiasing, so they are all the same row: it is computed once. Dashes run
    // down the sides, so their rows differ.
    let band = shape.radius.ceil().max(f64::from(style.stroke_px) + 1.0) as i32;
    let mut interior: Option<Vec<u32>> = None;
    for y in 0..height {
        if !style.dashed && y >= band && y < height - band {
            let row = interior.get_or_insert_with(|| shape.row(y));
            pixels.extend_from_slice(row);
        } else {
            pixels.extend(shape.row(y));
        }
    }
    pixels
}

/// The pixels of a `width × height` rounded outline in `style`: only the stroke, the accent
/// at `alpha` (0 to 255) premultiplied, nothing inside it and nothing outside the rounded
/// rectangle. `stroked` says which sides draw it, top, right, bottom, left; a side left
/// out is drawn as if the rectangle went on past it, so no stroke and no corner appear
/// there. Same layout as [`paint_frame`]; empty when either side is not positive.
pub fn paint_outline(
    width: i32,
    height: i32,
    style: FrameStyle,
    stroked: [bool; 4],
    alpha: u8,
) -> Vec<u32> {
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    // An open side is pushed out past the corner radius and the stroke, then clipped.
    let reach = style.radius_px.max(0) + style.stroke_px + 1;
    let [top, right, bottom, left] = stroked.map(|s| if s { 0 } else { reach });
    let shape = Shape::new(width + left + right, height + top + bottom, style);
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            let depth = shape.depth(f64::from(x + left) + 0.5, f64::from(y + top) + 0.5);
            let band = coverage(depth) - coverage(depth - f64::from(style.stroke_px));
            let a = (f64::from(alpha) * band).round() as u8;
            pixels.push(premultiplied(style.rgb, a));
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
        let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        let depth = self.depth(px, py);
        let outer = coverage(depth);
        let inner = coverage(depth - f64::from(self.style.stroke_px));
        let stroke = outer - inner;
        let alpha = match self.style.dashed {
            true if stroke > 0.0 && self.in_dash(px, py) => 255.0 * stroke,
            true => 0.0,
            false => 255.0 * stroke + f64::from(self.style.fill_alpha) * inner,
        };
        premultiplied(self.style.rgb, alpha.round() as u8)
    }

    /// Whether (`px`, `py`), on the stroke, is in a dash. The dashes go round the edge, and
    /// their period is stretched to a whole number of them so that they close evenly.
    fn in_dash(&self, px: f64, py: f64) -> bool {
        let r = self.radius;
        let (across, down) = (2.0 * (self.half_w - r), 2.0 * (self.half_h - r));
        let corner = r * FRAC_PI_2;
        let (cx, cy) = (px - self.half_w, py - self.half_h);
        // Past the straight part of the sides: both positive in a corner.
        let (qx, qy) = (cx.abs() - across / 2.0, cy.abs() - down / 2.0);
        // How far round the edge, clockwise from the left end of the top side.
        let (right, bottom, left) = (
            across + corner,
            across + down + 2.0 * corner,
            2.0 * across + down + 3.0 * corner,
        );
        let along = if qx > 0.0 && qy > 0.0 {
            match (cx > 0.0, cy > 0.0) {
                (true, false) => across + r * qx.atan2(qy),
                (true, true) => right + down + r * qy.atan2(qx),
                (false, true) => bottom + across + r * qx.atan2(qy),
                (false, false) => left + down + r * qy.atan2(qx),
            }
        } else if qy >= qx {
            match cy < 0.0 {
                true => across / 2.0 + cx,
                false => bottom + across / 2.0 - cx,
            }
        } else {
            match cx > 0.0 {
                true => right + down / 2.0 + cy,
                false => left + down / 2.0 - cy,
            }
        };
        let round = 2.0 * (across + down) + 4.0 * corner;
        let stroke = f64::from(self.style.stroke_px);
        let period = (DASH_STROKES + GAP_STROKES) * stroke;
        let period = round / (round / period).round().max(1.0);
        along.rem_euclid(period) < period * DASH_STROKES / (DASH_STROKES + GAP_STROKES)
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
    fn an_outline_is_the_accent_at_its_alpha_with_clear_corners_and_inside() {
        let style = FrameStyle::at_scale(CORAL, 1.0);
        let px = paint_outline(100, 60, style, [true; 4], 128);
        assert_eq!(pixel(&px, 100, 0, 0), 0, "corner outside the radius");
        assert_eq!(pixel(&px, 100, 99, 59), 0, "opposite corner");
        assert_eq!(pixel(&px, 100, 50, 30), 0, "inside is not filled");
        // CORAL premultiplied at 128: c * 128 / 255, rounded.
        assert_eq!(pixel(&px, 100, 50, 0), 0x806B_2A1F);
        assert_eq!(pixel(&px, 100, 0, 30), 0x806B_2A1F);
        assert!(px.iter().all(|&c| (c >> 24) <= 128), "never past its alpha");
    }

    #[test]
    fn an_open_side_has_no_stroke_and_no_corner() {
        let style = FrameStyle::at_scale(CORAL, 1.0);
        // The left side is open: the top stroke runs to the edge, the left edge is clear.
        let px = paint_outline(100, 60, style, [true, true, true, false], 128);
        assert_eq!(
            pixel(&px, 100, 0, 0),
            0x806B_2A1F,
            "top stroke reaches the edge"
        );
        assert_eq!(
            pixel(&px, 100, 0, 59),
            0x806B_2A1F,
            "bottom stroke reaches the edge"
        );
        assert_eq!(pixel(&px, 100, 0, 30), 0, "no stroke on the open side");
        assert_eq!(pixel(&px, 100, 99, 0), 0, "the closed corners stay round");
    }

    #[test]
    fn an_empty_outline_has_no_pixels() {
        let style = FrameStyle::at_scale(CORAL, 1.0);
        assert!(paint_outline(0, 10, style, [true; 4], 128).is_empty());
        assert_eq!(paint_outline(7, 5, style, [true; 4], 128).len(), 35);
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

    /// Lengths of the runs of painted and clear pixels along `line`.
    fn runs(line: &[u32]) -> Vec<(bool, usize)> {
        let painted = line.iter().map(|&p| p != 0);
        painted.fold(Vec::new(), |mut runs, on| {
            match runs.last_mut() {
                Some((was, n)) if *was == on => *n += 1,
                _ => runs.push((on, 1)),
            }
            runs
        })
    }

    #[test]
    fn a_dashed_frame_is_clear_inside_and_cut_along_each_edge() {
        for (scale, dash, gap) in [(1.0, 6, 4), (2.0, 12, 8)] {
            let style = FrameStyle::at_scale(CORAL, scale).dashed(true);
            let (w, h) = (454, 314);
            let px = paint_frame(w, h, style);
            for y in style.stroke_px + 1..h - style.stroke_px - 1 {
                for x in style.radius_px..w - style.radius_px {
                    assert_eq!(pixel(&px, w, x, y), 0, "inside ({x}, {y})");
                }
            }
            let straight = |n: i32| style.radius_px..n - style.radius_px;
            let edges: [Vec<u32>; 4] = [
                straight(w).map(|x| pixel(&px, w, x, 0)).collect(),
                straight(w).map(|x| pixel(&px, w, x, h - 1)).collect(),
                straight(h).map(|y| pixel(&px, w, 0, y)).collect(),
                straight(h).map(|y| pixel(&px, w, w - 1, y)).collect(),
            ];
            for edge in edges {
                let runs = runs(&edge);
                assert!(runs.len() > 10, "{runs:?}");
                // The first and the last are cut by the corners.
                for &(on, n) in &runs[1..runs.len() - 1] {
                    let want: usize = if on { dash } else { gap };
                    assert!(n.abs_diff(want) <= 1, "{scale}: {runs:?}");
                }
            }
        }
    }

    #[test]
    fn a_dashed_corner_is_cut_too() {
        let style = FrameStyle::at_scale(CORAL, 3.0).dashed(true);
        let px = paint_frame(400, 400, style);
        let mid = f64::from(style.radius_px) - f64::from(style.stroke_px) / 2.0;
        let on_arc = |x_side: bool, y_side: bool| -> Vec<u32> {
            (0..=90)
                .map(|deg| {
                    let (sin, cos) = f64::from(deg).to_radians().sin_cos();
                    let r = f64::from(style.radius_px);
                    let (x, y) = ((r - mid * cos) as i32, (r - mid * sin) as i32);
                    let x = if x_side { 399 - x } else { x };
                    let y = if y_side { 399 - y } else { y };
                    pixel(&px, 400, x, y)
                })
                .collect()
        };
        for (right, bottom) in [(false, false), (true, false), (true, true), (false, true)] {
            assert!(runs(&on_arc(right, bottom)).len() >= 4, "{right} {bottom}");
        }
    }
}
