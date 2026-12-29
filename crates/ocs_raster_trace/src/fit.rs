//! Geometric fitting: RDP simplification, orthogonal snapping, collinear
//! merging, gap bridging, and Kåsa least-squares circle / arc fitting.

use crate::skeleton::RawChain;
use crate::{TraceOptions, TracedPrimitive};

#[inline]
fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn perp_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len <= 1e-12 {
        return dist(p, a);
    }
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len
}

/// Ramer-Douglas-Peucker simplification for an open or closed polyline.
pub fn rdp_simplify(points: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
    if points.len() <= 2 || tol <= 0.0 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0_usize, points.len() - 1)];
    while let Some((lo, hi)) = stack.pop() {
        if hi <= lo + 1 {
            continue;
        }
        let mut max_d = -1.0_f64;
        let mut idx = lo;
        for (i, &p) in points.iter().enumerate().take(hi).skip(lo + 1) {
            let d = perp_dist(p, points[lo], points[hi]);
            if d > max_d {
                max_d = d;
                idx = i;
            }
        }
        if max_d > tol {
            keep[idx] = true;
            stack.push((lo, idx));
            stack.push((idx, hi));
        }
    }
    points
        .iter()
        .enumerate()
        .filter_map(|(i, &p)| keep[i].then_some(p))
        .collect()
}

/// Snap nearly horizontal or vertical segments to exact 0° / 90°.
fn ortho_snap_points(points: &mut [[f64; 2]], closed: bool, max_deg: f64) {
    if points.len() < 2 || max_deg <= 0.0 {
        return;
    }
    let max_rad = max_deg.to_radians();
    let count = if closed { points.len() - 1 } else { points.len() - 1 };
    for i in 0..count {
        let a = points[i];
        let b = points[i + 1];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        if dx.hypot(dy) < 1e-6 {
            continue;
        }
        let ang = dy.atan2(dx).abs();
        if ang <= max_rad || (std::f64::consts::PI - ang).abs() <= max_rad {
            let mid_y = (a[1] + b[1]) * 0.5;
            points[i][1] = mid_y;
            points[i + 1][1] = mid_y;
        } else if (ang - std::f64::consts::FRAC_PI_2).abs() <= max_rad {
            let mid_x = (a[0] + b[0]) * 0.5;
            points[i][0] = mid_x;
            points[i + 1][0] = mid_x;
        }
    }
    if closed && points.len() >= 2 {
        let last = points.len() - 1;
        points[last] = points[0];
    }
}

/// For a closed polyline whose first and last vertex match, replace tiny
/// diagonal corner bevels (left over from morphological thinning) between a
/// horizontal edge and a vertical edge with their exact 90° intersection.
fn collapse_ortho_bevels(closed_pts: &[[f64; 2]], max_bevel_len: f64) -> Vec<[f64; 2]> {
    if closed_pts.len() < 4 {
        return closed_pts.to_vec();
    }
    let mut pts = closed_pts[..closed_pts.len() - 1].to_vec();
    let is_h = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]).abs() < 1e-2 && (b[0] - a[0]).abs() > 1e-2;
    let is_v = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).abs() < 1e-2 && (b[1] - a[1]).abs() > 1e-2;

    let mut changed = true;
    while changed && pts.len() >= 4 {
        changed = false;
        // 1) Remove collinear middle vertices on H/V runs.
        let n = pts.len();
        for i in 0..n {
            let p = pts[(i + n - 1) % n];
            let c = pts[i];
            let q = pts[(i + 1) % n];
            if (is_h(p, c) && is_h(c, q)) || (is_v(p, c) && is_v(c, q)) {
                pts.remove(i);
                changed = true;
                break;
            }
        }
        if changed || pts.len() < 5 {
            continue;
        }
        // 2) Collapse short diagonal bevel between perpendicular H and V edges.
        let n = pts.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let a = pts[i];
            let b = pts[j];
            if dist(a, b) > max_bevel_len {
                continue;
            }
            let prev = pts[(i + n - 1) % n];
            let next = pts[(j + 1) % n];
            let corner = if is_h(prev, a) && is_v(b, next) {
                Some([b[0], a[1]])
            } else if is_v(prev, a) && is_h(b, next) {
                Some([a[0], b[1]])
            } else {
                None
            };
            if let Some(c) = corner {
                pts[i] = c;
                pts.remove(j);
                changed = true;
                break;
            }
        }
    }

    if !pts.is_empty() {
        pts.push(pts[0]);
    }
    pts
}

