//! Pure-Rust, WASM-safe raster image to 2D CAD vector tracing.
//!
//! Coordinates are returned in image pixel space with origin at the top-left
//! corner (`x` right, `y` down). Callers map pixels to drawing coordinates
//! using the image's placement transform.

pub mod classify;
pub mod fit;
pub mod outline;
pub mod preprocess;
pub mod skeleton;
pub mod solids;

pub use classify::{classify_stroke_widths, StrokeClass};

/// Axis-aligned rectangle in top-left pixel coordinates masked to white before
/// binarization and tracing (e.g., OCR-detected Korean/English text boxes so
/// characters do not decompose into noisy strokes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaskRect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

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
    /// Trace at most this many pixels, to protect memory/WASM: a larger image
    /// is traced at a fraction of its size.
    pub max_pixels: usize,
    /// Cap output primitive count to protect drawing responsiveness.
    pub max_primitives: usize,
    /// Pixel rectangles to mask out (paint white) before binarization/tracing.
    pub mask_rects: Vec<MaskRect>,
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
            mask_rects: Vec::new(),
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
    /// A filled mark (dot, arrowhead): its outline, filled inside.
    Solid { points: Vec<[f64; 2]> },
}

impl TracedPrimitive {
    fn enlarge(&mut self, by: f64) {
        let grow = |p: &mut [f64; 2]| *p = [p[0] * by, p[1] * by];
        match self {
            TracedPrimitive::Line { a, b, width_px } => {
                grow(a);
                grow(b);
                *width_px *= by;
            }
            TracedPrimitive::Arc {
                center,
                radius,
                width_px,
                ..
            }
            | TracedPrimitive::Circle {
                center,
                radius,
                width_px,
            } => {
                grow(center);
                *radius *= by;
                *width_px *= by;
            }
            TracedPrimitive::Polyline {
                points, width_px, ..
            } => {
                points.iter_mut().for_each(grow);
                *width_px *= by;
            }
            TracedPrimitive::Solid { points } => points.iter_mut().for_each(grow),
        }
    }

    /// Estimated stroke thickness in source image pixels.
    pub fn width_px(&self) -> f64 {
        match *self {
            TracedPrimitive::Line { width_px, .. }
            | TracedPrimitive::Arc { width_px, .. }
            | TracedPrimitive::Circle { width_px, .. }
            | TracedPrimitive::Polyline { width_px, .. } => width_px,
            TracedPrimitive::Solid { .. } => 0.0,
        }
    }

    /// Approximate geometric length in source image pixels (used to weight
    /// stroke-width histograms).
    pub fn approx_length_px(&self) -> f64 {
        use std::f64::consts::TAU;
        match self {
            TracedPrimitive::Line { a, b, .. } => (b[0] - a[0]).hypot(b[1] - a[1]),
            TracedPrimitive::Circle { radius, .. } => TAU * radius.abs(),
            TracedPrimitive::Arc {
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                let sweep = (end_angle - start_angle).rem_euclid(TAU);
                radius.abs() * sweep
            }
            TracedPrimitive::Solid { .. } => 0.0,
            TracedPrimitive::Polyline { points, closed, .. } => {
                if points.len() < 2 {
                    return 0.0;
                }
                let mut total = 0.0;
                for w in points.windows(2) {
                    total += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                }
                if *closed {
                    let a = points[points.len() - 1];
                    let b = points[0];
                    total += (b[0] - a[0]).hypot(b[1] - a[1]);
                }
                total
            }
        }
    }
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
    if pixels.checked_mul(4) != Some(rgba.len()) {
        return Err(TraceError::InvalidDimensions);
    }
    if pixels > opts.max_pixels {
        return trace_reduced(rgba, width, height, opts);
    }

