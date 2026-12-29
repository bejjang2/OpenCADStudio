---
summary: Vectorizes attached IMAGE or PDF underlay objects directly into editable CAD lines, arcs, circles, polylines, and optional OCR MTEXT.
related: PDFIMPORT, RASTERCALIBRATE, PDFIMPORTRASTERMODE, PDFIMPORTTRACESPLIT, PDFIMPORTOCR
---

## Usage
```text
RASTERTRACE [CENTERLINE | OUTLINE] [SPLIT | NOSPLIT] [OCR | NOOCR]
```

Select one or more attached `IMAGE` (`IMAGEATTACH`) or PDF underlay (`PDFATTACH`) entities and run `RASTERTRACE` (if nothing is selected and the drawing contains a single image/PDF underlay in model space, it is traced automatically).

## Options
| Option | What it does |
|---|---|
| `CENTERLINE` | Extract 1-pixel centerlines with estimated stroke widths for scanned 2D CAD line drawings (default). Filled dots and arrowheads become solid hatches. |
| `OUTLINE` | Extract closed contour polylines for logos and filled shapes. |
| `SPLIT` / `NOSPLIT` | Separate thick structural lines (`*_Thick`) from thin dimension/hatch lines (`*_Thin`) using a length-weighted stroke-width histogram. |
| `OCR` / `NOOCR` | Run optional Korean/English out-of-process OCR (`plugins/opencad-ocr` or `tesseract -l kor+eng`), mask text regions before tracing, and emit Unicode NFC `MTEXT` entities on `RASTER_Text` / `PDF_Text` using `PDF Korean` style for Hangul. |

## Notes
- An image of more than 25 million pixels (A3 at 400 dpi and up) is traced at a half, a third ... of its resolution and placed at its own size.
- All created layers, text styles, vector entities, and OCR `MTEXT` entities are added in one single `Undo` step.
- After tracing a scanned drawing, use [`RASTERCALIBRATE`](RASTERCALIBRATE-Command) to calibrate its true scale from two known reference points.
