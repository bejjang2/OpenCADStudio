//! Image preprocessing: RGBA → grayscale, adaptive Sauvola binarization,
//! connected-component speck removal, and projection-variance deskew.

use std::collections::VecDeque;

/// Binary image where `true` denotes a foreground (ink/stroke) pixel.
#[derive(Clone, Debug)]
pub struct BinaryImage {
    pub width: usize,
    pub height: usize,
    pub fg: Vec<bool>,
}

impl BinaryImage {
    #[inline]
    pub fn get(&self, x: isize, y: isize) -> bool {
        if x < 0 || y < 0 {
            return false;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height {
            return false;
        }
        self.fg[y * self.width + x]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, val: bool) {
        self.fg[y * self.width + x] = val;
    }
}

/// Composite straight RGBA over white and convert to luminance `[0, 255]`.
pub fn rgba_to_grayscale(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut gray = Vec::with_capacity(width * height);
    for px in rgba.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        let r = px[0] as f32 * a + 255.0 * (1.0 - a);
        let g = px[1] as f32 * a + 255.0 * (1.0 - a);
        let b = px[2] as f32 * a + 255.0 * (1.0 - a);
        let lum = (0.299 * r + 0.587 * g + 0.114 * b).round().clamp(0.0, 255.0);
        gray.push(lum as u8);
    }
    gray
}

/// Paint OCR/excluded pixel boxes to pure white (`255`) before binarization
/// so local adaptive thresholds around text regions stay clean.
pub fn apply_mask_rects_gray(
    gray: &mut [u8],
    width: usize,
    height: usize,
    rects: &[crate::MaskRect],
) {
    for rect in rects {
        if rect.width == 0 || rect.height == 0 || rect.x >= width || rect.y >= height {
            continue;
        }
        let x1 = rect.x.saturating_add(rect.width).min(width);
        let y1 = rect.y.saturating_add(rect.height).min(height);
        for y in rect.y..y1 {
            let row = y * width;
            gray[row + rect.x..row + x1].fill(255);
        }
    }
}

/// Clear foreground pixels inside excluded boxes after binarization so adaptive
/// window bleed near box edges cannot leave residual stroke fragments.
pub fn apply_mask_rects_binary(img: &mut BinaryImage, rects: &[crate::MaskRect]) {
    for rect in rects {
        if rect.width == 0 || rect.height == 0 || rect.x >= img.width || rect.y >= img.height {
            continue;
        }
        let x1 = rect.x.saturating_add(rect.width).min(img.width);
        let y1 = rect.y.saturating_add(rect.height).min(img.height);
        for y in rect.y..y1 {
            let row = y * img.width;
            img.fg[row + rect.x..row + x1].fill(false);
        }
    }
}

/// Fixed threshold binarization (dark pixels `< threshold` become foreground).
pub fn binarize_fixed(gray: &[u8], width: usize, height: usize, threshold: u8) -> BinaryImage {
    let fg = gray.iter().map(|&v| v < threshold).collect();
    BinaryImage { width, height, fg }
}

/// Integral-image Sauvola adaptive binarization in O(W * H) time.
/// Handles uneven lighting, shadows, and creased scans cleanly.
pub fn binarize_sauvola(gray: &[u8], width: usize, height: usize) -> BinaryImage {
    // Choose a window radius proportional to image size, clamped sensibly.
    let min_dim = width.min(height);
    let radius = (min_dim / 24).clamp(7, 25);
    let k = 0.25_f64;
    let r_dyn = 128.0_f64;

    let stride = width + 1;
    let mut sum = vec![0_f64; stride * (height + 1)];
    let mut sq_sum = vec![0_f64; stride * (height + 1)];

    for y in 0..height {
        let mut row_sum = 0.0_f64;
        let mut row_sq = 0.0_f64;
        let base = (y + 1) * stride;
        let prev = y * stride;
        for x in 0..width {
            let v = gray[y * width + x] as f64;
            row_sum += v;
            row_sq += v * v;
            sum[base + x + 1] = sum[prev + x + 1] + row_sum;
            sq_sum[base + x + 1] = sq_sum[prev + x + 1] + row_sq;
        }
    }

    // Compute a global Otsu-like threshold once so flat solid black interiors
    // (where local std ≈ 0) stay foreground while flat white paper stays white.
    let global_thresh = {
        let mut hist = [0_u32; 256];
        for &v in gray {
            hist[v as usize] += 1;
        }
        let total = gray.len() as f64;
        let sum_all: f64 = hist
            .iter()
            .enumerate()
            .map(|(i, &c)| i as f64 * c as f64)
            .sum();
        let (mut w_b, mut sum_b, mut best_var) = (0.0_f64, 0.0_f64, -1.0_f64);
        let (mut best_lo, mut best_hi) = (128_usize, 128_usize);
        for (t, &c) in hist.iter().enumerate() {
            w_b += c as f64;
            if w_b == 0.0 {
                continue;
            }
            let w_f = total - w_b;
            if w_f == 0.0 {
                break;
            }
            sum_b += t as f64 * c as f64;
            let m_b = sum_b / w_b;
            let m_f = (sum_all - sum_b) / w_f;
            let between = w_b * w_f * (m_b - m_f) * (m_b - m_f);
            if between > best_var + 1e-6 {
                best_var = between;
                best_lo = t;
                best_hi = t;
            } else if (between - best_var).abs() <= 1e-6 {
                best_hi = t;
            }
        }
        ((best_lo + best_hi) / 2) as f64
    };

    let mut fg = vec![false; width * height];
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let count = ((x1 - x0) * (y1 - y0)) as f64;
            let s = sum[y1 * stride + x1] - sum[y0 * stride + x1] - sum[y1 * stride + x0]
                + sum[y0 * stride + x0];
            let sq = sq_sum[y1 * stride + x1] - sq_sum[y0 * stride + x1]
                - sq_sum[y1 * stride + x0]
                + sq_sum[y0 * stride + x0];
            let mean = s / count;
            let var = (sq / count - mean * mean).max(0.0);
            let std = var.sqrt();
            let px = gray[y * width + x] as f64;
            let dark_cap = global_thresh.min(120.0);
            fg[y * width + x] = if mean < dark_cap && px < dark_cap {
                true
            } else if std > 4.0 {
                let thresh = mean * (1.0 + k * (std / r_dyn - 1.0));
                px < thresh.min(mean - 6.0)
            } else {
                false
            };
        }
    }

    BinaryImage { width, height, fg }
}

