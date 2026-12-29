//! The pixels of the images on a PDF page: an image and its mask brought to
//! one size, and the pieces of a scanned page put together.
//!
//! Office scanners write a page as a coarse photo of the paper with the
//! lettering and lines over it in one-bit pieces, each in a colour of its own;
//! as coarse colours behind a fine one-bit mask; or as one-bit strips with no
//! photo at all. A line must not end where two pieces meet, so a piece goes
//! onto the image under it, and pieces with none under them onto one image of
//! their own.

use std::borrow::Cow;
use std::ops::Range;

use kurbo::Affine;

use super::pdf_vector::{PdfImage, MAX_PDF_IMAGE_PIXELS};

/// An image that is put together has at most this many times the pixels of its
/// parts, for each part that lies loose: neither a few icons nor a small fine
/// logo make it as large as a page.
const MOST_SPREAD: u64 = 8;

/// The most samples along the side of a pixel that a finer piece is painted on.
const MOST_SAMPLES: f64 = 64.0;

/// The size at which an image and its mask are read: that of the finer one, or
/// a whole fraction of it.
#[derive(Clone, Copy)]
pub(super) struct Grid {
    full: (u32, u32),
    step: u32,
}

impl Grid {
    /// The finest grid with at most `most` pixels.
    pub(super) fn of(image: (u32, u32), mask: (u32, u32), most: usize) -> Self {
        let full = (image.0.max(mask.0), image.1.max(mask.1));
        let mut grid = Grid { full, step: 1 };
        while pixels(grid.size()) > most as u64 {
            grid.step += 1;
        }
        grid
    }

    pub(super) fn size(self) -> (u32, u32) {
        (
            self.full.0.div_ceil(self.step),
            self.full.1.div_ceil(self.step),
        )
    }

    /// How many pixels of an image of `from` pixels, across and down, make one
    /// of the grid.
    fn scale(self, from: (u32, u32)) -> (f64, f64) {
        let scale = |from: u32, full: u32| f64::from(self.step) * f64::from(from) / f64::from(full);
        (scale(from.0, self.full.0), scale(from.1, self.full.1))
    }

    /// What takes the grid onto the page, where `transform` takes an image of
    /// `from` pixels there.
    pub(super) fn on_page(self, from: (u32, u32), transform: Affine) -> Affine {
        let (x, y) = self.scale(from);
        transform * Affine::scale_non_uniform(x, y)
    }

    /// The bytes of an image of `from` pixels on the grid: each pixel the mean
    /// of those it covers. `None` when there are too few bytes.
    pub(super) fn read<'a>(
        self,
        data: &'a [u8],
        channels: usize,
        from: (u32, u32),
    ) -> Option<Cow<'a, [u8]>> {
        let (w, h) = (from.0 as usize, from.1 as usize);
        if w == 0 || h == 0 || data.len() < w.checked_mul(h)?.checked_mul(channels)? {
            return None;
        }
        let size = self.size();
        if size == from {
            return Some(Cow::Borrowed(data));
        }
        let scale = self.scale(from);
        let covered = |n: u32, scale: f64, end: usize| -> Range<usize> {
            let first = ((f64::from(n) * scale + 1e-6) as usize).min(end - 1);
            let last = (f64::from(n + 1) * scale - 1e-6).ceil() as usize;
            first..last.clamp(first + 1, end)
        };
        let columns: Vec<Range<usize>> = (0..size.0).map(|x| covered(x, scale.0, w)).collect();
        let mut out = Vec::with_capacity(pixels(size) as usize * channels);
        for y in 0..size.1 {
            let lines = covered(y, scale.1, h);
            for column in &columns {
                let count = (lines.len() * column.len()) as u32;
                for channel in 0..channels {
                    let line_sum = |line: usize| -> u32 {
                        column
                            .clone()
                            .map(|x| u32::from(data[(line * w + x) * channels + channel]))
                            .sum()
                    };
                    out.push((lines.clone().map(line_sum).sum::<u32>() / count) as u8);
                }
            }
        }
        Some(Cow::Owned(out))
    }
}

