//! Pure-Rust, WASM-safe raster image to 2D CAD vector tracing.
//!
//! Coordinates are returned in image pixel space with origin at the top-left
//! corner (`x` right, `y` down). Callers map pixels to drawing coordinates
//! using the image's placement transform.

pub mod fit;
pub mod outline;
pub mod preprocess;
pub mod skeleton;

/// How foreground ink in a raster image is turned into CAD geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceMode {
    /// 2D CAD line drawings: 1 px skeleton centerline + distance-transform width.
    #[default]
    Centerline,
    /// Logos and filled shapes: closed contour outlines.
    Outline,
}

/// Parameters controlling raster preprocessing, tracing, and geometric fitting.
#[derive(Clone, Debug)]
pub struct TraceOptions {
    pub mode: TraceMode,
    /// `None` uses Sauvola adaptive binarization; `Some(t)` uses fixed threshold `t`.
    pub threshold: Option<u8>,
    /// Foreground components smaller than this pixel count are removed as noise.
    pub min_speck_pixels: usize,
    /// Automatically estimate and correct document skew (`-10°..=+10°`).
    pub deskew: bool,
    /// Ramer-Douglas-Peucker simplification tolerance in pixels.
    pub simplify_tolerance_px: f64,
    /// Snap near-horizontal / near-vertical segments within this angle (degrees).
    pub ortho_snap_deg: Option<f64>,
    /// Bridge collinear line gaps up to this distance in pixels.
    pub gap_bridge_px: f64,
    /// Discard primitives shorter than this length in pixels.
    pub min_length_px: f64,
    /// Refuse images larger than this pixel count to protect memory/WASM.
    pub max_pixels: usize,
    /// Cap output primitive count to protect drawing responsiveness.
    pub max_primitives: usize,
}

impl Default for TraceOptions {
    fn default() -> Self {
        Self {
            mode: TraceMode::Centerline,
            threshold: None,
            min_speck_pixels: 8,
            deskew: true,
            simplify_tolerance_px: 1.25,
            ortho_snap_deg: Some(2.5),
            gap_bridge_px: 3.0,
            min_length_px: 3.0,
            max_pixels: 25_000_000,
            max_primitives: 65_536,
        }
    }
}

/// A 2D vector primitive extracted in pixel coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum TracedPrimitive {
    Line {
        a: [f64; 2],
        b: [f64; 2],
        width_px: f64,
    },
    Arc {
        center: [f64; 2],
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        width_px: f64,
    },
    Circle {
        center: [f64; 2],
        radius: f64,
        width_px: f64,
    },
    Polyline {
        points: Vec<[f64; 2]>,
        closed: bool,
        width_px: f64,
    },
}

/// Result of tracing an RGBA raster image.
#[derive(Clone, Debug, Default)]
pub struct TraceResult {
    pub primitives: Vec<TracedPrimitive>,
    /// Estimated skew angle (radians) corrected during tracing.
    pub skew_angle_rad: f64,
    /// `true` when output was stopped at `TraceOptions::max_primitives`.
    pub truncated: bool,
}

/// Validation errors returned before tracing runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceError {
    InvalidDimensions,
    ImageTooLarge,
}

impl std::fmt::Display for TraceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TraceError::InvalidDimensions => write!(f, "Invalid raster image dimensions"),
            TraceError::ImageTooLarge => write!(f, "Raster image exceeds tracing pixel limit"),
        }
    }
}

impl std::error::Error for TraceError {}

