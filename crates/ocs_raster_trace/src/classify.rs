//! Stroke-width histogram classification for automatic CAD layer separation
//! (e.g., thick structural walls vs. thin dimension/hatch/annotation lines).

use crate::TracedPrimitive;

/// Semantic stroke-weight tier inferred from the traced image's stroke-width
/// distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeClass {
    /// Primary walls, outer contours, and heavy structural outlines.
    Thick,
    /// Uniform/standard linework when widths do not split cleanly into tiers.
    Standard,
    /// Fine lines: dimensions, extension lines, hatches, and center marks.
    Thin,
}

/// Classify each traced primitive into `Thick`, `Thin`, or `Standard` using a
/// length-weighted 1D Otsu split on `width_px`.
///
/// Drawings whose stroke widths are nearly uniform (`max / min < 1.45` or
/// `max - min < 1.0 px`) stay `StrokeClass::Standard` so single-weight sketches
/// are never split arbitrarily across layers.
pub fn classify_stroke_widths(primitives: &[TracedPrimitive]) -> Vec<StrokeClass> {
    if primitives.len() < 2 {
        return vec![StrokeClass::Standard; primitives.len()];
    }

    let mut samples: Vec<(f64, f64)> = Vec::with_capacity(primitives.len());
    let mut min_w = f64::INFINITY;
    let mut max_w = 0.0_f64;
    for prim in primitives {
        let w = prim.width_px();
        if w.is_finite() && w > 0.0 {
            min_w = min_w.min(w);
            max_w = max_w.max(w);
            let weight = prim.approx_length_px().max(1.0);
            samples.push((w, weight));
        }
    }

    if samples.len() < 2
        || !min_w.is_finite()
        || min_w <= 0.0
        || (max_w - min_w) < 1.0
        || (max_w / min_w) < 1.45
    {
        return vec![StrokeClass::Standard; primitives.len()];
    }

    // Build a fine length-weighted histogram over [min_w, max_w] and maximize
    // between-class variance (Otsu's method) to find the natural pen-weight split.
    const BINS: usize = 64;
    let span = max_w - min_w;
    let mut hist = [0.0_f64; BINS];
    let mut total_weight = 0.0_f64;
    let mut weighted_sum = 0.0_f64;
    for &(w, weight) in &samples {
        let idx = (((w - min_w) / span) * (BINS - 1) as f64)
            .round()
            .clamp(0.0, (BINS - 1) as f64) as usize;
        hist[idx] += weight;
        total_weight += weight;
        weighted_sum += w * weight;
    }

    let mut bin_sum = [0.0_f64; BINS];
    for &(w, weight) in &samples {
        let idx = (((w - min_w) / span) * (BINS - 1) as f64)
            .round()
            .clamp(0.0, (BINS - 1) as f64) as usize;
        bin_sum[idx] += w * weight;
    }

    let mut w_thin = 0.0_f64;
    let mut sum_thin = 0.0_f64;
    let mut best_var = -1.0_f64;
    let mut best_lo = 0_usize;
    let mut best_hi = 0_usize;
    for bin in 0..(BINS - 1) {
        w_thin += hist[bin];
        sum_thin += bin_sum[bin];
        let w_thick = total_weight - w_thin;
        if w_thin <= 1e-9 || w_thick <= 1e-9 {
            continue;
        }
        let m_thin = sum_thin / w_thin;
        let m_thick = (weighted_sum - sum_thin) / w_thick;
        let between = w_thin * w_thick * (m_thick - m_thin) * (m_thick - m_thin);
        if between > best_var + 1e-9 {
            best_var = between;
            best_lo = bin;
            best_hi = bin;
        } else if (between - best_var).abs() <= 1e-9 {
            best_hi = bin;
        }
    }

    if best_var <= 0.0 {
        return vec![StrokeClass::Standard; primitives.len()];
    }

    // Threshold sits at the midpoint of the optimal plateau between thin & thick bins.
    let split_bin = 0.5 * (best_lo + best_hi) as f64 + 0.5;
    let threshold = min_w + (split_bin / (BINS - 1) as f64) * span;

    // Verify the resulting two classes actually have a meaningful separation.
    let (mut thin_w_sum, mut thin_wt, mut thick_w_sum, mut thick_wt) = (0.0, 0.0, 0.0, 0.0);
    for &(w, weight) in &samples {
        if w >= threshold {
            thick_w_sum += w * weight;
            thick_wt += weight;
        } else {
            thin_w_sum += w * weight;
            thin_wt += weight;
        }
    }
    if thin_wt <= 0.0 || thick_wt <= 0.0 {
        return vec![StrokeClass::Standard; primitives.len()];
    }
    let mean_thin = thin_w_sum / thin_wt;
    let mean_thick = thick_w_sum / thick_wt;
    if (mean_thick - mean_thin) < 0.8 || (mean_thick / mean_thin.max(1e-6)) < 1.35 {
        return vec![StrokeClass::Standard; primitives.len()];
    }

    primitives
        .iter()
        .map(|p| {
            let w = p.width_px();
            if !w.is_finite() || w <= 0.0 {
                StrokeClass::Standard
            } else if w >= threshold {
                StrokeClass::Thick
            } else {
                StrokeClass::Thin
            }
        })
        .collect()
}