    let mut gray = preprocess::rgba_to_grayscale(rgba, width, height);
    if !opts.mask_rects.is_empty() {
        preprocess::apply_mask_rects_gray(&mut gray, width, height, &opts.mask_rects);
    }
    let mut binary = match opts.threshold {
        Some(t) => preprocess::binarize_fixed(&gray, width, height, t),
        None => preprocess::binarize_sauvola(&gray, width, height),
    };
    if !opts.mask_rects.is_empty() {
        preprocess::apply_mask_rects_binary(&mut binary, &opts.mask_rects);
    }
    preprocess::remove_specks(&mut binary, opts.min_speck_pixels);

    let skew_angle_rad = if opts.deskew {
        preprocess::estimate_skew_angle(&binary)
    } else {
        0.0
    };

    let mut solids = Vec::new();
    let mut raw_chains = match opts.mode {
        TraceMode::Centerline => {
            let dist = skeleton::distance_transform(&binary);
            let marks = solids::take_solids(&mut binary, &dist, opts.min_speck_pixels);
            let skel = skeleton::zhang_suen_thin(&binary);
            let mut chains = skeleton::trace_skeleton(&skel, &dist);
            solids::meet(&mut chains, &marks, width);
            solids.extend(marks.into_iter().map(|mark| mark.outline));
            chains
        }
        TraceMode::Outline => outline::extract_outlines(&binary),
    };

    // Deskew the extracted chains in floating point before geometric fitting:
    // avoids nearest-neighbor stroke breaks and prevents border geometry from
    // clipping outside the image frame while aligning walls to CAD 0°/90° axes.
    if skew_angle_rad != 0.0 {
        let cx = width as f64 / 2.0;
        let cy = height as f64 / 2.0;
        for chain in raw_chains.iter_mut().chain(&mut solids) {
            for p in chain
                .points
                .iter_mut()
                .chain(chain.meets.iter_mut().flatten())
            {
                *p = preprocess::rotate_point(*p, cx, cy, skew_angle_rad);
            }
        }
    }

    let (mut primitives, mut truncated) = fit::fit_chains(&raw_chains, opts);
    let room = opts.max_primitives.saturating_sub(primitives.len());
    truncated |= solids.len() > room;
    primitives.extend(solids.into_iter().take(room).map(|solid| {
        let mut points = fit::rdp_simplify(&solid.points, SOLID_TOLERANCE_PX);
        // The outline ends where it began.
        points.pop();
        TracedPrimitive::Solid { points }
    }));

    Ok(TraceResult {
        primitives,
        skew_angle_rad,
        truncated,
    })
}

/// How far the outline of a filled mark may be from its pixels.
const SOLID_TOLERANCE_PX: f64 = 0.6;

