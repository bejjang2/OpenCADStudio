---
summary: Controls whether raster tracing splits output into thick and thin CAD layers based on stroke width.
type: Integer
saved: Not saved
default: 0 (single geometry layer)
related: PDFIMPORT, PDFIMPORTRASTERMODE, PDFIMPORTOCR, RASTERTRACE
---

## Values
| Value | Meaning |
|---|---|
| 0 | Place all traced geometry on one layer (`PDF_Geometry` / `RASTER_Geometry`). |
| 1 | Classify stroke widths with a length-weighted Otsu split and separate heavy lines (`*_Thick`) from fine lines (`*_Thin`). Drawings with uniform stroke widths stay on the standard layer. |

## Notes
- Applies when tracing raster images in [`PDFIMPORT`](PDFIMPORT-Command) (`PDFIMPORTRASTERMODE` = `2` or `3`) and as the default for [`RASTERTRACE`](RASTERTRACE-Command).
- The value lasts for the current session only.
