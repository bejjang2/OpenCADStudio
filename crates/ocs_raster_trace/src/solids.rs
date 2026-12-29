//! Filled marks (dots, arrowheads) of a centerline trace.
//!
//! Thinning shrinks a filled mark to a point or a stub, and a dot in a drawing
//! means something: a joined wire, a button, a relay position. The marks are
//! taken out of the image before it is thinned and kept as filled outlines.

use std::collections::BTreeMap;

use crate::outline;
use crate::preprocess::{self, BinaryImage};
use crate::skeleton::{RawChain, NEIGHBORS};

/// Half the thickness of the smallest mark, in pixels.
const LEAST_HALF: f32 = 3.5;
/// What is this many times thinner than a mark is a line that meets it. Two lines
/// are never more than twice as thick where they cross.
const THINNER: f32 = 2.0;
/// Area over the square of half the thickness: 3 for a disc, 6 for a triangle,
/// 10 for a long arrowhead, 20 and more for a piece of a line.
const MOST_SPREAD: f32 = 14.0;
/// The same for a mark that no line meets: one that is longer is a dash.
const MOST_SPREAD_ALONE: f32 = 8.0;
/// Lines that take up more than this times half the thickness (nearly 3/4 of the
/// way around it) cross there without a mark: 5 at the middle of a lamp.
const MOST_CONTACT: f32 = 4.5;
/// A tip adds less than this to the area of its arrowhead, a line adds more.
const MOST_TIP: f32 = 0.3;
/// A hole with a longer outline (3 pixels across) is no speck of paper.
const LONGEST_SPECK: usize = 13;

pub struct Mark {
    pub outline: RawChain,
    middle: [f64; 2],
    /// The pixels where the lines that meet the mark begin.
    contacts: Vec<usize>,
}

/// A set of pixels that is emptied at no cost.
struct Pixels {
    added_in: Vec<u32>,
    now: u32,
}

impl Pixels {
    fn emptied(&mut self) -> &mut Self {
        self.now += 1;
        self
    }

    fn insert(&mut self, i: usize) -> bool {
        std::mem::replace(&mut self.added_in[i], self.now) != self.now
    }
}

/// Remove the filled marks from `img`. `dist` is its distance transform.
pub fn take_solids(img: &mut BinaryImage, dist: &[f32], min_speck_pixels: usize) -> Vec<Mark> {
    let mut thickest_first: Vec<usize> =
        (0..dist.len()).filter(|&i| dist[i] >= LEAST_HALF).collect();
    thickest_first.sort_unstable_by(|&a, &b| dist[b].total_cmp(&dist[a]).then_with(|| a.cmp(&b)));
    let mut seen = vec![false; dist.len()];
    let mut found = Pixels {
        added_in: vec![0; dist.len()],
        now: 0,
    };
    let mut marks = Vec::new();
    for start in thickest_first {
        if seen[start] || !img.fg[start] {
            continue;
        }
        let half = dist[start];
        let widest = half / THINNER;
        let most = (MOST_SPREAD * half * half) as usize;
        let core = joined(start, widest, most, img, dist, found.emptied());
        for &i in &core {
            seen[i] = true;
        }
        let Some(rough) = grown(core, widest, most, img, found.emptied()) else {
            continue;
        };
        let dash = rough.1.is_empty() && rough.0.len() as f32 > MOST_SPREAD_ALONE * half * half;
        if dash || rough.1.len() as f32 > MOST_CONTACT * half {
            continue;
        }
        // The thinnest cut that still cuts the lines off keeps the most of a tip.
        let most = rough.0.len() + (rough.0.len() as f32 * MOST_TIP) as usize;
        let (pixels, contacts) =
            std::iter::successors(Some(1.2_f32), |cut| Some((cut + 1.0).max(cut * 1.3)))
                .take_while(|&cut| cut < widest)
                .find_map(|cut| {
                    let core = joined(start, cut, most, img, dist, found.emptied());
                    grown(core, cut, most, img, found.emptied())
                })
                .unwrap_or(rough);
        let Some(outline) = outline_of(&pixels, img.width) else {
            continue;
        };
        for &i in &pixels {
            img.fg[i] = false;
        }
        marks.push(Mark {
            outline,
            middle: middle_of(&pixels, img.width),
            contacts,
        });
    }
    if !marks.is_empty() {
        // What is left of the rough edge of a mark is no line.
        preprocess::remove_specks(img, min_speck_pixels);
    }
    marks
}

