#!/usr/bin/env python3
"""Unit tests for plugins/opencad-ocr/ocr_worker.py (stdlib only, no live API calls)."""

from __future__ import annotations

import json
import os
import struct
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


if __name__ == "__main__":
    unittest.main()
