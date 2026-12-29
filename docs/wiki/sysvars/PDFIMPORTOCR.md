---
summary: Controls whether raster tracing runs optional Korean/English OCR before vectorizing to mask text regions and restore editable MTEXT.
type: Integer
saved: Not saved
default: 0 (off)
related: PDFIMPORT, PDFIMPORTRASTERMODE, PDFIMPORTTRACESPLIT, RASTERTRACE
---

## Values
| Value | Meaning |
|---|---|
| 0 | Do not run external OCR during raster tracing. |
| 1 | Run out-of-process Korean/English OCR (`OCS_OCR_COMMAND` plugin worker such as `plugins/opencad-ocr/ocr_worker.py` supporting Gemini Vision `gemini-helium`, RapidOCR, PaddleOCR, or system `tesseract -l kor+eng`), mask detected text bounding boxes before vector tracing, and place Unicode NFC `MTEXT` entities on `PDF_Text` / `RASTER_Text` (with `PDF Korean` style for Hangul). |

## Notes
- Out-of-process OCR keeps the core binary and WASM web bundle free of large OCR models.
- If no OCR backend is installed on the host machine, tracing still completes normally and prints an informational notice.
- The value lasts for the current session only.
