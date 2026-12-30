---
summary: Imports a CSV review/override table to keep, update, delete, or add CAD entities atomically in one undo step.
related: PDFCSVEXPORT, PDFIMPORT, SAVEAS
---

## Usage
```text
PDFCSVIMPORT [overrides.csv]
```

Run without a path on desktop to pick the CSV file from a file dialog. Reads a CSV produced by [`PDFCSVEXPORT`](PDFCSVEXPORT-Command) (supports **UTF-8 with/without BOM** and **CP949/EUC-KR** saved from Korean Excel).

## Actions
| `action` | Behavior |
|---|---|
| `KEEP` | Leave the entity unchanged. |
| `UPDATE` | Replace the entity matching `handle` with the specified `entity_type` (`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`, `SPLINE`, `MTEXT`). |
| `DELETE` | Remove the entity matching `handle`. |
| `ADD` | Create a new entity (`handle` blank or `NEW`). |

## Notes
- `points` accepts semicolon-separated `x:y` pairs; `LWPOLYLINE` vertices also accept optional arc bulge values (`x:y:bulge`), and `SPLINE` rows automatically generate a valid clamped uniform B-spline knot vector.
- Validation is atomic: if any row has an error, the command prints the exact `line N:` error and leaves the drawing unchanged. `KEEP` rows are not checked, and of a `DELETE` row only the `handle` counts.
- A leading apostrophe keeps a spreadsheet from changing a text or a layer name and is not part of it. In the file, `''85` stands for the text `'85`.
- In Excel, keep the file type `CSV UTF-8`. Its other CSV types turn characters outside the Windows code page, such as `—`, into `?`.
- Excel rounds numbers to ten digits. It also cuts `points` of more than 32,759 characters: such a polyline or spline can be kept or deleted in a table saved by Excel, but not updated.
- Hangul text and layer names are automatically normalized to Unicode NFC, and Hangul `MTEXT` rows receive a Korean-capable text style (`PDF Korean`).
