//! Centerline extraction: 2-pass Chamfer distance transform (stroke width),
//! Zhang-Suen connectivity-preserving thinning, and skeleton graph tracing.

use crate::preprocess::BinaryImage;

/// A traced raw pixel chain before geometric fitting.
#[derive(Clone, Debug)]
pub struct RawChain {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub width_px: f64,
    /// The middle of the filled mark that the chain met at its start and at its end.
    pub meets: [Option<[f64; 2]>; 2],
}

/// 2-pass Chamfer (3-4) distance transform approximating Euclidean distance
/// from each foreground pixel to the nearest background pixel.
pub fn distance_transform(img: &BinaryImage) -> Vec<f32> {
    let w = img.width;
    let h = img.height;
    let inf = (w + h) as f32 * 4.0;
    let mut dist = vec![0.0_f32; w * h];
    for i in 0..w * h {
        if img.fg[i] {
            dist[i] = inf;
        }
    }

    // Forward pass
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut d = dist[i];
            if d == 0.0 {
                continue;
            }
            if x > 0 {
                d = d.min(dist[i - 1] + 1.0);
            }
            if y > 0 {
                d = d.min(dist[i - w] + 1.0);
                if x > 0 {
                    d = d.min(dist[i - w - 1] + 1.414_213_5);
                }
                if x + 1 < w {
                    d = d.min(dist[i - w + 1] + 1.414_213_5);
                }
            }
            dist[i] = d;
        }
    }

    // Backward pass
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut d = dist[i];
            if d == 0.0 {
                continue;
            }
            if x + 1 < w {
                d = d.min(dist[i + 1] + 1.0);
            }
            if y + 1 < h {
                d = d.min(dist[i + w] + 1.0);
                if x > 0 {
                    d = d.min(dist[i + w - 1] + 1.414_213_5);
                }
                if x + 1 < w {
                    d = d.min(dist[i + w + 1] + 1.414_213_5);
                }
            }
            dist[i] = d;
        }
    }

    dist
}

/// Zhang-Suen morphological thinning yielding a 1-pixel-wide skeleton.
pub fn zhang_suen_thin(img: &BinaryImage) -> BinaryImage {
    let w = img.width;
    let h = img.height;
    let mut cur = img.fg.clone();
    if w < 3 || h < 3 {
        return BinaryImage { width: w, height: h, fg: cur };
    }
    let mut to_remove = Vec::new();
    const MAX_ITERS: usize = 256;

    for _ in 0..MAX_ITERS {
        let mut changed = false;
        for step in 0..2 {
            to_remove.clear();
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let idx = y * w + x;
                    if !cur[idx] {
                        continue;
                    }
                    let p2 = cur[(y - 1) * w + x] as u8;
                    let p3 = cur[(y - 1) * w + x + 1] as u8;
                    let p4 = cur[y * w + x + 1] as u8;
                    let p5 = cur[(y + 1) * w + x + 1] as u8;
                    let p6 = cur[(y + 1) * w + x] as u8;
                    let p7 = cur[(y + 1) * w + x - 1] as u8;
                    let p8 = cur[y * w + x - 1] as u8;
                    let p9 = cur[(y - 1) * w + x - 1] as u8;

                    let b = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&b) {
                        continue;
                    }
                    let a = (p2 == 0 && p3 == 1) as u8
                        + (p3 == 0 && p4 == 1) as u8
                        + (p4 == 0 && p5 == 1) as u8
                        + (p5 == 0 && p6 == 1) as u8
                        + (p6 == 0 && p7 == 1) as u8
                        + (p7 == 0 && p8 == 1) as u8
                        + (p8 == 0 && p9 == 1) as u8
                        + (p9 == 0 && p2 == 1) as u8;
                    if a != 1 {
                        continue;
                    }
                    let ok = if step == 0 {
                        (p2 * p4 * p6 == 0) && (p4 * p6 * p8 == 0)
                    } else {
                        (p2 * p4 * p8 == 0) && (p2 * p6 * p8 == 0)
                    };
                    if ok {
                        to_remove.push(idx);
                    }
                }
            }
            if !to_remove.is_empty() {
                changed = true;
                for &idx in &to_remove {
                    cur[idx] = false;
                }
            }
        }
        if !changed {
            break;
        }
    }

    BinaryImage { width: w, height: h, fg: cur }
}

pub(crate) const NEIGHBORS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
];

fn neighbors_of(skel: &BinaryImage, x: usize, y: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::with_capacity(8);
    let w = skel.width as isize;
    let h = skel.height as isize;
    for &(dx, dy) in &NEIGHBORS {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        if nx >= 0 && ny >= 0 && nx < w && ny < h {
            let (ux, uy) = (nx as usize, ny as usize);
            if skel.fg[uy * skel.width + ux] {
                out.push((ux, uy));
            }
        }
    }
    out
}

