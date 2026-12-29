---
summary: Sets how PDFIMPORT handles raster images in a PDF page.
type: Integer
saved: Not saved
default: 0 (attach PNG files)
related: PDFIMPORT, PDFIMPORTFILTER, PDFIMPORTMODE, PDFIMPORTLAYERS
---

## Values
| Value | Meaning |
|---|---|
| 0 | Attach raster images as PNG files (`IMAGE` entities). |
| 1 | Embed flat-color images directly as colored `SOLID` entities (max 32,768 per image). |
| 2 | Trace scanned 2D CAD line drawings into centerline vectors (`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`), with filled dots and arrowheads as solid `HATCH`. |
| 3 | Trace logos and filled shapes into closed outline polylines. |

## Notes
- Only applies when raster image import is enabled (`PDFIMPORTFILTER` bit 8 is cleared).
- Pure-Rust, C-free implementation (`ocs_raster_trace`) supporting both desktop and web builds.
- The value lasts for the current session only.