pub(super) fn pixels((w, h): (u32, u32)) -> u64 {
    u64::from(w) * u64::from(h)
}

/// A one-bit image (or what is left of it after it was reduced) as RGBA in the
/// colour it is painted with.
pub(super) fn painted(mask: &[u8], [r, g, b]: [u8; 3]) -> Vec<u8> {
    mask.iter().flat_map(|&alpha| [r, g, b, alpha]).collect()
}

/// The images of a page with its `pieces` put together, and where each image
/// went: `None` for a piece that is on another image now. Only images of one
/// optional-content section are put together.
pub(super) fn join(
    mut images: Vec<PdfImage>,
    pieces: &[bool],
    sections: &[usize],
) -> (Vec<PdfImage>, Vec<Option<usize>>) {
    let bounds: Vec<Option<[(f64, f64); 2]>> = images.iter().map(bounds).collect();
    let mut onto: Vec<Option<usize>> = vec![None; images.len()];
    for n in (0..images.len()).filter(|&n| pieces[n]) {
        onto[n] = base_of(n, &images, &bounds, &onto, sections);
    }
    for base in 0..images.len() {
        let own: Vec<&PdfImage> = (0..images.len())
            .filter(|&n| onto[n] == Some(base))
            .map(|n| &images[n])
            .collect();
        if !own.is_empty() {
            images[base] = enlarged(&images[base], &own);
        }
    }
    let mut gone = vec![false; images.len()];
    for n in 0..images.len() {
        if let Some(base) = onto[n] {
            let piece = std::mem::take(&mut images[n]);
            paint(&mut images[base], &piece);
            gone[n] = true;
        }
    }

    let mut loose: Vec<usize> = (0..images.len())
        .filter(|&n| pieces[n] && !gone[n] && bounds[n].is_some())
        .collect();
    while let Some(&first) = loose.first() {
        let (own, rest): (Vec<usize>, Vec<usize>) =
            loose.iter().partition(|&&n| sections[n] == sections[first]);
        loose = rest;
        let parts: Vec<&PdfImage> = own.iter().map(|&n| &images[n]).collect();
        let Some(mut sheet) = sheet_for(&parts).filter(|_| own.len() > 1) else {
            continue;
        };
        for part in parts {
            paint(&mut sheet, part);
        }
        for &n in &own {
            images[n] = PdfImage::default();
            gone[n] = true;
        }
        // Over any picture that was drawn between the pieces.
        let last = own[own.len() - 1];
        images[last] = sheet;
        gone[last] = false;
    }

    let mut kept = Vec::new();
    let mut places = Vec::with_capacity(images.len());
    for (image, gone) in images.into_iter().zip(gone) {
        places.push((!gone).then_some(kept.len()));
        if !gone {
            kept.push(image);
        }
    }
    (kept, places)
}

/// The image piece `n` goes onto: the topmost one under it, or the one that is
/// on already, if it holds the whole piece.
fn base_of(
    n: usize,
    images: &[PdfImage],
    bounds: &[Option<[(f64, f64); 2]>],
    onto: &[Option<usize>],
    sections: &[usize],
) -> Option<usize> {
    let piece = bounds[n]?;
    let under = (0..n).rev().find(|&m| {
        bounds[m].is_some_and(|image| {
            (0..2).all(|k| piece[k].1.min(image[k].1) - piece[k].0.max(image[k].0) > 1e-6)
        })
    })?;
    let base = onto[under].unwrap_or(under);
    let ends = [images[base].width, images[base].height].map(f64::from);
    // Scanners round the place of a piece at the edge of the paper.
    let holds = corners(&images[n])
        .iter()
        .map(|&p| pixel_at(&images[base], p))
        .all(|p| (0..2).all(|k| p[k] >= -1.5 && p[k] <= ends[k] + 1.5));
    (holds && sections[base] == sections[n]).then_some(base)
}