/// Trace straight RGBA pixels (`width * height * 4` bytes, rows top-down) into
/// clean 2D CAD primitives.
pub fn trace_rgba(
    rgba: &[u8],
    width: usize,
    height: usize,
    opts: &TraceOptions,
) -> Result<TraceResult, TraceError> {
    if width == 0 || height == 0 {
        return Err(TraceError::InvalidDimensions);
    }
    let pixels = width
        .checked_mul(height)
        .ok_or(TraceError::ImageTooLarge)?;
    if pixels > opts.max_pixels {
        return Err(TraceError::ImageTooLarge);
    }
    if pixels.checked_mul(4) != Some(rgba.len()) {
        return Err(TraceError::InvalidDimensions);
    }

    let gray = preprocess::rgba_to_grayscale(rgba, width, height);
    let mut binary = match opts.threshold {
        Some(t) => preprocess::binarize_fixed(&gray, width, height, t),
        None => preprocess::binarize_sauvola(&gray, width, height),
    };
    preprocess::remove_specks(&mut binary, opts.min_speck_pixels);

    let skew_angle_rad = if opts.deskew {
        preprocess::estimate_skew_angle(&binary)
    } else {
        0.0
    };

    let mut raw_chains = match opts.mode {
        TraceMode::Centerline => {
            let dist = skeleton::distance_transform(&binary);
            let skel = skeleton::zhang_suen_thin(&binary);
            skeleton::trace_skeleton(&skel, &dist)
        }
        TraceMode::Outline => outline::extract_outlines(&binary),
    };

    // Deskew the extracted chains in floating point before geometric fitting:
    // avoids nearest-neighbor stroke breaks and prevents border geometry from
    // clipping outside the image frame while aligning walls to CAD 0°/90° axes.
    if skew_angle_rad != 0.0 {
        let cx = width as f64 / 2.0;
        let cy = height as f64 / 2.0;
        for chain in &mut raw_chains {
            for p in &mut chain.points {
                *p = preprocess::rotate_point(*p, cx, cy, skew_angle_rad);
            }
        }
    }

    let (primitives, truncated) = fit::fit_chains(&raw_chains, opts);

    Ok(TraceResult {
        primitives,
        skew_angle_rad,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white_canvas(w: usize, h: usize) -> Vec<u8> {
        vec![255_u8; w * h * 4]
    }

    fn set_px(buf: &mut [u8], w: usize, h: usize, x: isize, y: isize, v: u8) {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let i = (y as usize * w + x as usize) * 4;
            buf[i] = v;
            buf[i + 1] = v;
            buf[i + 2] = v;
            buf[i + 3] = 255;
        }
    }

    fn draw_thick_rect(buf: &mut [u8], w: usize, h: usize, x0: usize, y0: usize, x1: usize, y1: usize, t: usize) {
        let half = (t / 2) as isize;
        for y in y0..=y1 {
            for d in -half..=half {
                set_px(buf, w, h, x0 as isize + d, y as isize, 0);
                set_px(buf, w, h, x1 as isize + d, y as isize, 0);
            }
        }
        for x in x0..=x1 {
            for d in -half..=half {
                set_px(buf, w, h, x as isize, y0 as isize + d, 0);
                set_px(buf, w, h, x as isize, y1 as isize + d, 0);
            }
        }
    }

    fn draw_circle(buf: &mut [u8], w: usize, h: usize, cx: f64, cy: f64, r: f64, half_t: f64) {
        for y in 0..h {
            for x in 0..w {
                let d = ((x as f64 - cx).hypot(y as f64 - cy) - r).abs();
                if d <= half_t {
                    set_px(buf, w, h, x as isize, y as isize, 0);
                }
            }
        }
    }

    #[test]
    fn traces_thick_rectangle_as_single_centerline_loop() {
        let (w, h) = (160, 120);
        let mut buf = white_canvas(w, h);
        draw_thick_rect(&mut buf, w, h, 30, 25, 130, 95, 5);
        let opts = TraceOptions {
            deskew: false,
            ..Default::default()
        };
        let res = trace_rgba(&buf, w, h, &opts).expect("trace succeeds");
        assert!(!res.truncated);
        assert_eq!(res.primitives.len(), 1, "expected 1 closed rectangle, got {:?}", res.primitives);
        match &res.primitives[0] {
            TracedPrimitive::Polyline { points, closed, width_px } => {
                assert!(*closed);
                assert_eq!(points.len(), 4, "expected 4 corners, got {points:?}");
                assert!(*width_px >= 3.0 && *width_px <= 7.0, "unexpected width {width_px}");
                let min_x = points.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
                let max_x = points.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
                let min_y = points.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
                let max_y = points.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
                assert!((min_x - 30.5).abs() <= 1.5, "min_x={min_x}");
                assert!((max_x - 130.5).abs() <= 1.5, "max_x={max_x}");
                assert!((min_y - 25.5).abs() <= 1.5, "min_y={min_y}");
                assert!((max_y - 95.5).abs() <= 1.5, "max_y={max_y}");
            }
            other => panic!("expected closed polyline, got {other:?}"),
        }
    }

    #[test]
    fn traces_circle_as_circle_primitive() {
        let (w, h) = (160, 160);
        let mut buf = white_canvas(w, h);
        draw_circle(&mut buf, w, h, 80.0, 80.0, 40.0, 1.5);
        let opts = TraceOptions {
            deskew: false,
            ..Default::default()
        };
        let res = trace_rgba(&buf, w, h, &opts).expect("trace succeeds");
        assert_eq!(res.primitives.len(), 1, "got {:?}", res.primitives);
        match &res.primitives[0] {
            TracedPrimitive::Circle { center, radius, .. } => {
                assert!((center[0] - 80.5).abs() <= 2.0, "cx={}", center[0]);
                assert!((center[1] - 80.5).abs() <= 2.0, "cy={}", center[1]);
                assert!((radius - 40.0).abs() <= 2.0, "r={radius}");
            }
            other => panic!("expected Circle, got {other:?}"),
        }
    }

    #[test]
    fn removes_specks_and_handles_shadow_gradient() {
        let (w, h) = (160, 120);
        let mut buf = white_canvas(w, h);
        // Background shading gradient from 255 down to 165.
        for y in 0..h {
            for x in 0..w {
                let shade = (255.0 - (x as f64 / w as f64) * 90.0) as u8;
                set_px(&mut buf, w, h, x as isize, y as isize, shade);
            }
        }
        draw_thick_rect(&mut buf, w, h, 30, 25, 130, 95, 5);
        // Add isolated 1-2px noise specks.
        set_px(&mut buf, w, h, 10, 10, 0);
        set_px(&mut buf, w, h, 11, 10, 0);
        set_px(&mut buf, w, h, 145, 105, 0);

        let res = trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds");
        assert_eq!(res.primitives.len(), 1, "specks should be removed: {:?}", res.primitives);
    }

    #[test]
    fn outline_mode_traces_filled_square() {
        let (w, h) = (80, 80);
        let mut buf = white_canvas(w, h);
        for y in 20..60 {
            for x in 20..60 {
                set_px(&mut buf, w, h, x as isize, y as isize, 0);
            }
        }
        let opts = TraceOptions {
            mode: TraceMode::Outline,
            deskew: false,
            ..Default::default()
        };
        let res = trace_rgba(&buf, w, h, &opts).expect("trace succeeds");
        assert_eq!(res.primitives.len(), 1, "got {:?}", res.primitives);
        assert!(matches!(
            &res.primitives[0],
            TracedPrimitive::Polyline { closed: true, .. }
        ));
    }

    #[test]
    fn validates_limits_and_dimensions() {
        let opts = TraceOptions {
            max_pixels: 100,
            ..Default::default()
        };
        assert_eq!(trace_rgba(&[], 0, 10, &opts).unwrap_err(), TraceError::InvalidDimensions);
        assert_eq!(
            trace_rgba(&vec![0; 10 * 11 * 4], 10, 11, &opts).unwrap_err(),
            TraceError::ImageTooLarge
        );
        assert_eq!(
            trace_rgba(&[0; 12], 2, 2, &opts).unwrap_err(),
            TraceError::InvalidDimensions
        );
    }

    #[test]
    fn deskews_tilted_rectangle() {
        let (w, h) = (200, 160);
        let mut buf = white_canvas(w, h);
        let angle = 3.0_f64.to_radians();
        let (s, c) = angle.sin_cos();
        let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
        for y in 0..h {
            for x in 0..w {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let rx = dx * c + dy * s;
                let ry = -dx * s + dy * c;
                let on_x = (rx.abs() - 60.0).abs() <= 2.0 && ry.abs() <= 40.0;
                let on_y = (ry.abs() - 40.0).abs() <= 2.0 && rx.abs() <= 60.0;
                if on_x || on_y {
                    set_px(&mut buf, w, h, x as isize, y as isize, 0);
                }
            }
        }
        let res = trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds");
        assert!(
            res.skew_angle_rad.abs() > 1.5_f64.to_radians(),
            "expected detected skew ~3°, got {}°",
            res.skew_angle_rad.to_degrees()
        );
        assert!(!res.primitives.is_empty());
    }

    #[test]
    fn traces_open_semicircle_arcs_with_correct_midpoint_in_all_four_orientations() {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        // Sweep a 180° arc in pixel space (y down) starting at four orientations:
        // right-bottom-left (0..PI), bottom-left-top (PI/2..3PI/2),
        // left-top-right (PI..2PI), top-right-bottom (3PI/2..5PI/2).
        for (idx, start_rad) in [0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2].into_iter().enumerate() {
            let (w, h) = (160, 160);
            let mut buf = white_canvas(w, h);
            let (cx, cy, r) = (80.0_f64, 80.0_f64, 42.0_f64);
            for step in 0..=360 {
                let a = start_rad + PI * step as f64 / 360.0;
                let px = cx + r * a.cos();
                let py = cy + r * a.sin();
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        set_px(&mut buf, w, h, px.round() as isize + dx, py.round() as isize + dy, 0);
                    }
                }
            }
            let opts = TraceOptions {
                deskew: false,
                ..Default::default()
            };
            let res = trace_rgba(&buf, w, h, &opts).expect("trace succeeds");
            let [TracedPrimitive::Arc { center, radius, start_angle, end_angle, .. }] =
                res.primitives.as_slice()
            else {
                panic!("orientation {idx}: expected 1 Arc, got {:?}", res.primitives);
            };
            let sweep = (end_angle - start_angle).rem_euclid(TAU);
            let mid_ang = start_angle + sweep * 0.5;
            let actual_mid = [center[0] + radius * mid_ang.cos(), center[1] + radius * mid_ang.sin()];
            let expected_ang = start_rad + FRAC_PI_2;
            let expected_mid = [cx + 0.5 + r * expected_ang.cos(), cy + 0.5 + r * expected_ang.sin()];
            let err = (actual_mid[0] - expected_mid[0]).hypot(actual_mid[1] - expected_mid[1]);
            assert!(
                err <= 4.0,
                "orientation {idx}: arc flipped! actual_mid={actual_mid:?} expected={expected_mid:?} start={start_angle} end={end_angle}"
            );
        }
    }
}