/// Remove 8-connected foreground components with fewer than `min_pixels`.
pub fn remove_specks(img: &mut BinaryImage, min_pixels: usize) {
    if min_pixels <= 1 {
        return;
    }
    let total = img.width * img.height;
    let mut visited = vec![false; total];
    let mut queue = VecDeque::new();
    let mut comp = Vec::new();
    let w = img.width as isize;
    let h = img.height as isize;

    for y in 0..img.height {
        for x in 0..img.width {
            let idx = y * img.width + x;
            if !img.fg[idx] || visited[idx] {
                continue;
            }
            comp.clear();
            visited[idx] = true;
            queue.push_back((x as isize, y as isize));
            while let Some((cx, cy)) = queue.pop_front() {
                comp.push((cx as usize, cy as usize));
                for dy in -1..=1_isize {
                    for dx in -1..=1_isize {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx + dx;
                        let ny = cy + dy;
                        if nx >= 0 && ny >= 0 && nx < w && ny < h {
                            let ni = ny as usize * img.width + nx as usize;
                            if img.fg[ni] && !visited[ni] {
                                visited[ni] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                }
            }
            if comp.len() < min_pixels {
                for &(px, py) in &comp {
                    img.set(px, py, false);
                }
            }
        }
    }
}

/// Estimate document skew angle in radians (`-10° ..= +10°`) by maximizing
/// horizontal + vertical projection profile variance on a subsampled grid.
pub fn estimate_skew_angle(img: &BinaryImage) -> f64 {
    let w = img.width;
    let h = img.height;
    if w < 16 || h < 16 {
        return 0.0;
    }
    // Sample foreground coordinates with an adaptive stride so even large images
    // estimate skew in a few milliseconds.
    let step = ((w.max(h)) / 320).max(1);
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    let mut pts = Vec::new();
    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            if img.fg[y * w + x] {
                pts.push((x as f64 - cx, y as f64 - cy));
            }
        }
    }
    if pts.len() < 12 {
        return 0.0;
    }

    let max_dim = w.max(h) as f64;
    let bins = (max_dim / (step as f64 * 1.5)).ceil().clamp(64.0, 512.0) as usize;
    let half = max_dim * 0.75;
    let scale = (bins - 1) as f64 / (2.0 * half);

    let score = |angle: f64| -> f64 {
        let (s, c) = angle.sin_cos();
        let mut h_hist = vec![0_u32; bins];
        let mut v_hist = vec![0_u32; bins];
        for &(x, y) in &pts {
            let rx = x * c - y * s;
            let ry = x * s + y * c;
            let bi = ((ry + half) * scale).round() as isize;
            let bj = ((rx + half) * scale).round() as isize;
            if bi >= 0 && (bi as usize) < bins {
                h_hist[bi as usize] += 1;
            }
            if bj >= 0 && (bj as usize) < bins {
                v_hist[bj as usize] += 1;
            }
        }
        let var = |hist: &[u32]| -> f64 {
            let mut sum_sq = 0.0_f64;
            for &v in hist {
                let vf = v as f64;
                sum_sq += vf * vf;
            }
            sum_sq
        };
        var(&h_hist) + var(&v_hist)
    };

    let base_score = score(0.0);
    let mut best_angle = 0.0_f64;
    let mut best_score = base_score;

    // Coarse pass: -10°..=+10° step 0.5°
    let mut deg = -10.0_f64;
    let mut coarse_sum = 0.0_f64;
    let mut coarse_count = 0usize;
    while deg <= 10.0 + 1e-9 {
        let rad = deg.to_radians();
        let sc = score(rad);
        coarse_sum += sc;
        coarse_count += 1;
        if sc > best_score {
            best_score = sc;
            best_angle = rad;
        }
        deg += 0.5;
    }
    let mean_score = if coarse_count > 0 {
        coarse_sum / coarse_count as f64
    } else {
        base_score
    };

    // Fine pass: ±0.5° around best_angle step 0.1°
    let center_deg = best_angle.to_degrees();
    let mut fdeg = center_deg - 0.5;
    while fdeg <= center_deg + 0.5 + 1e-9 {
        let rad = fdeg.to_radians();
        let sc = score(rad);
        if sc > best_score {
            best_score = sc;
            best_angle = rad;
        }
        fdeg += 0.1;
    }

    // Require a clear, sharp orthogonal peak so curved drawings (arcs/circles)
    // or near-aligned sheets are not spuriously rotated.
    if best_angle.abs() < 0.25_f64.to_radians()
        || best_score < base_score * 1.15
        || best_score < mean_score * 1.25
    {
        return 0.0;
    }
    best_angle
}

/// Rotate a 2D point around the image center by `angle_rad`.
#[inline]
pub fn rotate_point(p: [f64; 2], cx: f64, cy: f64, angle_rad: f64) -> [f64; 2] {
    let (s, c) = angle_rad.sin_cos();
    let dx = p[0] - cx;
    let dy = p[1] - cy;
    [dx * c - dy * s + cx, dx * s + dy * c + cy]
}
