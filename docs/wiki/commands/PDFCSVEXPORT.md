---
summary: Exports drawing entities (selection or whole drawing) to a UTF-8 BOM CSV review table for manual CAD correction.
related: PDFCSVIMPORT, PDFIMPORT, SAVEAS
---

## Usage
```text
PDFCSVEXPORT [output.csv]
```

Writes an Excel-compatible UTF-8 BOM CSV containing `LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE` (including optional arc bulges as `x:y:bulge`), `SPLINE`, `SOLID`, `HATCH`, and `MTEXT` entities with their handles, layers, colors, lineweights, coordinates, text, and automatic review notes (such as `hangul_text`, `short_segment`, `dense_polyline`, `complex_spline`, `solid_fill`, `solid_hatch`, or `complex_hatch`).

Run `PDFCSVEXPORT` without a path on desktop to choose the output file with a save dialog. Edit the file in Excel, LibreOffice Calc, or any editor, then run [`PDFCSVIMPORT`](PDFCSVIMPORT-Command) to apply your changes atomically in one undo step.

## Notes
- The table can be opened and saved in Excel. A handle is written as `0x1E5`, because Excel would read a bare `1E5` as a number.
- A text or layer name that Excel would turn into a number, a date or a formula starts with an apostrophe: `'3-1`, `'(5)`, `'007`, `'- see detail`. The apostrophe is not part of the text.
- `SOLID` corners are exported in natural polygon order (3 points for triangles, 4 for quads) and converted back to DXF corner order on import. `HATCH` rows export the pattern name in `text` (`SOLID` for solid fills) and the primary boundary loop in `points`.
