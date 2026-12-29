//! Optional out-of-process Korean/English OCR bridge for raster PDF & image
//! vectorization.
//!
//! Recognized text regions are:
//! 1. Normalized to Unicode NFC Hangul (`compose_hangul_nfc`) so decomposed
//!    Jamo never garble in DXF/DWG or CAD text styles.
//! 2. Converted into `ocs_raster_trace::MaskRect` boxes and masked out BEFORE
//!    binarization/thinning so Hangul strokes never shatter into noisy linework.
//! 3. Restored as editable `MTEXT` entities on `PDF_Text` / `RASTER_Text` with
//!    a Korean-capable text style (`PDF Korean`) whenever Hangul is present.

use document::entities::{AttachmentPoint, MText};
use document::types::Vector3;
use document::EntityType;
use ocs_raster_trace::MaskRect;
use serde::{Deserialize, Serialize};

use crate::modules::insert::pdf_import::ImageImport;
use crate::scene::model::pdf_vector::{compose_hangul_nfc, is_hangul};

/// One word or text span recognized in top-left image pixel coordinates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrWord {
    pub text: String,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    #[serde(default = "default_confidence")]
    pub confidence: f32,
}

fn default_confidence() -> f32 {
    100.0
}

/// One baseline-grouped OCR text line ready for masking and `MTEXT` placement.
#[derive(Clone, Debug, PartialEq)]
pub struct OcrLine {
    pub text: String,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub confidence: f32,
}

/// Complete OCR result for one raster image.
#[derive(Clone, Debug, Default)]
pub struct OcrPageResult {
    pub lines: Vec<OcrLine>,
    pub engine: String,
    pub warning: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum JsonOcrPayload {
    Array(Vec<OcrWord>),
    Object {
        #[serde(default)]
        words: Vec<OcrWord>,
        #[serde(default)]
        lines: Vec<OcrWord>,
        #[serde(default)]
        engine: Option<String>,
        #[serde(default)]
        warning: Option<String>,
    },
}

/// OCR confidence threshold below which items are flagged for `PDFCSVEXPORT` review.
pub const LOW_CONFIDENCE_THRESHOLD: f32 = 75.0;

/// Conservative filter that drops OCR hits likely caused by drawing symbols,
/// ticks, borders, or stray lines rather than real CAD text.
pub fn is_plausible_ocr_text(text: &str, width: usize, height: usize) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || width < 3 || height < 3 {
        return false;
    }
    // Require at least one letter, digit, or Hangul character so lone dashes,
    // pipes, box-drawing segments, dots, arrows, and shapes are never turned
    // into MTEXT or masked out before solid-mark detection.
    if !trimmed.chars().any(|ch| ch.is_alphanumeric() || is_hangul(ch)) {
        return false;
    }
    let char_count = trimmed.chars().count();
    if height > width.saturating_mul(20) {
        return false;
    }
    if char_count <= 3 && width > height.saturating_mul(40) {
        return false;
    }
    true
}

/// Parse JSON output from an out-of-process OCR worker (`plugins/opencad-ocr`
/// or `OCS_OCR_COMMAND`). Normalizes all Korean text to Unicode NFC.
pub fn parse_ocr_json(raw: &str) -> Result<OcrPageResult, String> {
    let trimmed = raw.trim().trim_start_matches('\u{FEFF}');
    if trimmed.is_empty() {
        return Ok(OcrPageResult {
            lines: Vec::new(),
            engine: "plugin".to_string(),
            warning: None,
        });
    }
    let payload: JsonOcrPayload =
        serde_json::from_str(trimmed).map_err(|e| format!("Invalid OCR JSON response: {e}"))?;
    let (words, pre_grouped, engine, warning) = match payload {
        JsonOcrPayload::Array(words) => (words, false, "plugin".to_string(), None),
        JsonOcrPayload::Object {
            words,
            lines,
            engine,
            warning,
        } => {
            let eng = engine.unwrap_or_else(|| "plugin".to_string());
            if !lines.is_empty() && words.is_empty() {
                (lines, true, eng, warning)
            } else {
                (words, false, eng, warning)
            }
        }
    };

    let clean_words: Vec<OcrWord> = words
        .into_iter()
        .filter_map(|mut w| {
            let text = compose_hangul_nfc(w.text.trim());
            if text.is_empty()
                || w.width == 0
                || w.height == 0
                || w.confidence < 15.0
                || !is_plausible_ocr_text(&text, w.width, w.height)
            {
                return None;
            }
            w.text = text;
            Some(w)
        })
        .collect();

    let lines = if pre_grouped {
        clean_words
            .into_iter()
            .map(|w| OcrLine {
                text: w.text,
                x: w.x,
                y: w.y,
                width: w.width,
                height: w.height,
                confidence: w.confidence,
            })
            .collect()
    } else {
        group_ocr_words_into_lines(&clean_words)
    };

    Ok(OcrPageResult {
        lines,
        engine,
        warning,
    })
}

