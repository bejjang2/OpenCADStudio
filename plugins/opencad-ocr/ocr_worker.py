#!/usr/bin/env python3
"""Out-of-process Korean/English OCR worker for OpenCADStudio.

Protocol (`OCS_OCR_COMMAND="python3 plugins/opencad-ocr/ocr_worker.py"`):
  argv[1]: Path to an RGBA/RGB PNG exported by OpenCADStudio.
  stdout:  UTF-8 JSON payload:
           {
             "engine": "...",
             "warning": null | "...",
             "lines": [
               {"text": "...", "x": 10, "y": 20, "width": 80, "height": 18, "confidence": 95.0}
             ]
           }

Backends tried automatically when `OCS_OCR_BACKEND` is unset (local-only,
never uploads drawings externally):
  1. rapidocr (ONNX PaddleOCR; its Korean model is downloaded once, on first use)
  2. paddleocr (PP-OCR with lang="korean")
  3. tesseract CLI (`tesseract <png> stdout -l kor+eng --psm 11 tsv`, falling back to `eng`)
  4. rapidocr-onnxruntime (the older RapidOCR package; its models read no Hangul)

Opt-in cloud / hybrid backends (require explicit `OCS_OCR_BACKEND`):
  - hybrid (`OCS_OCR_BACKEND=hybrid`): runs local box detection first, keeps
    exact local pixel boxes, and sends ONLY low-confidence or ambiguous-symbol
    crops to Gemini Vision (`store=False`).
  - gemini (`OCS_OCR_BACKEND=gemini`): sends the full page PNG to Gemini Vision
    via `google-genai` Interactions API (`store=False`).

Environment variables for Gemini Vision / Hybrid:
  GEMINI_API_KEY / GOOGLE_API_KEY  API key (never hardcoded)
  OCS_OCR_GEMINI_MODEL             Model ID (default: `gemini-helium`)
  OCS_OCR_HYBRID_THRESHOLD         Confidence below which hybrid sends crops to
                                   Gemini (default: `80`)
  OCS_OCR_BACKEND                  Explicit backend (`rapidocr`, `paddleocr`,
                                   `tesseract`, `hybrid`, `gemini`,
                                   `rapidocr-onnxruntime`)

All recognized text is normalized to Unicode NFC so Korean Hangul never splits
into decomposed Jamo (NFD).
"""

from __future__ import annotations

import base64
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import unicodedata
from typing import Any

DEFAULT_GEMINI_MODEL = "gemini-helium"
DEFAULT_HYBRID_THRESHOLD = 80.0
HYBRID_BATCH_SIZE = 12
LOW_CONFIDENCE_REVIEW_THRESHOLD = 75.0
_SUSPICIOUS_TEXT_RE = re.compile(r"[\ufffd\u25a0\u25a1\u25af\u1100-\u11ff\u3130-\u318f]")
_AMBIGUOUS_SYMBOL_CHARS = ("Ø", "∅", "φ", "Φ", "±", "°", "㎡")

GEMINI_OCR_PROMPT = """You are a high-precision OCR engine for 2D architectural, civil, and mechanical CAD drawings in Korean (Hangul) and English.

Extract EVERY visible text string in this drawing image: room names, titles, dimensions, leader notes, elevations, grid labels, and CAD symbols (such as Ø, ±, m², °, ×, 1/100, FL±0, R, C).

Rules:
- Keep Korean Hangul syllables exact and complete (standard NFC spelling, natural word spacing).
- Keep numbers, units, and CAD symbols exact.
- Return a TIGHT axis-aligned bounding box around ONLY the text characters (do NOT include nearby wall lines, borders, or dimension arrows).
- Use normalized coordinates from 0 to 1000 relative to the full image (xmin, xmax left-to-right; ymin, ymax top-to-bottom).
- Set `confidence` (0-100) honestly; use lower values (40-70) for blurry, skewed, or partially occluded text so the user can review them in CAD.
- Respond with ONLY a valid JSON array — no markdown commentary outside the JSON:
[
  {"text": "1층 평면도", "ymin": 120, "xmin": 340, "ymax": 160, "xmax": 510, "confidence": 95}
]
If no text is visible, return []."""


def nfc(text: str) -> str:
    return unicodedata.normalize("NFC", text.strip())


