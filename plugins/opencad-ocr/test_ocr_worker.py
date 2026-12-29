#!/usr/bin/env python3
"""Unit tests for plugins/opencad-ocr/ocr_worker.py (stdlib only, no live API calls)."""

from __future__ import annotations

import contextlib
import io
import json
import os
import struct
import subprocess
import sys
import tempfile
import types
import unittest
import zlib
from unittest import mock

sys.path.insert(0, os.path.dirname(__file__))
import ocr_worker  # noqa: E402


def write_minimal_png(path: str, width: int, height: int) -> None:
    def chunk(kind: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(kind + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    raw = b"".join(b"\x00" + b"\xff\xff\xff\xff" * width for _ in range(height))
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


class TestGeminiOcrWorker(unittest.TestCase):
    def test_read_png_dimensions(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "sample.png")
            write_minimal_png(p, 1000, 500)
            self.assertEqual(ocr_worker.read_png_dimensions(p), (1000, 500))

    def test_parse_gemini_json_normalizes_hangul_symbols_and_clamps_boxes(self) -> None:
        raw = """```json
        [
          {"text": "1\\u110e\\u1173\\u11bc \\ud3c9\\uba74\\ub3c4 Ø150 ±0.5", "ymin": 100, "xmin": 200, "ymax": 200, "xmax": 600, "confidence": 96},
          {"text": "거실 32.5m²", "box_2d": [500, 700, 400, 1200], "confidence": 65},
          {"text": "empty", "ymin": 10, "xmin": 10, "ymax": 10, "xmax": 50, "confidence": 90}
        ]
        ```"""
        lines = ocr_worker.parse_gemini_json(raw, 1000, 500)
        self.assertEqual(len(lines), 2)
        self.assertEqual(lines[0]["text"], "1층 평면도 Ø150 ±0.5")
        self.assertEqual((lines[0]["x"], lines[0]["y"], lines[0]["width"], lines[0]["height"]), (200, 50, 400, 50))
        self.assertEqual(lines[0]["confidence"], 96.0)

        # Inverted y and out-of-range x (1200 -> 1000) are safely normalized.
        self.assertEqual(lines[1]["text"], "거실 32.5m²")
        self.assertEqual((lines[1]["x"], lines[1]["y"], lines[1]["width"], lines[1]["height"]), (700, 200, 300, 50))
        self.assertEqual(lines[1]["confidence"], 65.0)

    def test_try_gemini_uses_interactions_api_with_store_false(self) -> None:
        captured: dict[str, object] = {}

        class FakeInteraction:
            output_text = json.dumps(
                [
                    {"text": "주출입구", "ymin": 100, "xmin": 100, "ymax": 200, "xmax": 300, "confidence": 92},
                    {"text": "FL±0", "ymin": 300, "xmin": 400, "ymax": 360, "xmax": 520, "confidence": 60},
                ],
                ensure_ascii=False,
            )

        class FakeInteractions:
            def create(self, **kwargs):
                captured.update(kwargs)
                return FakeInteraction()

        class FakeClient:
            def __init__(self, api_key: str) -> None:
                captured["api_key"] = api_key
                self.interactions = FakeInteractions()

        fake_genai = types.ModuleType("google.genai")
        fake_genai.Client = FakeClient  # type: ignore[attr-defined]
        fake_google = types.ModuleType("google")
        fake_google.genai = fake_genai  # type: ignore[attr-defined]

        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "plan.png")
            write_minimal_png(p, 800, 400)
            env = {
                "GEMINI_API_KEY": "test-dummy-key",
                "OCS_OCR_GEMINI_MODEL": "gemini-helium",
            }
            with mock.patch.dict(os.environ, env, clear=False):
                with mock.patch.dict(sys.modules, {"google": fake_google, "google.genai": fake_genai}):
                    res = ocr_worker.try_gemini(p, explicit=True)

        self.assertIsNotNone(res)
        assert res is not None
        self.assertEqual(res["engine"], "gemini (gemini-helium)")
        self.assertIsNotNone(res["warning"])
        self.assertIn("1 low-confidence", res["warning"])
        self.assertEqual(captured["model"], "gemini-helium")
        self.assertIs(captured["store"], False)
        self.assertEqual(captured["api_key"], "test-dummy-key")
        self.assertEqual(len(res["lines"]), 2)
        self.assertEqual(res["lines"][0]["text"], "주출입구")
        self.assertEqual((res["lines"][0]["x"], res["lines"][0]["y"], res["lines"][0]["width"], res["lines"][0]["height"]), (80, 40, 160, 40))

    def test_try_gemini_missing_key_explicit_vs_auto(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "plan.png")
            write_minimal_png(p, 100, 100)
            with mock.patch.dict(os.environ, {}, clear=True):
                self.assertIsNone(ocr_worker.try_gemini(p, explicit=False))
                with self.assertRaises(RuntimeError):
                    ocr_worker.try_gemini(p, explicit=True)


def without(*names: str):
    """Make importing these modules fail, as if they were not installed."""
    return mock.patch.dict(sys.modules, dict.fromkeys(names))


class TestRapidOcr(unittest.TestCase):
    BOX = [[10, 20], [60, 22], [60, 41], [10, 39]]

    def fake_rapidocr(self, params: dict[str, object], boxes, txts, scores) -> types.ModuleType:
        class RapidOCR:
            def __init__(self, params: dict[str, object]) -> None:
                given.update(params)

            def __call__(self, image_path: str) -> types.SimpleNamespace:
                return types.SimpleNamespace(boxes=boxes, txts=txts, scores=scores)

        given = params
        module = types.ModuleType("rapidocr")
        module.RapidOCR = RapidOCR  # type: ignore[attr-defined]
        module.LangRec = types.SimpleNamespace(KOREAN="korean")  # type: ignore[attr-defined]
        module.OCRVersion = types.SimpleNamespace(PPOCRV5="PP-OCRv5")  # type: ignore[attr-defined]
        module.ModelType = types.SimpleNamespace(MOBILE="mobile")  # type: ignore[attr-defined]
        return module

    def test_rapidocr_reads_with_the_korean_model(self) -> None:
        params: dict[str, object] = {}
        fake = self.fake_rapidocr(params, [self.BOX], ["연동도표"], [0.98])
        with mock.patch.dict(sys.modules, {"rapidocr": fake}):
            res = ocr_worker.try_rapidocr("plan.png", explicit=True)
        assert res is not None
        self.assertIsNone(res["warning"])
        self.assertEqual(
            res["lines"],
            [{"text": "연동도표", "x": 10, "y": 20, "width": 50, "height": 21, "confidence": 98.0}],
        )
        self.assertEqual(params["Rec.lang_type"], "korean")
        # Small Hangul was taken for upside-down text, and lost when the page was shrunk.
        self.assertIs(params["Global.use_cls"], False)
        self.assertGreaterEqual(params["Global.max_side_len"], 4961)

    def test_rapidocr_that_finds_nothing_gives_no_lines(self) -> None:
        with mock.patch.dict(sys.modules, {"rapidocr": self.fake_rapidocr({}, None, None, None)}):
            res = ocr_worker.try_rapidocr("plan.png", explicit=True)
        assert res is not None
        self.assertEqual(res["lines"], [])

    def test_the_older_package_is_the_last_choice_and_says_it_reads_no_hangul(self) -> None:
        old = types.ModuleType("rapidocr_onnxruntime")
        old.RapidOCR = lambda: lambda path: ([(self.BOX, "W.D=550mm", 0.9)], None)  # type: ignore[attr-defined]
        tesseract = {"engine": "tesseract (kor+eng)", "warning": None, "words": []}
        with tempfile.TemporaryDirectory() as d, mock.patch.dict(os.environ, {}, clear=True), \
                without("rapidocr", "paddleocr"), mock.patch.dict(sys.modules, {"rapidocr_onnxruntime": old}):
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 20, 10)
            with self.assertRaisesRegex(RuntimeError, "pip install rapidocr onnxruntime"):
                ocr_worker.try_rapidocr(image, explicit=True)
            results = []
            for found in (tesseract, None):
                out = io.StringIO()
                with mock.patch.object(ocr_worker, "try_tesseract", return_value=found), contextlib.redirect_stdout(out):
                    self.assertEqual(ocr_worker.main(["ocr_worker.py", image]), 0)
                results.append(json.loads(out.getvalue()))
        self.assertEqual(results[0], tesseract)
        self.assertEqual(results[1]["lines"][0]["text"], "W.D=550mm")
        self.assertIn("Hangul", results[1]["warning"])