/// Parse Tesseract `--psm 11 tsv` output into normalized OCR words.
pub fn parse_tesseract_tsv(tsv: &str) -> Vec<OcrWord> {
    let mut words = Vec::new();
    for (idx, line) in tsv.lines().enumerate() {
        if idx == 0 && line.starts_with("level\t") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 12 {
            continue;
        }
        // Level 5 is word level in Tesseract TSV.
        if cols[0].trim() != "5" {
            continue;
        }
        let text = compose_hangul_nfc(cols[11].trim());
        if text.is_empty() {
            continue;
        }
        let Ok(x) = cols[6].trim().parse::<usize>() else {
            continue;
        };
        let Ok(y) = cols[7].trim().parse::<usize>() else {
            continue;
        };
        let Ok(width) = cols[8].trim().parse::<usize>() else {
            continue;
        };
        let Ok(height) = cols[9].trim().parse::<usize>() else {
            continue;
        };
        let confidence = cols[10].trim().parse::<f32>().unwrap_or(0.0);
        if width == 0
            || height == 0
            || confidence < 25.0
            || !is_plausible_ocr_text(&text, width, height)
        {
            continue;
        }
        words.push(OcrWord {
            text,
            x,
            y,
            width,
            height,
            confidence,
        });
    }
    words
}

/// Group horizontally adjacent OCR words on the same baseline into clean CAD
/// text lines while keeping Korean syllable spacing natural.
pub fn group_ocr_words_into_lines(words: &[OcrWord]) -> Vec<OcrLine> {
    if words.is_empty() {
        return Vec::new();
    }
    let mut sorted = words.to_vec();
    sorted.sort_by(|a, b| {
        let ay = a.y + a.height / 2;
        let by = b.y + b.height / 2;
        ay.cmp(&by).then_with(|| a.x.cmp(&b.x))
    });

    let mut buckets: Vec<Vec<OcrWord>> = Vec::new();
    for word in sorted {
        let w_mid = word.y as f64 + word.height as f64 * 0.5;
        let mut placed = false;
        for bucket in &mut buckets {
            let ref_w = &bucket[0];
            let ref_mid = ref_w.y as f64 + ref_w.height as f64 * 0.5;
            let avg_h = 0.5 * (word.height as f64 + ref_w.height as f64);
            if (w_mid - ref_mid).abs() <= (avg_h * 0.55).max(4.0) {
                bucket.push(word.clone());
                placed = true;
                break;
            }
        }
        if !placed {
            buckets.push(vec![word]);
        }
    }

    let mut out = Vec::new();
    for mut bucket in buckets {
        bucket.sort_by_key(|w| w.x);
        // Split a horizontal row into separate text entities when the gap
        // exceeds 2.2x line height (e.g., separate callouts on the same row).
        let mut current: Vec<OcrWord> = Vec::new();
        for word in bucket {
            if let Some(prev) = current.last() {
                let prev_right = prev.x + prev.width;
                let gap = word.x.saturating_sub(prev_right) as f64;
                let h = prev.height.max(word.height) as f64;
                if gap > h * 2.2 {
                    out.push(merge_line_group(&current));
                    current.clear();
                }
            }
            current.push(word);
        }
        if !current.is_empty() {
            out.push(merge_line_group(&current));
        }
    }

    out.sort_by_key(|l| (l.y, l.x));
    out
}