def read_png_dimensions(image_path: str) -> tuple[int, int]:
    """Read `(width, height)` directly from a PNG IHDR chunk without extra deps."""
    with open(image_path, "rb") as f:
        header = f.read(24)
    if len(header) == 24 and header[:8] == b"\x89PNG\r\n\x1a\n" and header[12:16] == b"IHDR":
        width, height = struct.unpack(">II", header[16:24])
        if width > 0 and height > 0:
            return int(width), int(height)
    raise ValueError(f"Unsupported or invalid PNG header in {image_path}")


def _extract_json_array(raw_text: str) -> list[Any]:
    """Parse a JSON array from model output, tolerating optional markdown fences."""
    cleaned = raw_text.strip()
    if cleaned.startswith("```"):
        cleaned = re.sub(r"^```(?:json)?\s*", "", cleaned, flags=re.IGNORECASE)
        cleaned = re.sub(r"\s*```$", "", cleaned)
        cleaned = cleaned.strip()

    try:
        parsed = json.loads(cleaned)
    except json.JSONDecodeError:
        start = cleaned.find("[")
        end = cleaned.rfind("]")
        if start == -1 or end <= start:
            raise ValueError(f"Gemini OCR response did not contain a JSON array: {raw_text[:200]!r}")
        parsed = json.loads(cleaned[start : end + 1])

    if isinstance(parsed, dict):
        for key in ("lines", "words", "items", "results"):
            if isinstance(parsed.get(key), list):
                return parsed[key]
        raise ValueError("Gemini OCR JSON object has no recognizable list field")
    if not isinstance(parsed, list):
        raise ValueError("Gemini OCR JSON response must be an array")
    return parsed


def parse_gemini_json(
    raw_text: str,
    img_width: int,
    img_height: int,
) -> list[dict[str, Any]]:
    """Convert Gemini normalized `[0..1000]` text boxes to clamped pixel boxes."""
    if img_width <= 0 or img_height <= 0:
        return []
    items = _extract_json_array(raw_text)
    lines: list[dict[str, Any]] = []

    for item in items:
        if not isinstance(item, dict):
            continue
        raw_label = item.get("text") or item.get("label") or ""
        text = nfc(str(raw_label))
        if not text:
            continue

        # Accept either flat keys (`ymin/xmin/ymax/xmax`), `y/x/y2/x2`, or `box_2d`.
        box_2d = item.get("box_2d")
        if isinstance(box_2d, (list, tuple)) and len(box_2d) == 4:
            ymin, xmin, ymax, xmax = box_2d
        else:
            ymin = item.get("ymin", item.get("y"))
            xmin = item.get("xmin", item.get("x"))
            ymax = item.get("ymax", item.get("y2"))
            xmax = item.get("xmax", item.get("x2"))
        if None in (ymin, xmin, ymax, xmax):
            continue
        try:
            ny0, nx0, ny1, nx1 = float(ymin), float(xmin), float(ymax), float(xmax)
        except (TypeError, ValueError):
            continue

        if ny0 > ny1:
            ny0, ny1 = ny1, ny0
        if nx0 > nx1:
            nx0, nx1 = nx1, nx0

        x0 = int(round(max(0.0, min(1000.0, nx0)) * img_width / 1000.0))
        y0 = int(round(max(0.0, min(1000.0, ny0)) * img_height / 1000.0))
        x1 = int(round(max(0.0, min(1000.0, nx1)) * img_width / 1000.0))
        y1 = int(round(max(0.0, min(1000.0, ny1)) * img_height / 1000.0))
        x0 = max(0, min(img_width - 1, x0))
        y0 = max(0, min(img_height - 1, y0))
        x1 = max(x0, min(img_width, x1))
        y1 = max(y0, min(img_height, y1))
        w = x1 - x0
        h = y1 - y0
        if w == 0 or h == 0:
            continue

        try:
            conf = float(item.get("confidence", 90.0))
        except (TypeError, ValueError):
            conf = 90.0
        conf = max(0.0, min(100.0, conf))

        lines.append(
            {
                "text": text,
                "x": x0,
                "y": y0,
                "width": w,
                "height": h,
                "confidence": conf,
            }
        )

    return lines