/// Where an image lies on the page, across and up; one that is drawn flat lies
/// nowhere.
fn bounds(image: &PdfImage) -> Option<[(f64, f64); 2]> {
    let corners = corners(image);
    (pixel(image) > 0.0).then(|| [0, 1].map(|k| span(corners.map(|p| p[k]))))
}

fn all_pixels<'a>(parts: impl IntoIterator<Item = &'a PdfImage>) -> f64 {
    parts
        .into_iter()
        .map(|part| pixels((part.width, part.height)) as f64)
        .sum()
}

/// `base` with each pixel made into several, as fine as the finest of `pieces`
/// if that does not make it too large.
fn enlarged(base: &PdfImage, pieces: &[&PdfImage]) -> PdfImage {
    let parts = all_pixels(pieces.iter().copied().chain([base]));
    let most = (MOST_SPREAD as f64 * parts).min(MAX_PDF_IMAGE_PIXELS as f64);
    let finest = pieces
        .iter()
        .map(|piece| pixel(piece))
        .fold(f64::INFINITY, f64::min);
    let wanted = (pixel(base) / finest - 0.05).ceil();
    let factor = wanted
        .min((most / all_pixels([base])).sqrt().floor())
        .max(1.0) as u32;
    let mut rgba = Vec::with_capacity(base.rgba.len() * (factor as usize).pow(2));
    for row in base.rgba.chunks_exact(base.width as usize * 4) {
        let row: Vec<u8> = row
            .chunks_exact(4)
            .flat_map(|p| p.repeat(factor as usize))
            .collect();
        for _ in 0..factor {
            rgba.extend_from_slice(&row);
        }
    }
    let part = |d: [f64; 2]| d.map(|d| d / f64::from(factor));
    PdfImage {
        rgba,
        width: base.width * factor,
        height: base.height * factor,
        origin: base.origin,
        u: part(base.u),
        v: part(base.v),
    }
}

/// A clear image that holds all `pieces`, as fine as the finest of them if that
/// does not make it too large. `None` for pieces that lie too far apart.
fn sheet_for(pieces: &[&PdfImage]) -> Option<PdfImage> {
    let finest = pieces.iter().min_by(|a, b| pixel(a).total_cmp(&pixel(b)))?;
    let corners: Vec<[f64; 2]> = pieces
        .iter()
        .flat_map(|piece| corners(piece))
        .map(|p| pixel_at(finest, p))
        .collect();
    let [x, y] = [0, 1].map(|k| span(corners.iter().map(|p| p[k])));
    let (left, low) = ((x.0 + 0.01).floor(), (y.0 + 0.01).floor());
    let (width, height) = ((x.1 - 0.01).ceil() - left, (y.1 - 0.01).ceil() - low);
    let most = (MOST_SPREAD * pieces.len() as u64) as f64 * all_pixels(pieces.iter().copied());
    if width * height > most {
        return None;
    }
    let step = (width * height / MAX_PDF_IMAGE_PIXELS as f64)
        .sqrt()
        .ceil()
        .max(1.0);
    let (width, height) = ((width / step).ceil(), (height / step).ceil());
    Some(PdfImage {
        rgba: [255, 255, 255, 0].repeat((width * height) as usize),
        width: width as u32,
        height: height as u32,
        origin: at(finest, [left, low]),
        u: finest.u.map(|d| d * step),
        v: finest.v.map(|d| d * step),
    })
}