fn merge_line_group(words: &[OcrWord]) -> OcrLine {
    let mut text = String::new();
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    let mut conf_sum = 0.0_f32;

    for (idx, w) in words.iter().enumerate() {
        if idx > 0 {
            let prev = &words[idx - 1];
            let prev_right = prev.x + prev.width;
            let gap = w.x.saturating_sub(prev_right) as f64;
            let h = prev.height.max(w.height).max(1) as f64;
            let prev_last_ko = prev.text.chars().last().is_some_and(is_hangul);
            let curr_first_ko = w.text.chars().next().is_some_and(is_hangul);
            // Tesseract often splits Korean syllables into separate tokens with
            // tiny gaps (< 0.35 * height); join them seamlessly unless there is
            // a real word gap.
            if !(prev_last_ko && curr_first_ko && gap < h * 0.35) {
                text.push(' ');
            }
        }
        text.push_str(&w.text);
        min_x = min_x.min(w.x);
        min_y = min_y.min(w.y);
        max_x = max_x.max(w.x + w.width);
        max_y = max_y.max(w.y + w.height);
        conf_sum += w.confidence;
    }

    OcrLine {
        text: compose_hangul_nfc(&text),
        x: min_x,
        y: min_y,
        width: max_x.saturating_sub(min_x),
        height: max_y.saturating_sub(min_y),
        confidence: conf_sum / words.len().max(1) as f32,
    }
}

/// Convert recognized OCR lines into padded pixel rectangles to mask out before
/// raster tracing.
pub fn ocr_mask_rects(
    lines: &[OcrLine],
    img_width: usize,
    img_height: usize,
    pad_px: usize,
) -> Vec<MaskRect> {
    lines
        .iter()
        .filter_map(|line| {
            if line.width == 0 || line.height == 0 {
                return None;
            }
            let x0 = line.x.saturating_sub(pad_px).min(img_width);
            let y0 = line.y.saturating_sub(pad_px).min(img_height);
            let x1 = line
                .x
                .saturating_add(line.width)
                .saturating_add(pad_px)
                .min(img_width);
            let y1 = line
                .y
                .saturating_add(line.height)
                .saturating_add(pad_px)
                .min(img_height);
            if x1 <= x0 || y1 <= y0 {
                return None;
            }
            Some(MaskRect {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
            })
        })
        .collect()
}

/// Convert OCR text lines into world-placed editable `MTEXT` entities on
/// `text_layer`. Returns `(entities, needs_korean_style)`.
pub fn ocr_lines_to_mtext(
    lines: &[OcrLine],
    image: &ImageImport,
    text_layer: &str,
) -> (Vec<EntityType>, bool) {
    let img_h = image.height as f64;
    let px_scale_v = image.v.length().max(1e-6);
    let rotation = image.u.y.atan2(image.u.x);
    let mut needs_korean_style = false;
    let mut out = Vec::with_capacity(lines.len());

    for line in lines {
        let value = compose_hangul_nfc(line.text.trim());
        if value.is_empty() {
            continue;
        }
        let has_ko = value.chars().any(is_hangul);
        needs_korean_style |= has_ko;

        // Place at MiddleLeft of the OCR box so text aligns cleanly over the
        // masked pixel region regardless of font ascent/descent differences.
        let px_x = line.x as f64;
        let px_y = line.y as f64 + line.height as f64 * 0.5;
        let pos = image.insertion + image.u * px_x + image.v * (img_h - px_y);
        let world_height = (line.height as f64 * px_scale_v * 0.85).max(1e-3);

        let mut mt = MText::new();
        mt.value = value;
        mt.insertion_point = Vector3::new(pos.x, pos.y, pos.z);
        mt.height = world_height;
        mt.rotation = rotation;
        mt.attachment_point = AttachmentPoint::MiddleLeft;
        mt.common.layer = text_layer.to_string();
        if has_ko {
            mt.style = "PDF Korean".to_string();
        }
        out.push(EntityType::MText(Box::new(mt)));
    }

    (out, needs_korean_style)
}

/// The least difference in brightness between ink and paper.
const LEAST_CONTRAST: u8 = 40;