/// Fit a circle using Kåsa algebraic least-squares. Returns `(center, radius, max_err)`.
fn fit_circle(points: &[[f64; 2]]) -> Option<([f64; 2], f64, f64)> {
    let n = points.len();
    if n < 8 {
        return None;
    }
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    for p in points {
        sum_x += p[0];
        sum_y += p[1];
    }
    let mx = sum_x / n as f64;
    let my = sum_y / n as f64;

    let (mut suu, mut suv, mut svv, mut suuu, mut svvv, mut suvv, mut svuu) =
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let u = p[0] - mx;
        let v = p[1] - my;
        let uu = u * u;
        let vv = v * v;
        suu += uu;
        suv += u * v;
        svv += vv;
        suuu += uu * u;
        svvv += vv * v;
        suvv += u * vv;
        svuu += v * uu;
    }
    let det = suu * svv - suv * suv;
    if det.abs() < 1e-9 {
        return None;
    }
    let rhs_u = 0.5 * (suuu + suvv);
    let rhs_v = 0.5 * (svvv + svuu);
    let uc = (rhs_u * svv - rhs_v * suv) / det;
    let vc = (suu * rhs_v - suv * rhs_u) / det;
    let cx = mx + uc;
    let cy = my + vc;
    let r_sq = uc * uc + vc * vc + (suu + svv) / n as f64;
    if !r_sq.is_finite() || r_sq <= 1.0 {
        return None;
    }
    let r = r_sq.sqrt();
    let max_err = points
        .iter()
        .map(|p| (dist(*p, [cx, cy]) - r).abs())
        .fold(0.0_f64, f64::max);
    Some(([cx, cy], r, max_err))
}

/// Lead the ends of a line that met a filled mark straight on until beside its
/// middle, so that the line on both sides of a dot stays one line.
fn lead_on(points: &mut [[f64; 2]], meets: [Option<[f64; 2]>; 2]) {
    let last = points.len() - 1;
    for (middle, end, before) in [(meets[0], 0, 1), (meets[1], last, last - 1)] {
        let Some(middle) = middle else {
            continue;
        };
        let from = points[before];
        let along = [points[end][0] - from[0], points[end][1] - from[1]];
        let to_middle = [middle[0] - from[0], middle[1] - from[1]];
        let t = (to_middle[0] * along[0] + to_middle[1] * along[1])
            / (along[0] * along[0] + along[1] * along[1]);
        if t > 1.0 {
            points[end] = [from[0] + along[0] * t, from[1] + along[1] * t];
        }
    }
}