/// Paint `piece` over `image` where it lies.
fn paint(image: &mut PdfImage, piece: &PdfImage) {
    let reached = corners(piece).map(|p| pixel_at(image, p));
    let reach = |k: usize, end: u32| {
        let (low, high) = span(reached.map(|p| p[k]));
        (low + 0.01).floor().max(0.0) as u32..(high - 0.01).ceil().clamp(0.0, f64::from(end)) as u32
    };
    let (columns, lines) = (reach(0, image.width), reach(1, image.height));
    // Where the pixels of the image lie in the piece.
    let first = pixel_at(piece, image.origin);
    let next = |d: [f64; 2]| {
        let p = pixel_at(piece, [image.origin[0] + d[0], image.origin[1] + d[1]]);
        [p[0] - first[0], p[1] - first[1]]
    };
    let (along, up) = (next(image.u), next(image.v));
    // Pixels of the piece that share one of the image are averaged.
    let samples = (pixel(image) / pixel(piece) - 0.05)
        .ceil()
        .clamp(1.0, MOST_SAMPLES) as u32;
    let shares: Vec<f64> = (0..samples)
        .map(|n| (f64::from(n) + 0.5) / f64::from(samples))
        .collect();
    for y in lines {
        for x in columns.clone() {
            // The colour of the piece here times its cover, and its cover.
            let (mut ink, mut cover) = ([0.0; 3], 0.0);
            for (sx, sy) in shares
                .iter()
                .flat_map(|sy| shares.iter().map(move |sx| (sx, sy)))
            {
                let (x, y) = (f64::from(x) + sx, f64::from(y) + sy);
                let p = [0, 1].map(|k| (first[k] + along[k] * x + up[k] * y).floor());
                let ends = [piece.width, piece.height].map(f64::from);
                if (0..2).any(|k| p[k] < 0.0 || p[k] >= ends[k]) {
                    continue;
                }
                let line = piece.height as usize - 1 - p[1] as usize;
                let pixel = &piece.rgba[(line * piece.width as usize + p[0] as usize) * 4..][..4];
                let alpha = f64::from(pixel[3]) / 255.0;
                for k in 0..3 {
                    ink[k] += alpha * f64::from(pixel[k]);
                }
                cover += alpha;
            }
            if cover == 0.0 {
                continue;
            }
            let line = (image.height - 1 - y) as usize;
            let under = &mut image.rgba[(line * image.width as usize + x as usize) * 4..][..4];
            let all = f64::from(samples * samples);
            let below = f64::from(under[3]) / 255.0 * (1.0 - cover / all);
            let alpha = cover / all + below;
            for k in 0..3 {
                under[k] = ((ink[k] / all + f64::from(under[k]) * below) / alpha).round() as u8;
            }
            under[3] = (alpha * 255.0).round() as u8;
        }
    }
}

/// The side of a pixel, inches.
fn pixel(image: &PdfImage) -> f64 {
    (image.u[0] * image.v[1] - image.u[1] * image.v[0])
        .abs()
        .sqrt()
}

/// The place of a point in pixels, along and up from the lower left corner.
fn at(image: &PdfImage, [x, y]: [f64; 2]) -> [f64; 2] {
    [0, 1].map(|k| image.origin[k] + image.u[k] * x + image.v[k] * y)
}

/// The inverse of [`at`].
fn pixel_at(image: &PdfImage, p: [f64; 2]) -> [f64; 2] {
    let (u, v) = (image.u, image.v);
    let d = [p[0] - image.origin[0], p[1] - image.origin[1]];
    let det = u[0] * v[1] - u[1] * v[0];
    [
        (d[0] * v[1] - d[1] * v[0]) / det,
        (u[0] * d[1] - u[1] * d[0]) / det,
    ]
}

fn corners(image: &PdfImage) -> [[f64; 2]; 4] {
    let (w, h) = (f64::from(image.width), f64::from(image.height));
    [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]].map(|p| at(image, p))
}