/// Engines leave margins of their own around a text (RapidOCR makes its boxes
/// nearly half as high again), but the box gives the text its height.
#[cfg(not(target_arch = "wasm32"))]
fn fit_to_ink(line: OcrLine, image: &image::RgbImage) -> OcrLine {
    let end = |start: usize, size: usize, all: u32| start.saturating_add(size).min(all as usize);
    let (right, low) = (
        end(line.x, line.width, image.width()),
        end(line.y, line.height, image.height()),
    );
    let brightness = |x: usize, y: usize| {
        let [r, g, b] = image.get_pixel(x as u32, y as u32).0.map(u32::from);
        ((299 * r + 587 * g + 114 * b) / 1000) as u8
    };
    let pixels = || (line.y..low).flat_map(|y| (line.x..right).map(move |x| (x, y)));
    let (dark, bright) = pixels()
        .map(|(x, y)| brightness(x, y))
        .fold((u8::MAX, 0), |(dark, bright), b| {
            (dark.min(b), bright.max(b))
        });
    if bright.saturating_sub(dark) < LEAST_CONTRAST {
        return line;
    }
    let middle = dark + (bright - dark) / 2;
    let ink = || pixels().filter(|&(x, y)| brightness(x, y) <= middle);
    let (x0, y0, x1, y1) = ink().fold((right, low, 0, 0), |(x0, y0, x1, y1), (x, y)| {
        (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1))
    });
    OcrLine {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
        ..line
    }
}

/// A program of which no console window opens and whose Python writes UTF-8:
/// on Windows it writes the code page of the system, which garbles Hangul.
#[cfg(not(target_arch = "wasm32"))]
fn ocr_command(program: &str) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command.env("PYTHONUTF8", "1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// Native out-of-process OCR invocation (`OCS_OCR_COMMAND` plugin worker or
/// system `tesseract` CLI with `kor+eng`). Keeps the core binary and WASM
/// bundle completely free of heavy OCR models.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_ocr_rgba(
    rgba: &[u8],
    width: u32,
    height: u32,
    custom_cmd: Option<&str>,
) -> Result<OcrPageResult, String> {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempFileGuard(PathBuf);
    impl Drop for TempFileGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4));
    if width == 0 || height == 0 || expected != Some(rgba.len()) {
        return Err("Invalid RGBA dimensions for OCR".to_string());
    }

    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = std::env::temp_dir().join(format!(
        "ocs_ocr_{}_{}.png",
        std::process::id(),
        seq
    ));
    let _guard = TempFileGuard(tmp_path.clone());

    // A one-bit scan is ink on clear paper. An engine that does not know of
    // transparency would see the ink everywhere.
    let on_white = |p: &[u8]| {
        let alpha = u32::from(p[3]);
        [p[0], p[1], p[2]].map(|c| ((u32::from(c) * alpha + 255 * (255 - alpha)) / 255) as u8)
    };
    let rgb = rgba.chunks_exact(4).flat_map(on_white).collect();
    let img_buf: image::RgbImage = image::ImageBuffer::from_raw(width, height, rgb)
        .ok_or_else(|| "Failed to construct RGB image for OCR".to_string())?;
    img_buf
        .save_with_format(&tmp_path, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to write temporary OCR PNG: {e}"))?;

    // 1. Check explicit command or OCS_OCR_COMMAND (e.g., `python3 plugins/opencad-ocr/ocr_worker.py`).
    let env_cmd = std::env::var("OCS_OCR_COMMAND").ok();
    let configured = custom_cmd
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| env_cmd.as_deref().map(str::trim).filter(|s| !s.is_empty()));

    if let Some(cmd_line) = configured {
        let parts = split_command_line(cmd_line);
        let Some((program, args)) = parts.split_first() else {
            return Err("OCS_OCR_COMMAND is empty".to_string());
        };
        let output = ocr_command(program)
            .args(args)
            .arg(&tmp_path)
            .output()
            .map_err(|e| format!("Failed to launch OCR plugin '{program}': {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "OCR plugin '{program}' failed ({}): {}",
                output.status,
                stderr.trim()
            ));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut found = parse_ocr_json(&stdout)?;
        let fitted = found
            .lines
            .into_iter()
            .map(|line| fit_to_ink(line, &img_buf));
        found.lines = fitted.collect();
        return Ok(found);
    }

    // 2. Fallback to system `tesseract` CLI with Korean + English (`kor+eng`).
    let try_tesseract = |lang: &str| {
        ocr_command("tesseract")
            .arg(&tmp_path)
            .arg("stdout")
            .args(["-l", lang, "--psm", "11", "tsv"])
            .output()
    };

    match try_tesseract("kor+eng") {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let words = parse_tesseract_tsv(&stdout);
            return Ok(OcrPageResult {
                lines: group_ocr_words_into_lines(&words),
                engine: "tesseract (kor+eng)".to_string(),
                warning: None,
            });
        }
        Ok(out) => {
            // Try English-only if `kor.traineddata` is not installed.
            if let Ok(en_out) = try_tesseract("eng") {
                if en_out.status.success() {
                    let stdout = String::from_utf8_lossy(&en_out.stdout);
                    let words = parse_tesseract_tsv(&stdout);
                    return Ok(OcrPageResult {
                        lines: group_ocr_words_into_lines(&words),
                        engine: "tesseract (eng)".to_string(),
                        warning: Some(
                            "Korean OCR language data (kor) is not installed; fell back to English. Install tesseract-ocr-kor or configure OCS_OCR_COMMAND for Korean OCR."
                                .to_string(),
                        ),
                    });
                }
            }
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!("tesseract failed: {}", stderr.trim()));
        }
        Err(_) => {}
    }

    Err(
        "No Korean/English OCR backend found. Install `tesseract` with `kor` data (e.g. `tesseract-ocr-kor`) or set `OCS_OCR_COMMAND` to `python3 plugins/opencad-ocr/ocr_worker.py` (`python` on Windows)."
            .to_string(),
    )
}