/// A scan with more pixels than are traced at once (A3 at 400 dpi and up) is
/// traced at a whole fraction of its size and put back at its own size.
fn trace_reduced(
    rgba: &[u8],
    width: usize,
    height: usize,
    opts: &TraceOptions,
) -> Result<TraceResult, TraceError> {
    let step = (2..=width.min(height))
        .find(|k| width.div_ceil(*k) * height.div_ceil(*k) <= opts.max_pixels)
        .ok_or(TraceError::ImageTooLarge)?;
    let (small_w, small_h) = (width.div_ceil(step), height.div_ceil(step));
    let mut small = Vec::with_capacity(small_w * small_h * 4);
    for top in (0..height).step_by(step) {
        for left in (0..width).step_by(step) {
            let mut sum = [0_usize; 3];
            let mut count = 0;
            for y in top..(top + step).min(height) {
                for x in left..(left + step).min(width) {
                    let p = &rgba[(y * width + x) * 4..][..4];
                    let alpha = usize::from(p[3]);
                    for (total, value) in sum.iter_mut().zip(p) {
                        *total += (usize::from(*value) * alpha + 255 * (255 - alpha)) / 255;
                    }
                    count += 1;
                }
            }
            small.extend(sum.map(|total| (total / count) as u8));
            small.push(255);
        }
    }
    let small_opts = TraceOptions {
        mask_rects: opts
            .mask_rects
            .iter()
            .map(|r| MaskRect {
                x: r.x / step,
                y: r.y / step,
                width: r.x.saturating_add(r.width).div_ceil(step) - r.x / step,
                height: r.y.saturating_add(r.height).div_ceil(step) - r.y / step,
            })
            .collect(),
        ..opts.clone()
    };
    let mut result = trace_rgba(&small, small_w, small_h, &small_opts)?;
    for primitive in &mut result.primitives {
        primitive.enlarge(step as f64);
    }
    Ok(result)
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
            trace_rgba(&[0; 12], 2, 2, &opts).unwrap_err(),
            TraceError::InvalidDimensions
        );
    }

    #[test]
    fn a_large_image_is_reduced_and_comes_back_at_its_own_size() {
        let (w, h) = (640, 480);
        let mut buf = white_canvas(w, h);
        draw_thick_rect(&mut buf, w, h, 120, 100, 520, 380, 9);
        // What lies in a box to leave out stays out.
        draw_thick_rect(&mut buf, w, h, 20, 20, 60, 60, 5);
        let opts = TraceOptions {
            deskew: false,
            max_pixels: w * h / 5,
            mask_rects: vec![MaskRect {
                x: 10,
                y: 10,
                width: 61,
                height: 61,
            }],
            ..Default::default()
        };
        let res = trace_rgba(&buf, w, h, &opts).expect("a large image is traced");
        let [TracedPrimitive::Polyline {
            points,
            closed: true,
            width_px,
        }] = res.primitives.as_slice()
        else {
            panic!("expected 1 closed rectangle, got {:?}", res.primitives);
        };
        assert!((width_px - 9.0).abs() <= 4.0, "unexpected width {width_px}");
        for (axis, low, high) in [(0, 120.5, 520.5), (1, 100.5, 380.5)] {
            let min = points.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
            let max = points
                .iter()
                .map(|p| p[axis])
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(
                (min - low).abs() <= 3.0 && (max - high).abs() <= 3.0,
                "axis {axis}: {min}..{max}"
            );
        }
    }

    /// The bounds of a filled mark: left, top, right, bottom.
    fn bounds(points: &[[f64; 2]]) -> [f64; 4] {
        points.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            },
        )
    }

    fn solids(res: &TraceResult) -> Vec<[f64; 4]> {
        res.primitives
            .iter()
            .filter_map(|p| match p {
                TracedPrimitive::Solid { points } => Some(bounds(points)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_filled_dot_on_a_line_stays_a_filled_dot() {
        // A black dot in a signal drawing means something. Thinning shrinks it to a point.
        let (w, h) = (300, 120);
        let mut buf = white_canvas(w, h);
        draw_thick_rect(&mut buf, w, h, 20, 60, 280, 60, 3);
        draw_circle(&mut buf, w, h, 150.0, 60.0, 0.0, 12.0);
        let res = trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds");
        let found = solids(&res);
        assert_eq!(found.len(), 1, "expected 1 dot, got {:?}", res.primitives);
        for (side, want) in found[0].iter().zip([138.0, 48.0, 163.0, 73.0]) {
            assert!((side - want).abs() <= 3.0, "dot at {:?}", found[0]);
        }
        let [TracedPrimitive::Line { a, b, width_px }] =
            &res.primitives[..res.primitives.len() - 1]
        else {
            panic!("the line goes on through the dot, got {:?}", res.primitives);
        };
        assert!(
            (a[0].min(b[0]) - 20.0).abs() < 4.0 && (a[0].max(b[0]) - 280.0).abs() < 4.0,
            "{a:?} {b:?}"
        );
        assert!(
            *width_px < 5.0,
            "the dot does not make its line thick: {width_px}"
        );
    }

    #[test]
    fn a_filled_arrowhead_keeps_its_tip_and_its_line_stays_straight() {
        // The line runs 4 pixels beside the middle of the arrowhead, as in real drawings.
        let (w, h) = (400, 260);
        let mut buf = white_canvas(w, h);
        draw_thick_rect(&mut buf, w, h, 30, 44, 370, 44, 3);
        draw_thick_rect(&mut buf, w, h, 30, 120, 370, 220, 11);
        for x in 0..60_isize {
            for dy in -(x / 3)..=(x / 3) {
                set_px(&mut buf, w, h, 200 + x, 40 + dy, 0);
            }
        }
        let res = trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds");
        let found = solids(&res);
        assert_eq!(
            found.len(),
            1,
            "only the arrowhead is a filled mark: {found:?}"
        );
        for (side, want) in found[0].iter().zip([200.0, 21.0, 260.0, 60.0]) {
            assert!((side - want).abs() <= 6.0, "arrowhead at {:?}", found[0]);
        }
        let lines: Vec<_> = res
            .primitives
            .iter()
            .filter(|p| !matches!(p, TracedPrimitive::Solid { .. }))
            .collect();
        let [TracedPrimitive::Polyline { closed: true, .. }, TracedPrimitive::Line { a, b, .. }] =
            lines.as_slice()
        else {
            panic!("one rectangle and one line stay, got {lines:?}");
        };
        assert!(
            (a[0] - b[0]).abs() > 330.0 && (a[1] - 44.5).abs() < 1.0 && (b[1] - 44.5).abs() < 1.0,
            "{a:?} {b:?}"
        );
    }

    #[test]
    fn lines_that_cross_make_no_mark_but_a_dot_on_a_crossing_does() {
        let (w, h) = (360, 120);
        let mut buf = white_canvas(w, h);
        for y in -50..=50_isize {
            for x in -50..=50_isize {
                let cross = x.abs() <= 1 || y.abs() <= 1;
                let lamp = cross || (x - y).abs() <= 1 || (x + y).abs() <= 1;
                let dot = cross || x * x + y * y <= 49;
                for (middle, on) in [(60, lamp), (180, cross), (300, dot)] {
                    if on {
                        set_px(&mut buf, w, h, middle + x, 60 + y, 0);
                    }
                }
            }
        }
        let found =
            solids(&trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds"));
        assert_eq!(found.len(), 1, "only the dot is a filled mark: {found:?}");
        assert!(
            found[0][0] > 280.0,
            "only the dot is a filled mark: {found:?}"
        );
    }

    #[test]
    fn a_straight_line_with_a_bent_end_is_no_arc() {
        // Where lines meet, thinning pulls the end of a line aside by a few pixels.
        let points = (0..94)
            .map(|x: i32| [f64::from(x), f64::from((x - 87).max(0) / 2)])
            .collect();
        let chain = skeleton::RawChain {
            points,
            closed: false,
            width_px: 3.0,
            meets: [None; 2],
        };
        let (found, _) = fit::fit_chains(&[chain], &TraceOptions::default());
        assert!(
            matches!(found.as_slice(), [TracedPrimitive::Polyline { .. }]),
            "{found:?}"
        );
    }

    #[test]
    fn the_dashes_of_a_thick_dashed_line_stay_lines() {
        let (w, h) = (400, 160);
        let mut buf = white_canvas(w, h);
        for (y, thick, dash) in [(30, 7, 20), (70, 9, 28), (120, 12, 40)] {
            for left in (20..360).step_by(dash * 8 / 5) {
                for x in left..left + dash {
                    for y in y..y + thick {
                        set_px(&mut buf, w, h, x as isize, y, 0);
                    }
                }
            }
        }
        let res = trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds");
        assert_eq!(res.primitives.len(), 11 + 8 + 6);
        let line = |p: &TracedPrimitive| matches!(p, TracedPrimitive::Line { .. });
        assert!(res.primitives.iter().all(line), "{:?}", res.primitives);
    }

    #[test]
    fn a_shape_with_a_hole_is_not_filled_up() {
        let (w, h) = (200, 120);
        let mut buf = white_canvas(w, h);
        draw_circle(&mut buf, w, h, 60.0, 60.0, 0.0, 24.0);
        for y in 57..64 {
            for x in 62..69 {
                set_px(&mut buf, w, h, x, y, 255);
            }
        }
        draw_circle(&mut buf, w, h, 140.0, 60.0, 0.0, 24.0);
        set_px(&mut buf, w, h, 150, 60, 255);
        let found =
            solids(&trace_rgba(&buf, w, h, &TraceOptions::default()).expect("trace succeeds"));
        assert_eq!(
            found.len(),
            1,
            "a speck of paper is no hole, a window is: {found:?}"
        );
        assert!(
            found[0][0] > 100.0,
            "the shape with the window is not filled: {found:?}"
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

    #[test]
    fn mask_rects_suppress_text_region_while_keeping_outer_walls() {
        let (w, h) = (180, 140);
        let mut buf = white_canvas(w, h);
        // Outer structural room rectangle.
        draw_thick_rect(&mut buf, w, h, 20, 20, 160, 120, 5);
        // Simulate Hangul character strokes sitting inside the room (x: 65..115, y: 55..85).
        for y in 60..=80 {
            set_px(&mut buf, w, h, 75, y as isize, 0);
            set_px(&mut buf, w, h, 76, y as isize, 0);
            set_px(&mut buf, w, h, 100, y as isize, 0);
            set_px(&mut buf, w, h, 101, y as isize, 0);
        }
        for x in 70..=105 {
            set_px(&mut buf, w, h, x as isize, 70, 0);
            set_px(&mut buf, w, h, x as isize, 71, 0);
        }

        // Without masking, the text strokes produce extra primitives.
        let unmasked = trace_rgba(
            &buf,
            w,
            h,
            &TraceOptions {
                deskew: false,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(unmasked.primitives.len() > 1);

        // With OCR text box masked, only the outer wall rectangle remains.
        let masked = trace_rgba(
            &buf,
            w,
            h,
            &TraceOptions {
                deskew: false,
                mask_rects: vec![MaskRect {
                    x: 62,
                    y: 52,
                    width: 56,
                    height: 36,
                }],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            masked.primitives.len(),
            1,
            "expected only the outer wall after masking text, got {:?}",
            masked.primitives
        );
    }

    #[test]
    fn classify_stroke_widths_splits_thick_and_thin_while_keeping_uniform_standard() {
        let uniform = vec![
            TracedPrimitive::Line {
                a: [0.0, 0.0],
                b: [100.0, 0.0],
                width_px: 3.8,
            },
            TracedPrimitive::Line {
                a: [0.0, 50.0],
                b: [100.0, 50.0],
                width_px: 4.2,
            },
        ];
        assert_eq!(
            classify_stroke_widths(&uniform),
            vec![StrokeClass::Standard, StrokeClass::Standard]
        );

        let mixed = vec![
            // Thick walls (~7 px)
            TracedPrimitive::Line {
                a: [0.0, 0.0],
                b: [120.0, 0.0],
                width_px: 7.2,
            },
            TracedPrimitive::Line {
                a: [0.0, 80.0],
                b: [120.0, 80.0],
                width_px: 6.8,
            },
            // Thin dimension & extension lines (~1.8 px)
            TracedPrimitive::Line {
                a: [10.0, 10.0],
                b: [110.0, 10.0],
                width_px: 1.7,
            },
            TracedPrimitive::Line {
                a: [10.0, 5.0],
                b: [10.0, 20.0],
                width_px: 2.0,
            },
        ];
        assert_eq!(
            classify_stroke_widths(&mixed),
            vec![
                StrokeClass::Thick,
                StrokeClass::Thick,
                StrokeClass::Thin,
                StrokeClass::Thin,
            ]
        );
    }
}