fn span(values: impl IntoIterator<Item = f64>) -> (f64, f64) {
    values
        .into_iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
            (low.min(v), high.max(v))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_too_large_to_keep_is_read_at_a_fraction_of_its_size() {
        // 5 × 3 pixels where 6 may be kept: 2 × 2 to one, and what is left over.
        let grid = Grid::of((5, 3), (5, 3), 6);
        assert_eq!(grid.size(), (3, 2));
        assert_eq!(grid.scale((5, 3)), (2.0, 2.0));
        let data = [0, 4, 8, 8, 10, 4, 8, 8, 8, 20, 9, 11, 1, 3, 30];
        assert_eq!(
            grid.read(&data, 1, (5, 3)).unwrap()[..],
            [4, 8, 15, 10, 2, 30]
        );
        assert!(grid.read(&data[1..], 1, (5, 3)).is_none(), "too few bytes");
    }

    /// An image in one colour with its lower left corner at the origin.
    fn plain(side: u32, pixel: f64, color: [u8; 4]) -> PdfImage {
        PdfImage {
            rgba: color.repeat((side * side) as usize),
            width: side,
            height: side,
            origin: [0.0, 0.0],
            u: [pixel, 0.0],
            v: [0.0, pixel],
        }
    }

    #[test]
    fn a_small_fine_piece_does_not_make_the_page_large() {
        // A hundred times finer than the page, and a tenth of its pixel wide.
        let images = vec![plain(10, 1.0, [255; 4]), plain(10, 0.01, [0, 0, 0, 255])];
        let (images, places) = join(images, &[false, true], &[0, 0]);
        assert_eq!(places, [Some(0), None]);
        let page = &images[0];
        assert_eq!((page.width, page.height, page.u), (40, 40, [0.25, 0.0]));
        // It covers 4/25 of the lowest pixel on the left.
        let lowest = &page.rgba[39 * 40 * 4..][..8];
        assert!((213..=215).contains(&lowest[0]), "{lowest:?}");
        assert_eq!(lowest[3..], [255; 5]);
    }

    #[test]
    fn loose_pieces_become_one_image_unless_they_lie_far_apart() {
        // One pixel each, `gap` pixels from the next.
        let row = |gap: f64| -> Vec<PdfImage> {
            let piece = plain(1, 1.0, [0, 0, 0, 255]);
            (0..17)
                .map(|n| PdfImage {
                    origin: [gap * f64::from(n), 5.0],
                    ..piece.clone()
                })
                .collect()
        };
        let (images, places) = join(row(20.0), &[true; 17], &[0; 17]);
        assert_eq!(
            (images.len(), images[0].width, images[0].height),
            (1, 321, 1)
        );
        assert_eq!(images[0].origin, [0.0, 5.0]);
        let inked = images[0]
            .rgba
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, p)| p[3] == 255);
        assert_eq!(
            inked.map(|(x, _)| x).collect::<Vec<_>>(),
            (0..17).map(|n| 20 * n).collect::<Vec<_>>()
        );
        assert_eq!(places.iter().flatten().count(), 1);

        let (images, places) = join(row(2000.0), &[true; 17], &[0; 17]);
        assert_eq!(images, row(2000.0));
        assert_eq!(places, (0..17).map(Some).collect::<Vec<_>>());
    }

    #[test]
    fn a_piece_of_no_size_does_no_harm() {
        // Drawn flat on a slant, and shrunk to next to nothing.
        let flat = PdfImage {
            u: [1.0, 1.0],
            v: [1.0, 1.0],
            ..plain(2, 1.0, [0, 0, 0, 255])
        };
        let speck = plain(2, 1e-5, [0, 0, 0, 255]);
        let images = vec![plain(10, 1.0, [255; 4]), flat.clone(), speck];
        let (images, places) = join(images, &[false, true, true], &[0; 3]);
        assert_eq!(places, [Some(0), Some(1), None]);
        assert!(images[0].width <= 40, "{}", images[0].width);
        assert_eq!(images[1], flat);
    }

    #[test]
    fn an_image_that_may_be_kept_is_read_as_it_is() {
        let grid = Grid::of((2, 1), (2, 1), 2);
        let read = grid.read(&[1, 2, 3, 4, 5, 6], 3, (2, 1)).unwrap();
        assert!(matches!(read, Cow::Borrowed([1, 2, 3, 4, 5, 6])));
    }
}