#[cfg(target_arch = "wasm32")]
pub fn run_ocr_rgba(
    _rgba: &[u8],
    _width: u32,
    _height: u32,
    _custom_cmd: Option<&str>,
) -> Result<OcrPageResult, String> {
    Err("External OCR plugin execution is available in the desktop app.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn split_command_line(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in line.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_normalizes_korean_nfd_to_nfc() {
        let json = r#"{
            "engine": "opencad-ocr-test",
            "words": [
                {"text": "1\u110e\u1173\u11bc", "x": 40, "y": 50, "width": 24, "height": 18, "confidence": 94.0},
                {"text": "\u1111\u1167\u11bc\u1106\u1167\u11ab\u1103\u1169", "x": 74, "y": 51, "width": 60, "height": 18, "confidence": 92.5}
            ]
        }"#;
        let res = parse_ocr_json(json).expect("valid json");
        assert_eq!(res.engine, "opencad-ocr-test");
        assert_eq!(res.lines.len(), 1);
        assert_eq!(res.lines[0].text, "1층 평면도");
        assert_eq!(res.lines[0].x, 40);
        assert_eq!(res.lines[0].width, 94);
    }

    #[test]
    fn parses_tesseract_tsv_and_joins_close_korean_syllables() {
        let tsv = "\
level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext
4\t1\t1\t1\t1\t0\t10\t20\t100\t20\t-1\t
5\t1\t1\t1\t1\t1\t10\t20\t18\t20\t95.0\t평
5\t1\t1\t1\t1\t2\t30\t20\t18\t20\t94.0\t면
5\t1\t1\t1\t1\t3\t50\t20\t18\t20\t96.0\t도
5\t1\t1\t1\t1\t4\t80\t20\t36\t20\t91.0\tA-101
5\t1\t1\t1\t1\t5\t220\t20\t24\t20\t90.0\t주방
5\t1\t1\t1\t1\t6\t260\t20\t10\t20\t10.0\tnoise
";
        let words = parse_tesseract_tsv(tsv);
        assert_eq!(words.len(), 5, "low-confidence noise dropped");
        let lines = group_ocr_words_into_lines(&words);
        assert_eq!(lines.len(), 2, "far-right callout splits into separate line");
        assert_eq!(lines[0].text, "평면도 A-101");
        assert_eq!(lines[1].text, "주방");
    }

    #[test]
    fn ocr_boxes_mask_raster_and_produce_korean_mtext() {
        let lines = vec![OcrLine {
            text: "1층 평면도".to_string(),
            x: 50,
            y: 40,
            width: 80,
            height: 20,
            confidence: 95.0,
        }];
        let rects = ocr_mask_rects(&lines, 200, 150, 3);
        assert_eq!(
            rects,
            vec![MaskRect {
                x: 47,
                y: 37,
                width: 86,
                height: 26,
            }]
        );

        let img = ImageImport {
            rgba: vec![255; 200 * 150 * 4],
            width: 200,
            height: 150,
            insertion: Vector3::new(10.0, 20.0, 0.0),
            u: Vector3::new(0.5, 0.0, 0.0),
            v: Vector3::new(0.0, 0.5, 0.0),
            layer: "PDF_Images".to_string(),
        };
        let (entities, needs_ko) = ocr_lines_to_mtext(&lines, &img, "PDF_Text");
        assert!(needs_ko);
        assert_eq!(entities.len(), 1);
        let EntityType::MText(mt) = &entities[0] else {
            panic!("expected MText");
        };
        assert_eq!(mt.value, "1층 평면도");
        assert_eq!(mt.style, "PDF Korean");
        assert_eq!(mt.common.layer, "PDF_Text");
        assert!((mt.insertion_point.x - 35.0).abs() < 1e-6);
        assert!((mt.insertion_point.y - 70.0).abs() < 1e-6);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_text_box_is_fitted_to_the_ink_in_it() {
        // Grey ink on yellowed paper, found with a wide margin.
        let image = image::RgbImage::from_fn(100, 60, |x, y| {
            let ink = (30..70).contains(&x) && (20..35).contains(&y) && (x + y) % 3 != 0;
            image::Rgb(if ink {
                [110, 110, 120]
            } else {
                [240, 235, 200]
            })
        });
        let line = OcrLine {
            text: "거실".to_string(),
            x: 20,
            y: 10,
            width: 60,
            height: 40,
            confidence: 90.0,
        };
        let fitted = fit_to_ink(line.clone(), &image);
        assert_eq!(
            (fitted.x, fitted.y, fitted.width, fitted.height),
            (30, 20, 40, 15)
        );
        // Bare paper gives nothing to go by, and a box may reach past the edge.
        let bare = OcrLine {
            x: 80,
            y: 40,
            width: usize::MAX,
            height: 500,
            ..line
        };
        assert_eq!(fit_to_ink(bare.clone(), &image), bare);
    }

    #[test]
    fn run_ocr_rgba_invokes_custom_plugin_worker_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("mock_ocr.py");
        std::fs::write(
            &script,
            r#"import json, sys, os, shutil
shutil.copy(sys.argv[1], os.path.join(os.path.dirname(__file__), "seen.png"))
print(json.dumps({
    "engine": "mock-kor-ocr",
    "words": [
        {"text": "거실", "x": 10, "y": 12, "width": 30, "height": 14, "confidence": 98.0}
    ]
}, ensure_ascii=False))
"#,
        )
        .unwrap();
        // On Windows `python3` is only a hint at the Microsoft Store.
        let python = if cfg!(windows) { "python" } else { "python3" };
        let cmd = format!("{python} \"{}\"", script.display());
        // Black ink on clear paper, as a one-bit scan is read.
        let mut rgba = [0, 0, 0, 0].repeat(64 * 48);
        rgba[3] = 255;
        let res = run_ocr_rgba(&rgba, 64, 48, Some(&cmd)).expect("mock plugin succeeds");
        // An engine that knows no transparency still sees the ink.
        let seen = image::open(dir.path().join("seen.png")).unwrap();
        assert_eq!(seen.color(), image::ColorType::Rgb8);
        let (ink, paper) = seen.as_bytes().split_at(3);
        assert_eq!(ink, [0; 3]);
        assert!(paper.iter().all(|c| *c == 255));
        assert_eq!(res.engine, "mock-kor-ocr");
        assert_eq!(res.lines.len(), 1);
        assert_eq!(res.lines[0].text, "거실");
    }

    #[test]
    fn filters_symbol_and_line_noise_while_keeping_cad_text() {
        let json = r#"{
            "engine": "rapidocr (korean)",
            "lines": [
                {"text": "거실", "x": 10, "y": 10, "width": 30, "height": 14, "confidence": 95.0},
                {"text": "Ø150", "x": 50, "y": 10, "width": 36, "height": 14, "confidence": 91.0},
                {"text": "A", "x": 90, "y": 10, "width": 10, "height": 12, "confidence": 90.0},
                {"text": "───", "x": 10, "y": 40, "width": 40, "height": 4, "confidence": 92.0},
                {"text": "|", "x": 60, "y": 40, "width": 4, "height": 20, "confidence": 90.0},
                {"text": "●", "x": 80, "y": 40, "width": 12, "height": 12, "confidence": 89.0},
                {"text": "1", "x": 100, "y": 40, "width": 2, "height": 10, "confidence": 90.0},
                {"text": "A", "x": 120, "y": 40, "width": 200, "height": 4, "confidence": 90.0}
            ]
        }"#;
        let res = parse_ocr_json(json).expect("valid json");
        let kept: Vec<&str> = res.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(kept, vec!["거실", "Ø150", "A"]);
    }
}