class TestStandardOutput(unittest.TestCase):
    def test_hangul_is_written_as_utf8_on_korean_windows(self) -> None:
        # Python on Korean Windows writes to a pipe in CP949, which OpenCADStudio
        # cannot read, and which has no letter for "é".
        fake = "class RapidOCR:\n    def __call__(self, path):\n        return [([[1, 1], [9, 1], [9, 5], [1, 5]], '연동도표 é', 0.9)], None\n"
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "rapidocr_onnxruntime.py"), "w", encoding="utf-8") as f:
                f.write(fake)
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 20, 10)
            env = {k: v for k, v in os.environ.items() if k not in ("PYTHONUTF8", "GEMINI_API_KEY", "GOOGLE_API_KEY")}
            env |= {"PYTHONIOENCODING": "cp949", "PYTHONPATH": d, "OCS_OCR_BACKEND": "rapidocr-onnxruntime"}
            done = subprocess.run([sys.executable, ocr_worker.__file__, image], env=env, capture_output=True, check=False)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(json.loads(done.stdout.decode("utf-8"))["lines"][0]["text"], "연동도표 é")


class TestLocalFirstAndHybridOcr(unittest.TestCase):
    def test_auto_mode_never_calls_gemini_even_with_api_key(self) -> None:
        local = {
            "engine": "rapidocr (korean)",
            "warning": None,
            "lines": [{"text": "거실", "x": 10, "y": 10, "width": 40, "height": 20, "confidence": 96.0}],
        }
        with tempfile.TemporaryDirectory() as d:
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 100, 80)
            out = io.StringIO()
            with mock.patch.dict(os.environ, {"GEMINI_API_KEY": "dummy-key"}, clear=True), \
                    mock.patch.object(ocr_worker, "try_gemini", side_effect=AssertionError("gemini must not auto-run")), \
                    mock.patch.object(ocr_worker, "try_rapidocr", return_value=local), \
                    contextlib.redirect_stdout(out):
                self.assertEqual(ocr_worker.main(["ocr_worker.py", image]), 0)
        parsed = json.loads(out.getvalue())
        self.assertEqual(parsed["engine"], "rapidocr (korean)")
        self.assertEqual(parsed["lines"][0]["text"], "거실")

    def test_hybrid_keeps_local_boxes_refines_low_conf_and_drops_symbol_noise(self) -> None:
        local = {
            "engine": "rapidocr (korean)",
            "warning": None,
            "lines": [
                {"text": "거실", "x": 10, "y": 10, "width": 40, "height": 20, "confidence": 97.0},
                {"text": "평\u1106\u1167\u11ab", "x": 10, "y": 40, "width": 60, "height": 22, "confidence": 61.0},
                {"text": "O", "x": 80, "y": 40, "width": 18, "height": 18, "confidence": 55.0},
                {"text": "φ150", "x": 100, "y": 10, "width": 50, "height": 20, "confidence": 92.0},
            ],
        }
        captured: dict[str, object] = {}

        class FakeInteraction:
            output_text = json.dumps(
                [
                    {"id": 1, "text": "평면도", "confidence": 95},
                    {"id": 2, "text": "", "confidence": 98},
                    {"id": 3, "text": "Ø150", "confidence": 94},
                ],
                ensure_ascii=False,
            )

        class FakeInteractions:
            def create(self, **kwargs):
                captured.update(kwargs)
                return FakeInteraction()

        class FakeClient:
            def __init__(self, api_key: str) -> None:
                captured["api_key"] = api_key
                self.interactions = FakeInteractions()

        fake_genai = types.ModuleType("google.genai")
        fake_genai.Client = FakeClient  # type: ignore[attr-defined]
        fake_google = types.ModuleType("google")
        fake_google.genai = fake_genai  # type: ignore[attr-defined]

        with tempfile.TemporaryDirectory() as d:
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 200, 100)
            env = {
                "GEMINI_API_KEY": "test-dummy-key",
                "OCS_OCR_GEMINI_MODEL": "gemini-helium",
                "OCS_OCR_HYBRID_THRESHOLD": "80",
            }
            with mock.patch.dict(os.environ, env, clear=True), \
                    mock.patch.dict(sys.modules, {"google": fake_google, "google.genai": fake_genai}), \
                    mock.patch.object(ocr_worker, "try_rapidocr", return_value=local):
                res = ocr_worker.try_hybrid(image, explicit=True)

        assert res is not None
        self.assertEqual(res["engine"], "hybrid (rapidocr (korean) + gemini:gemini-helium)")
        self.assertEqual(captured["model"], "gemini-helium")
        self.assertIs(captured["store"], False)
        # Sent only 3 crops (id 1, 2, 3), NOT high-confidence "거실".
        crop_inputs = [x for x in captured["input"] if x.get("type") == "image"]  # type: ignore[index]
        self.assertEqual(len(crop_inputs), 3)
        self.assertEqual(len(res["lines"]), 3)
        self.assertEqual(res["lines"][0]["text"], "거실")
        self.assertEqual((res["lines"][1]["text"], res["lines"][1]["x"], res["lines"][1]["y"], res["lines"][1]["width"], res["lines"][1]["height"]), ("평면도", 10, 40, 60, 22))
        self.assertEqual((res["lines"][2]["text"], res["lines"][2]["x"], res["lines"][2]["y"]), ("Ø150", 100, 10))
        self.assertIn("dropped 1", res["warning"])

    def test_hybrid_skips_gemini_when_all_items_high_confidence(self) -> None:
        local = {
            "engine": "rapidocr (korean)",
            "warning": None,
            "lines": [{"text": "주방", "x": 10, "y": 10, "width": 40, "height": 20, "confidence": 96.0}],
        }
        with tempfile.TemporaryDirectory() as d:
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 100, 80)
            with mock.patch.dict(os.environ, {}, clear=True), \
                    mock.patch.object(ocr_worker, "try_rapidocr", return_value=local):
                res = ocr_worker.try_hybrid(image, explicit=True)
        assert res is not None
        self.assertEqual(res["engine"], "hybrid (rapidocr (korean))")
        self.assertIsNone(res["warning"])
        self.assertEqual(len(res["lines"]), 1)

    def test_hybrid_falls_back_cleanly_without_api_key(self) -> None:
        local = {
            "engine": "rapidocr (korean)",
            "warning": None,
            "lines": [{"text": "복도", "x": 10, "y": 10, "width": 40, "height": 20, "confidence": 55.0}],
        }
        with tempfile.TemporaryDirectory() as d:
            image = os.path.join(d, "plan.png")
            write_minimal_png(image, 100, 80)
            with mock.patch.dict(os.environ, {}, clear=True), \
                    mock.patch.object(ocr_worker, "try_rapidocr", return_value=local):
                res = ocr_worker.try_hybrid(image, explicit=True)
        assert res is not None
        self.assertEqual(res["engine"], "hybrid (rapidocr (korean), local-only)")
        self.assertIn("PDFCSVEXPORT", res["warning"])


if __name__ == "__main__":
    unittest.main()