/// Remove redundant diagonal staircase pixels at L-junctions so orthogonal
/// corners produce degree-2 paths instead of tiny 3-way clusters.
fn prune_staircase_pixels(skel: &mut BinaryImage) {
    let w = skel.width;
    let h = skel.height;
    if w < 3 || h < 3 {
        return;
    }
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            if !skel.fg[i] {
                continue;
            }
            let n = skel.fg[(y - 1) * w + x];
            let s = skel.fg[(y + 1) * w + x];
            let e = skel.fg[y * w + x + 1];
            let west = skel.fg[y * w + x - 1];
            let ne = skel.fg[(y - 1) * w + x + 1];
            let nw = skel.fg[(y - 1) * w + x - 1];
            let se = skel.fg[(y + 1) * w + x + 1];
            let sw = skel.fg[(y + 1) * w + x - 1];
            // A pixel sitting strictly between two orthogonal arms with an empty
            // opposite corner can be removed without breaking 8-connectivity.
            if (n && e && !s && !west && !sw)
                || (n && west && !s && !e && !se)
                || (s && e && !n && !west && !nw)
                || (s && west && !n && !e && !ne)
            {
                skel.fg[i] = false;
            }
        }
    }
}

/// Trace a 1-pixel skeleton into open polylines (between endpoints/junctions)
/// and closed loops (such as circles and isolated rectangles).
pub fn trace_skeleton(skel_in: &BinaryImage, dist: &[f32]) -> Vec<RawChain> {
    let mut skel = skel_in.clone();
    prune_staircase_pixels(&mut skel);
    let w = skel.width;
    let h = skel.height;

    let mut degree = vec![0_u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if skel.fg[i] {
                degree[i] = neighbors_of(&skel, x, y).len() as u8;
            }
        }
    }

    let edge_key = |a: (usize, usize), b: (usize, usize)| -> (usize, usize) {
        let ia = a.1 * w + a.0;
        let ib = b.1 * w + b.0;
        if ia <= ib { (ia, ib) } else { (ib, ia) }
    };
    let mut visited_edges = std::collections::HashSet::new();
    let mut chains = Vec::new();

    let width_of = |pixels: &[(usize, usize)]| -> f64 {
        if pixels.is_empty() {
            return 1.0;
        }
        let mut widths: Vec<f32> = pixels
            .iter()
            .map(|&(x, y)| (dist[y * w + x] * 2.0 - 1.0).max(1.0))
            .collect();
        widths.sort_by(|a, b| a.total_cmp(b));
        widths[widths.len() / 2] as f64
    };

    let follow_edge = |start: (usize, usize),
                       first: (usize, usize),
                       visited_edges: &mut std::collections::HashSet<(usize, usize)>|
     -> RawChain {
        let mut pixels = vec![start, first];
        visited_edges.insert(edge_key(start, first));
        let mut prev = start;
        let mut cur = first;
        loop {
            let deg = degree[cur.1 * w + cur.0];
            if deg != 2 {
                break;
            }
            let nbrs = neighbors_of(&skel, cur.0, cur.1);
            let next = nbrs
                .into_iter()
                .find(|&n| n != prev && !visited_edges.contains(&edge_key(cur, n)));
            let Some(next) = next else {
                break;
            };
            visited_edges.insert(edge_key(cur, next));
            prev = cur;
            cur = next;
            pixels.push(cur);
            if cur == start {
                break;
            }
        }
        let closed = pixels.len() >= 4 && pixels.first() == pixels.last();
        let width_px = width_of(&pixels);
        let points = pixels
            .into_iter()
            .map(|(x, y)| [x as f64 + 0.5, y as f64 + 0.5])
            .collect();
        RawChain {
            points,
            closed,
            width_px,
            meets: [None; 2],
        }
    };

    // Pass 1: start from endpoints (deg == 1) and junctions (deg >= 3).
    for y in 0..h {
        for x in 0..w {
            let deg = degree[y * w + x];
            if deg == 0 || deg == 2 {
                continue;
            }
            let start = (x, y);
            for nbr in neighbors_of(&skel, x, y) {
                if !visited_edges.contains(&edge_key(start, nbr)) {
                    let chain = follow_edge(start, nbr, &mut visited_edges);
                    // Drop tiny 1-2px spurs hanging off a junction.
                    let is_spur = deg >= 3
                        && chain.points.len() <= 3
                        && chain.points.last().is_some_and(|p| {
                            let ex = (p[0] - 0.5) as usize;
                            let ey = (p[1] - 0.5) as usize;
                            degree[ey * w + ex] == 1
                        });
                    if !is_spur {
                        chains.push(chain);
                    }
                }
            }
        }
    }

    // Pass 2: remaining unvisited edges belong to closed degree-2 loops
    // (circles, isolated rectangles, ovals).
    for y in 0..h {
        for x in 0..w {
            if degree[y * w + x] != 2 {
                continue;
            }
            let start = (x, y);
            for nbr in neighbors_of(&skel, x, y) {
                if !visited_edges.contains(&edge_key(start, nbr)) {
                    chains.push(follow_edge(start, nbr, &mut visited_edges));
                }
            }
        }
    }

    chains
}