fn chain_length(points: &[[f64; 2]]) -> f64 {
    points.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// Validate that `points` trace a genuine monotonic circular arc around
/// `center` with `radius`, returning `(start_angle, end_angle)` normalized in
/// `[0, TAU)` such that sweeping in the `+theta` direction in pixel space
/// (`y` down) follows `points` (never the complementary arc).
fn fit_arc_angles(points: &[[f64; 2]], center: [f64; 2], radius: f64) -> Option<(f64, f64)> {
    use std::f64::consts::{PI, TAU};
    if points.len() < 10 {
        return None;
    }
    let wrap_pi = |mut a: f64| {
        while a > PI {
            a -= TAU;
        }
        while a <= -PI {
            a += TAU;
        }
        a
    };
    let angle_of = |p: [f64; 2]| (p[1] - center[1]).atan2(p[0] - center[0]);

    let mut signed_sweep = 0.0_f64;
    let mut pos_sum = 0.0_f64;
    let mut neg_sum = 0.0_f64;
    let mut prev = angle_of(points[0]);
    for &p in &points[1..] {
        let cur = angle_of(p);
        let d = wrap_pi(cur - prev);
        signed_sweep += d;
        if d >= 0.0 {
            pos_sum += d;
        } else {
            neg_sum -= d;
        }
        prev = cur;
    }

    let abs_sweep = signed_sweep.abs();
    if !(0.25..=1.95 * PI).contains(&abs_sweep) {
        return None;
    }
    // Reject backtracking paths: minority direction must be < 15% of total angular travel.
    let minor = pos_sum.min(neg_sum);
    let major = pos_sum.max(neg_sum);
    if major <= 1e-6 || minor > major * 0.15 {
        return None;
    }
    // Reject near-straight chains (tiny sagitta) and chains whose length disagrees with the arc.
    let sagitta = radius * (1.0 - (abs_sweep * 0.5).cos());
    if sagitta < 1.5 {
        return None;
    }
    let expected_len = radius * abs_sweep;
    let actual_len = chain_length(points);
    if actual_len < expected_len * 0.7 || actual_len > expected_len * 1.45 {
        return None;
    }

    let first = angle_of(points[0]).rem_euclid(TAU);
    let last = angle_of(*points.last().unwrap()).rem_euclid(TAU);
    let (start, end) = if signed_sweep >= 0.0 {
        (first, last)
    } else {
        (last, first)
    };
    Some((start, end))
}

/// Convert raw chains into clean CAD primitives, merging collinear lines and
/// bridging tiny gaps.
pub fn fit_chains(chains: &[RawChain], opts: &TraceOptions) -> (Vec<TracedPrimitive>, bool) {
    let mut out = Vec::new();
    let mut truncated = false;
    let mut lines: Vec<([f64; 2], [f64; 2], f64)> = Vec::new();

    for chain in chains {
        if out.len() + lines.len() >= opts.max_primitives {
            truncated = true;
            break;
        }
        if chain.points.len() < 2 {
            continue;
        }
        if chain_length(&chain.points) < opts.min_length_px {
            continue;
        }

        // For smooth closed loops, try circle fitting BEFORE simplification.
        if chain.closed && chain.points.len() >= 12 {
            let sample = &chain.points[..chain.points.len() - 1];
            if let Some((center, radius, max_err)) = fit_circle(sample) {
                let tol = (radius * 0.08).clamp(1.2, 3.5);
                if max_err <= tol && radius >= opts.min_length_px {
                    // Check angular coverage spans nearly a full circle.
                    let mut angles: Vec<f64> = sample
                        .iter()
                        .map(|p| (p[1] - center[1]).atan2(p[0] - center[0]))
                        .collect();
                    angles.sort_by(|a, b| a.total_cmp(b));
                    let mut max_gap = 0.0_f64;
                    for i in 0..angles.len() {
                        let a = angles[i];
                        let b = if i + 1 < angles.len() {
                            angles[i + 1]
                        } else {
                            angles[0] + std::f64::consts::TAU
                        };
                        max_gap = max_gap.max(b - a);
                    }
                    if max_gap < 0.7 {
                        out.push(TracedPrimitive::Circle {
                            center,
                            radius,
                            width_px: chain.width_px,
                        });
                        continue;
                    }
                }
            }
        }

        let mut simp = if chain.closed {
            // Avoid losing the seam vertex on closed loops by simplifying two halves.
            let n = chain.points.len() - 1;
            let mid = n / 2;
            let mut a = rdp_simplify(&chain.points[..=mid], opts.simplify_tolerance_px);
            let b = rdp_simplify(&chain.points[mid..], opts.simplify_tolerance_px);
            a.extend_from_slice(&b[1..]);
            a
        } else {
            rdp_simplify(&chain.points, opts.simplify_tolerance_px)
        };

        if let Some(deg) = opts.ortho_snap_deg {
            ortho_snap_points(&mut simp, chain.closed, deg);
            if chain.closed {
                simp = collapse_ortho_bevels(&simp, (chain.width_px * 1.5).max(4.0));
            }
        }

        if !chain.closed {
            lead_on(&mut simp, chain.meets);
        }

        if simp.len() == 2 {
            let (a, b) = (simp[0], simp[1]);
            if dist(a, b) >= opts.min_length_px {
                lines.push((a, b, chain.width_px));
            }
        } else if chain.closed && simp.len() >= 4 {
            out.push(TracedPrimitive::Polyline {
                points: simp[..simp.len() - 1].to_vec(),
                closed: true,
                width_px: chain.width_px,
            });
        } else if simp.len() >= 3 {
            // Test if an open curved chain fits a circular arc cleanly.
            if !chain.closed && chain.points.len() >= 10 {
                if let Some((center, radius, max_err)) = fit_circle(&chain.points) {
                    let chord = dist(chain.points[0], *chain.points.last().unwrap());
                    let tol = (radius * 0.06).clamp(1.0, 2.5);
                    // A line with an end that bends aside is also near some arc: an
                    // arc has to follow the points far better than a line does.
                    let first = chain.points[0];
                    let last = chain.points[chain.points.len() - 1];
                    let bow = chain
                        .points
                        .iter()
                        .map(|&p| perp_dist(p, first, last))
                        .fold(0.0, f64::max);
                    if max_err <= tol.min(bow * 0.5)
                        && radius > chord * 0.45
                        && radius < chord * 8.0
                    {
                        if let Some((start_angle, end_angle)) =
                            fit_arc_angles(&chain.points, center, radius)
                        {
                            out.push(TracedPrimitive::Arc {
                                center,
                                radius,
                                start_angle,
                                end_angle,
                                width_px: chain.width_px,
                            });
                            continue;
                        }
                    }
                }
            }
            out.push(TracedPrimitive::Polyline {
                points: simp,
                closed: false,
                width_px: chain.width_px,
            });
        }
    }

    // Merge collinear line segments separated by at most `gap_bridge_px`.
    let merged = merge_collinear_lines(lines, opts.gap_bridge_px, opts.min_length_px);
    for (a, b, width_px) in merged {
        if out.len() >= opts.max_primitives {
            truncated = true;
            break;
        }
        out.push(TracedPrimitive::Line { a, b, width_px });
    }

    (out, truncated)
}

fn merge_collinear_lines(
    mut lines: Vec<([f64; 2], [f64; 2], f64)>,
    gap_bridge_px: f64,
    min_length_px: f64,
) -> Vec<([f64; 2], [f64; 2], f64)> {
    if lines.len() <= 1 || gap_bridge_px <= 0.0 {
        return lines;
    }
    let ang_tol = 2.0_f64.to_radians();
    let perp_tol = 1.5_f64;
    let mut changed = true;
    while changed {
        changed = false;
        let mut i = 0;
        while i < lines.len() {
            let (a1, b1, w1) = lines[i];
            let d1 = [b1[0] - a1[0], b1[1] - a1[1]];
            let l1 = d1[0].hypot(d1[1]);
            if l1 < 1e-6 {
                lines.remove(i);
                continue;
            }
            let u1 = [d1[0] / l1, d1[1] / l1];
            let mut j = i + 1;
            while j < lines.len() {
                let (a2, b2, w2) = lines[j];
                let d2 = [b2[0] - a2[0], b2[1] - a2[1]];
                let l2 = d2[0].hypot(d2[1]);
                if l2 < 1e-6 {
                    lines.remove(j);
                    continue;
                }
                let u2 = [d2[0] / l2, d2[1] / l2];
                let dot = (u1[0] * u2[0] + u1[1] * u2[1]).clamp(-1.0, 1.0).abs();
                if dot < ang_tol.cos() {
                    j += 1;
                    continue;
                }
                if perp_dist(a2, a1, b1) > perp_tol || perp_dist(b2, a1, b1) > perp_tol {
                    j += 1;
                    continue;
                }
                // Project both segments onto u1.
                let proj = |p: [f64; 2]| (p[0] - a1[0]) * u1[0] + (p[1] - a1[1]) * u1[1];
                let (t1a, t1b) = (0.0_f64, l1);
                let (t2a, t2b) = {
                    let p = proj(a2);
                    let q = proj(b2);
                    (p.min(q), p.max(q))
                };
                let gap = (t2a - t1b).max(t1a - t2b);
                if gap <= gap_bridge_px {
                    let t_min = t1a.min(t2a);
                    let t_max = t1b.max(t2b);
                    let new_a = [a1[0] + u1[0] * t_min, a1[1] + u1[1] * t_min];
                    let new_b = [a1[0] + u1[0] * t_max, a1[1] + u1[1] * t_max];
                    let new_w = (w1 * l1 + w2 * l2) / (l1 + l2);
                    lines[i] = (new_a, new_b, new_w);
                    lines.remove(j);
                    changed = true;
                    break;
                }
                j += 1;
            }
            if changed {
                break;
            }
            i += 1;
        }
    }
    lines
        .into_iter()
        .filter(|(a, b, _)| dist(*a, *b) >= min_length_px)
        .collect()
}
