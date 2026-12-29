#!/usr/bin/env python3
"""Out-of-process Korean/English OCR worker for OpenCADStudio.

Protocol (`OCS_OCR_COMMAND="python3 plugins/opencad-ocr/ocr_worker.py"`):
  argv[1]: Path to an RGBA/RGB PNG exported by OpenCADStudio.
  stdout:  UTF-8 JSON payload:
           {
             "engine": "...",
             "warning": null | "...",
             "words": [
               {"text": "...", "x": 10, "y": 20, "width": 80, "height": 18, "confidence": 95.0}
             ]
           }

Backends tried in order:
  1. rapidocr_onnxruntime (fast, lightweight ONNX PaddleOCR models supporting Korean/English)
  2. paddleocr (PP-OCR with lang="korean")
  3. tesseract CLI (`tesseract <png> stdout -l kor+eng --psm 11 tsv`, falling back to `eng`)

All recognized text is normalized to Unicode NFC so Korean Hangul never splits
into decomposed Jamo (NFD).
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import unicodedata
from typing import Any


def nfc(text: str) -> str:
    return unicodedata.normalize("NFC", text.strip())


def try_rapidocr(image_path: str) -> dict[str, Any] | None:
    try:
        from rapidocr_onnxruntime import RapidOCR  # type: ignore
    except ImportError:
        return None

    ocr = RapidOCR()
    result, _ = ocr(image_path)
    lines: list[dict[str, Any]] = []
    if result:
        for box, text, score in result:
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
    return {"engine": "rapidocr-onnxruntime", "warning": None, "lines": lines}


def try_paddleocr(image_path: str) -> dict[str, Any] | None:
    try:
        from paddleocr import PaddleOCR  # type: ignore
    except ImportError:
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


def try_tesseract(image_path: str) -> dict[str, Any] | None:
    exe = shutil.which("tesseract")
    if not exe:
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


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        sys.stderr.write("Usage: ocr_worker.py <image.png>\n")
        return 2
    image_path = argv[1]
    if not os.path.isfile(image_path):
        sys.stderr.write(f"Input image not found: {image_path}\n")
        return 2

    preferred = os.environ.get("OCS_OCR_BACKEND", "").strip().lower()
    runners = [
        ("rapidocr", try_rapidocr),
        ("paddleocr", try_paddleocr),
        ("tesseract", try_tesseract),
    ]
    if preferred:
        runners.sort(key=lambda pair: 0 if pair[0] == preferred else 1)

    for _name, runner in runners:
        res = runner(image_path)
        if res is not None:
            sys.stdout.write(json.dumps(res, ensure_ascii=False))
            sys.stdout.write("\n")
            return 0

    sys.stderr.write(
        "No OCR backend available. Install `rapidocr-onnxruntime`, `paddleocr`, "
        "or system `tesseract` + `tesseract-ocr-kor`.\n"
    )
    return 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