def try_gemini(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    api_key = os.environ.get("GEMINI_API_KEY") or os.environ.get("GOOGLE_API_KEY")
    if not api_key:
        if explicit:
            raise RuntimeError(
                "GEMINI_API_KEY (or GOOGLE_API_KEY) environment variable is not set."
            )
        return None

    try:
        from google import genai  # type: ignore
    except ImportError:
        if explicit:
            raise RuntimeError(
                "The `google-genai` SDK is not installed. Run: pip install -U google-genai"
            )
        return None

    model = os.environ.get("OCS_OCR_GEMINI_MODEL", DEFAULT_GEMINI_MODEL).strip() or DEFAULT_GEMINI_MODEL
    img_width, img_height = read_png_dimensions(image_path)
    with open(image_path, "rb") as f:
        img_b64 = base64.b64encode(f.read()).decode("utf-8")

    client = genai.Client(api_key=api_key)
    interaction = client.interactions.create(
        model=model,
        # Opt out of server-side storage to protect user CAD drawings.
        store=False,
        input=[
            {"type": "image", "mime_type": "image/png", "data": img_b64},
            {"type": "text", "text": GEMINI_OCR_PROMPT},
        ],
    )
    raw_text = interaction.output_text or "[]"
    lines = parse_gemini_json(raw_text, img_width, img_height)

    warning: str | None = None
    low_conf = sum(1 for item in lines if item["confidence"] < 75.0)
    if low_conf:
        warning = (
            f"Gemini OCR flagged {low_conf} low-confidence text item(s); "
            "run PDFCSVEXPORT to review them."
        )

    return {
        "engine": f"gemini ({model})",
        "warning": warning,
        "lines": lines,
    }


def text_line(box: Any, text: str, score: float) -> dict[str, Any] | None:
    """One line of RapidOCR output: its four corners, its text, and a score up to 1."""
    clean = nfc(str(text))
    xs = [float(p[0]) for p in box]
    ys = [float(p[1]) for p in box]
    x0, x1 = int(round(min(xs))), int(round(max(xs)))
    y0, y1 = int(round(min(ys))), int(round(max(ys)))
    w, h = x1 - x0, y1 - y0
    if not clean or w <= 0 or h <= 0:
        return None
    return {
        "text": clean,
        "x": max(0, x0),
        "y": max(0, y0),
        "width": w,
        "height": h,
        "confidence": float(score) * 100.0,
    }


def try_rapidocr(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    try:
        from rapidocr import LangRec, ModelType, OCRVersion, RapidOCR  # type: ignore
    except ImportError:
        if explicit:
            raise RuntimeError(
                "`rapidocr` is not installed. Run: pip install rapidocr onnxruntime "
                "(the older `rapidocr-onnxruntime` package reads no Hangul)"
            )
        return None

    ocr = RapidOCR(
        params={
            # The models inside the package read no Hangul.
            "Rec.lang_type": LangRec.KOREAN,
            "Rec.ocr_version": OCRVersion.PPOCRV5,
            "Rec.model_type": ModelType.MOBILE,
            # An A3 page at 300 dpi fits; at the usual 2000 pixels small text is lost.
            "Global.max_side_len": 5000,
            # Drawings have no upside-down text, but small Hangul was taken for it.
            "Global.use_cls": False,
            "Global.log_level": "warning",
        }
    )
    found = ocr(image_path)
    lines = []
    if found.boxes is not None:
        lines = [text_line(*item) for item in zip(found.boxes, found.txts, found.scores)]
    return {
        "engine": "rapidocr (korean)",
        "warning": None,
        "lines": [line for line in lines if line],
    }


def try_rapidocr_onnxruntime(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    try:
        from rapidocr_onnxruntime import RapidOCR  # type: ignore
    except ImportError:
        if explicit:
            raise RuntimeError("`rapidocr-onnxruntime` is not installed.")
        return None

    found, _ = RapidOCR()(image_path)
    lines = [text_line(*item) for item in found or []]
    return {
        "engine": "rapidocr-onnxruntime",
        "warning": (
            "`rapidocr-onnxruntime` reads no Hangul. "
            "For Korean drawings run: pip install rapidocr onnxruntime"
        ),
        "lines": [line for line in lines if line],
    }


def try_paddleocr(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    try:
        from paddleocr import PaddleOCR  # type: ignore
    except ImportError:
        if explicit:
            raise RuntimeError("`paddleocr` is not installed.")
        return None

    ocr = PaddleOCR(use_angle_cls=True, lang="korean", show_log=False)
    pages = ocr.ocr(image_path, cls=True) or []
    lines: list[dict[str, Any]] = []
    for page in pages:
        if not page:
            continue
        for item in page:
            box, (text, score) = item
            clean = nfc(str(text))
            if not clean:
                continue
            xs = [float(p[0]) for p in box]
            ys = [float(p[1]) for p in box]
            x0, x1 = int(round(min(xs))), int(round(max(xs)))
            y0, y1 = int(round(min(ys))), int(round(max(ys)))
            w, h = max(0, x1 - x0), max(0, y1 - y0)
            if w == 0 or h == 0:
                continue
            lines.append(
                {
                    "text": clean,
                    "x": max(0, x0),
                    "y": max(0, y0),
                    "width": w,
                    "height": h,
                    "confidence": float(score) * 100.0,
                }
            )
    return {"engine": "paddleocr (korean)", "warning": None, "lines": lines}


def parse_tesseract_tsv(tsv: str) -> list[dict[str, Any]]:
    words: list[dict[str, Any]] = []
    for idx, line in enumerate(tsv.splitlines()):
        if idx == 0 and line.startswith("level\t"):
            continue
        cols = line.split("\t")
        if len(cols) < 12 or cols[0].strip() != "5":
            continue
        text = nfc(cols[11])
        if not text:
            continue
        try:
            x = int(cols[6])
            y = int(cols[7])
            w = int(cols[8])
            h = int(cols[9])
            conf = float(cols[10])
        except ValueError:
            continue
        if w <= 0 or h <= 0 or conf < 25.0:
            continue
        words.append(
            {
                "text": text,
                "x": max(0, x),
                "y": max(0, y),
                "width": w,
                "height": h,
                "confidence": conf,
            }
        )
    return words


def try_tesseract(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    exe = shutil.which("tesseract")
    if not exe:
        if explicit:
            raise RuntimeError("`tesseract` executable not found on PATH.")
        return None
    lang = os.environ.get("OCS_OCR_LANG", "kor+eng")
    proc = subprocess.run(
        [exe, image_path, "stdout", "-l", lang, "--psm", "11", "tsv"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    warning: str | None = None
    used_lang = lang
    if proc.returncode != 0 and lang != "eng":
        proc = subprocess.run(
            [exe, image_path, "stdout", "-l", "eng", "--psm", "11", "tsv"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        if proc.returncode == 0:
            used_lang = "eng"
            warning = (
                "Korean tesseract language pack (kor) is not installed; "
                "install tesseract-ocr-kor for Korean CAD text recognition."
            )
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr.strip() or f"tesseract exited with {proc.returncode}")

    return {
        "engine": f"tesseract ({used_lang})",
        "warning": warning,
        "words": parse_tesseract_tsv(proc.stdout),
    }


def _hybrid_threshold() -> float:
    raw = os.environ.get("OCS_OCR_HYBRID_THRESHOLD", "").strip()
    if not raw:
        return DEFAULT_HYBRID_THRESHOLD
    try:
        return max(0.0, min(100.0, float(raw)))
    except ValueError:
        return DEFAULT_HYBRID_THRESHOLD


def needs_hybrid_refinement(item: dict[str, Any], threshold: float) -> bool:
    """Return True if a local OCR item should be double-checked by Gemini Vision."""
    text = str(item.get("text", ""))
    try:
        conf = float(item.get("confidence", 0.0))
    except (TypeError, ValueError):
        conf = 0.0
    if conf < threshold:
        return True
    if _SUSPICIOUS_TEXT_RE.search(text):
        return True
    if "?" in text and len(text.strip()) <= 4:
        return True
    if any(ch in text for ch in _AMBIGUOUS_SYMBOL_CHARS):
        return True
    return False


HYBRID_CROP_PROMPT = """You are verifying cropped regions from a 2D Korean/English CAD drawing.
Each crop below is labeled with `Crop id=N` and the local OCR guess.

Rules:
- Read ONLY the visible text characters inside each crop in exact Unicode NFC Korean (Hangul), English, numbers, and CAD symbols (Ø, ±, m², °, ×, 1/100, FL±0, R, C).
- If a crop contains ONLY a drawing symbol, line, wall corner, dot, arrow, or noise (NOT real text), return `"text": ""` so it is excluded from MTEXT.
- Respond with ONLY a valid JSON array — no markdown commentary outside the JSON:
[
  {"id": 0, "text": "평면도", "confidence": 95}
]"""


def try_hybrid(image_path: str, explicit: bool = False) -> dict[str, Any] | None:
    """Local box detection + selective Gemini Vision refinement on low-confidence crops.

    Preserves exact local pixel bounding boxes so nearby wall lines are never
    erased by slightly wider VLM boxes, and drops crops confirmed to be pure
    drawing symbols or noise.
    """
    local_res: dict[str, Any] | None = None
    for runner in (try_rapidocr, try_paddleocr, try_tesseract, try_rapidocr_onnxruntime):
        try:
            local_res = runner(image_path, explicit=False)
        except Exception as exc:
            sys.stderr.write(f"Hybrid local OCR error: {exc}\n")
            continue
        if local_res is not None:
            break

    if local_res is None:
        if explicit:
            raise RuntimeError(
                "Hybrid OCR requires a local backend (`rapidocr`, `paddleocr`, or `tesseract`)."
            )
        return None

    local_engine = str(local_res.get("engine", "local"))
    items_key = "lines" if "lines" in local_res else "words"
    items: list[dict[str, Any]] = [dict(x) for x in (local_res.get(items_key) or [])]
    threshold = _hybrid_threshold()
    candidate_indices = [i for i, item in enumerate(items) if needs_hybrid_refinement(item, threshold)]

    warnings: list[str] = []
    if local_res.get("warning"):
        warnings.append(str(local_res["warning"]))

    if not candidate_indices:
        return {
            "engine": f"hybrid ({local_engine})",
            "warning": " ".join(warnings) if warnings else None,
            items_key: items,
        }

    def local_only_fallback(reason: str) -> dict[str, Any]:
        low_conf = sum(
            1 for item in items if float(item.get("confidence", 0.0)) < LOW_CONFIDENCE_REVIEW_THRESHOLD
        )
        warnings.append(reason)
        if low_conf:
            warnings.append(
                f"{low_conf} low-confidence item(s) remain; run PDFCSVEXPORT to review them."
            )
        return {
            "engine": f"hybrid ({local_engine}, local-only)",
            "warning": " ".join(warnings),
            items_key: items,
        }

    api_key = os.environ.get("GEMINI_API_KEY") or os.environ.get("GOOGLE_API_KEY")
    if not api_key:
        return local_only_fallback(
            "GEMINI_API_KEY is not set; skipped Gemini crop refinement."
        )

    try:
        from google import genai  # type: ignore
    except ImportError:
        return local_only_fallback(
            "`google-genai` SDK is not installed; skipped Gemini crop refinement."
        )

    try:
        from PIL import Image  # type: ignore
    except ImportError:
        return local_only_fallback(
            "`Pillow` is not installed; skipped Gemini crop refinement."
        )

    model = os.environ.get("OCS_OCR_GEMINI_MODEL", DEFAULT_GEMINI_MODEL).strip() or DEFAULT_GEMINI_MODEL
    client = genai.Client(api_key=api_key)

    refined_count = 0
    dropped_indices: set[int] = set()
    with Image.open(image_path) as img:
        rgb = img.convert("RGB")
        img_w, img_h = rgb.size
        for batch_start in range(0, len(candidate_indices), HYBRID_BATCH_SIZE):
            batch = candidate_indices[batch_start : batch_start + HYBRID_BATCH_SIZE]
            payload: list[dict[str, Any]] = [{"type": "text", "text": HYBRID_CROP_PROMPT}]
            for idx in batch:
                item = items[idx]
                x = int(item.get("x", 0))
                y = int(item.get("y", 0))
                w = max(1, int(item.get("width", 1)))
                h = max(1, int(item.get("height", 1)))
                pad = max(4, int(round(max(w, h) * 0.2)))
                x0 = max(0, x - pad)
                y0 = max(0, y - pad)
                x1 = min(img_w, x + w + pad)
                y1 = min(img_h, y + h + pad)
                if x1 <= x0 or y1 <= y0:
                    continue
                buf = io.BytesIO()
                rgb.crop((x0, y0, x1, y1)).save(buf, format="PNG")
                crop_b64 = base64.b64encode(buf.getvalue()).decode("utf-8")
                payload.append(
                    {
                        "type": "text",
                        "text": f"Crop id={idx} (local OCR guess: {item.get('text', '')!r}):",
                    }
                )
                payload.append({"type": "image", "mime_type": "image/png", "data": crop_b64})

            if len(payload) == 1:
                continue
            interaction = client.interactions.create(
                model=model,
                # Opt out of server-side storage to protect user CAD drawings.
                store=False,
                input=payload,
            )
            updates = _extract_json_array(interaction.output_text or "[]")
            valid_ids = set(batch)
            for upd in updates:
                if not isinstance(upd, dict) or "id" not in upd:
                    continue
                try:
                    idx = int(upd["id"])
                except (TypeError, ValueError):
                    continue
                if idx not in valid_ids:
                    continue
                new_text = nfc(str(upd.get("text", "")))
                if not new_text:
                    dropped_indices.add(idx)
                    continue
                try:
                    new_conf = max(0.0, min(100.0, float(upd.get("confidence", 90.0))))
                except (TypeError, ValueError):
                    new_conf = 90.0
                # Preserve exact local x/y/width/height coordinates.
                items[idx]["text"] = new_text
                items[idx]["confidence"] = new_conf
                refined_count += 1

    final_items = [item for i, item in enumerate(items) if i not in dropped_indices]
    notes: list[str] = []
    if refined_count or dropped_indices:
        notes.append(
            f"Hybrid OCR refined {refined_count} crop(s) and dropped {len(dropped_indices)} non-text symbol(s)."
        )
    low_conf = sum(
        1 for item in final_items if float(item.get("confidence", 0.0)) < LOW_CONFIDENCE_REVIEW_THRESHOLD
    )
    if low_conf:
        notes.append(
            f"{low_conf} low-confidence text item(s) remain; run PDFCSVEXPORT to review them."
        )
    warnings.extend(notes)

    return {
        "engine": f"hybrid ({local_engine} + gemini:{model})",
        "warning": " ".join(warnings) if warnings else None,
        items_key: final_items,
    }


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        sys.stderr.write("Usage: ocr_worker.py <image.png>\n")
        return 2
    image_path = argv[1]
    if not os.path.isfile(image_path):
        sys.stderr.write(f"Input image not found: {image_path}\n")
        return 2

    preferred = os.environ.get("OCS_OCR_BACKEND", "").strip().lower()
    # Auto mode is strictly local-only so CAD drawings are never sent to cloud
    # APIs unless the user explicitly sets OCS_OCR_BACKEND=gemini or hybrid.
    local_runners = [
        ("rapidocr", try_rapidocr),
        ("paddleocr", try_paddleocr),
        ("tesseract", try_tesseract),
        ("rapidocr-onnxruntime", try_rapidocr_onnxruntime),
    ]
    all_runners = [
        ("rapidocr", try_rapidocr),
        ("paddleocr", try_paddleocr),
        ("tesseract", try_tesseract),
        ("hybrid", try_hybrid),
        ("gemini", try_gemini),
        ("rapidocr-onnxruntime", try_rapidocr_onnxruntime),
    ]
    if preferred:
        matching = [pair for pair in all_runners if pair[0] == preferred]
        if not matching:
            sys.stderr.write(
                f"Unknown OCS_OCR_BACKEND '{preferred}'. "
                f"Use one of: {', '.join(name for name, _ in all_runners)}.\n"
            )
            return 2
        try:
            res = matching[0][1](image_path, explicit=True)
        except Exception as exc:
            sys.stderr.write(f"OCR backend '{preferred}' failed: {exc}\n")
            return 1
        sys.stdout.write(json.dumps(res, ensure_ascii=False))
        sys.stdout.write("\n")
        return 0

    for name, runner in local_runners:
        try:
            res = runner(image_path, explicit=False)
        except Exception as exc:
            sys.stderr.write(f"OCR backend '{name}' error: {exc}\n")
            continue
        if res is not None:
            sys.stdout.write(json.dumps(res, ensure_ascii=False))
            sys.stdout.write("\n")
            return 0

    sys.stderr.write(
        "No local OCR backend available. Install `rapidocr` + `onnxruntime`, `paddleocr`, "
        "or system `tesseract` + `tesseract-ocr-kor` (or explicitly set `OCS_OCR_BACKEND=gemini` "
        "or `hybrid` with `GEMINI_API_KEY` + `google-genai`).\n"
    )
    return 1


if __name__ == "__main__":
    # OpenCADStudio reads UTF-8, but Python on Windows writes the code page of the
    # system (CP949 in Korea) to a pipe.
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    raise SystemExit(main(sys.argv))
