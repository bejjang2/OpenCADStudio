//! Outline extraction via Marching Squares for logos and filled shapes.

use std::collections::BTreeMap;

use crate::preprocess::BinaryImage;
use crate::skeleton::RawChain;

/// Quantized edge-midpoint key (half-pixel coordinates doubled to integers).
type Key = (i32, i32);

/// Extract closed outline contours from a binary image using Marching Squares.
pub fn extract_outlines(img: &BinaryImage) -> Vec<RawChain> {
    let w = img.width;
    let h = img.height;
    let mut adj: BTreeMap<Key, Vec<Key>> = BTreeMap::new();

    let add_seg = |adj: &mut BTreeMap<Key, Vec<Key>>, a: Key, b: Key| {
        if a == b {
            return;
        }
        adj.entry(a).or_default().push(b);
    };

    // Sample on a (w+1) x (h+1) padded grid so strokes touching the image border
    // still produce closed loops.
    for y in -1..(h as isize) {
        for x in -1..(w as isize) {
            let tl = img.get(x, y) as u8;
            let tr = img.get(x + 1, y) as u8;
            let br = img.get(x + 1, y + 1) as u8;
            let bl = img.get(x, y + 1) as u8;
            let case = (tl << 3) | (tr << 2) | (br << 1) | bl;
            if case == 0 || case == 15 {
                continue;
            }
            // Cell corners in doubled pixel coordinates (pixel center at 2x+1, 2y+1).
            let cx = (x as i32) * 2 + 1;
            let cy = (y as i32) * 2 + 1;
            let top = (cx + 1, cy);
            let right = (cx + 2, cy + 1);
            let bottom = (cx + 1, cy + 2);
            let left = (cx, cy + 1);

            // Consistent CW winding around foreground regions.
            match case {
                1 => add_seg(&mut adj, left, bottom),
                2 => add_seg(&mut adj, bottom, right),
                3 => add_seg(&mut adj, left, right),
                4 => add_seg(&mut adj, right, top),
                5 => {
                    add_seg(&mut adj, left, top);
                    add_seg(&mut adj, right, bottom);
                }
                6 => add_seg(&mut adj, bottom, top),
                7 => add_seg(&mut adj, left, top),
                8 => add_seg(&mut adj, top, left),
                9 => add_seg(&mut adj, top, bottom),
                10 => {
                    add_seg(&mut adj, top, right);
                    add_seg(&mut adj, bottom, left);
                }
                11 => add_seg(&mut adj, top, right),
                12 => add_seg(&mut adj, right, left),
                13 => add_seg(&mut adj, right, bottom),
                14 => add_seg(&mut adj, bottom, left),
                _ => {}
            }
        }
    }

    let mut out = Vec::new();
    let keys: Vec<Key> = adj.keys().copied().collect();
    for start in keys {
        loop {
            let next = adj.get_mut(&start).and_then(Vec::pop);
            let Some(mut cur) = next else {
                break;
            };
            let mut loop_keys = vec![start];
            let mut guard = 0usize;
            while cur != start && guard < 1_000_000 {
                guard += 1;
                loop_keys.push(cur);
                let Some(nxt) = adj.get_mut(&cur).and_then(Vec::pop) else {
                    break;
                };
                cur = nxt;
            }
            if loop_keys.len() >= 3 {
                let closed = cur == start;
                let mut points: Vec<[f64; 2]> = loop_keys
                    .into_iter()
                    .map(|(kx, ky)| [kx as f64 / 2.0, ky as f64 / 2.0])
                    .collect();
                if closed {
                    points.push(points[0]);
                }
                out.push(RawChain {
                    points,
                    closed,
                    width_px: 1.0,
                    meets: [None; 2],
                });
            }
        }
    }
    out
}