/// Tell the chains that end at a mark where its middle is.
pub fn meet(chains: &mut [RawChain], marks: &[Mark], width: usize) {
    let met: BTreeMap<usize, [f64; 2]> = marks
        .iter()
        .flat_map(|mark| mark.contacts.iter().map(|&i| (i, mark.middle)))
        .collect();
    if met.is_empty() {
        return;
    }
    for chain in chains.iter_mut().filter(|chain| !chain.closed) {
        // Thinning takes about half its thickness from the end of a line.
        let reach = (chain.width_px / 2.0).ceil() as isize + 2;
        let ends = [chain.points.first(), chain.points.last()];
        chain.meets = ends.map(|end| {
            let end = end?;
            let (x, y) = (end[0] as isize, end[1] as isize);
            (y - reach..=y + reach)
                .flat_map(|y| (x - reach..=x + reach).map(move |x| (x, y)))
                .filter(|&(x, y)| x >= 0 && y >= 0 && x < width as isize)
                .find_map(|(x, y)| met.get(&(y as usize * width + x as usize)).copied())
        });
    }
}

/// The pixels joined to `start` that are at least `cut` from the background, and
/// no more than one step after there are more than `most`.
fn joined(
    start: usize,
    cut: f32,
    most: usize,
    img: &BinaryImage,
    dist: &[f32],
    found: &mut Pixels,
) -> Vec<usize> {
    found.insert(start);
    let mut core = vec![start];
    let mut at = 0;
    while at < core.len() && core.len() <= most {
        core.extend(around(core[at], img).filter(|&i| dist[i] >= cut && found.insert(i)));
        at += 1;
    }
    core
}

/// `core` with the `cut` pixels around it that were cut off, and the pixels where
/// more follows. `None` where that is more than `most`.
fn grown(
    core: Vec<usize>,
    cut: f32,
    most: usize,
    img: &BinaryImage,
    found: &mut Pixels,
) -> Option<(Vec<usize>, Vec<usize>)> {
    if core.len() > most {
        return None;
    }
    for &i in &core {
        found.insert(i);
    }
    let mut pixels = core;
    let mut from = 0;
    for _ in 0..=cut.ceil() as usize {
        let to = pixels.len();
        for at in from..to {
            pixels.extend(around(pixels[at], img).filter(|&i| found.insert(i)));
        }
        from = to;
    }
    let contacts = pixels.split_off(from);
    (pixels.len() <= most).then_some((pixels, contacts))
}

/// The foreground pixels next to pixel `i`.
fn around(i: usize, img: &BinaryImage) -> impl Iterator<Item = usize> + '_ {
    let (x, y) = ((i % img.width) as isize, (i / img.width) as isize);
    NEIGHBORS
        .iter()
        .filter(move |(dx, dy)| img.get(x + dx, y + dy))
        .map(move |(dx, dy)| (y + dy) as usize * img.width + (x + dx) as usize)
}

/// The outline of the pixels, or `None` where they surround a hole.
fn outline_of(pixels: &[usize], width: usize) -> Option<RawChain> {
    let xs = || pixels.iter().map(|i| i % width);
    let ys = || pixels.iter().map(|i| i / width);
    let (left, top) = (xs().min()?, ys().min()?);
    let (w, h) = (xs().max()? - left + 1, ys().max()? - top + 1);
    let mut own = BinaryImage {
        width: w,
        height: h,
        fg: vec![false; w * h],
    };
    for (x, y) in xs().zip(ys()) {
        own.set(x - left, y - top, true);
    }
    let mut outlines = outline::extract_outlines(&own);
    outlines.sort_by_key(|outline| outline.points.len());
    let mut outline = outlines.pop()?;
    if outlines
        .last()
        .is_some_and(|hole| hole.points.len() > LONGEST_SPECK)
    {
        return None;
    }
    for p in &mut outline.points {
        *p = [p[0] + left as f64, p[1] + top as f64];
    }
    Some(outline)
}

fn middle_of(pixels: &[usize], width: usize) -> [f64; 2] {
    let mean = |of: fn(usize, usize) -> usize| {
        pixels.iter().map(|&i| of(i, width)).sum::<usize>() as f64 / pixels.len() as f64 + 0.5
    };
    [mean(|i, width| i % width), mean(|i, width| i / width)]
}
