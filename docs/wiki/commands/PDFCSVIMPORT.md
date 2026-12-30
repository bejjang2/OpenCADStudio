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
| `UPDATE` | Change the entity matching `handle`. Only what the row changed is set. The rest stays, also what has no column, such as the text style, the justification or the linetype. With another `entity_type` (`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`, `SPLINE`, `SOLID`, `HATCH`, `MTEXT`) the entity is replaced. |
| `DELETE` | Remove the entity matching `handle`. |
| `ADD` | Create a new entity (`handle` blank or `NEW`). |

## Notes
- An empty cell of an `UPDATE` row changes nothing. To remove a text, set its row to `DELETE`.
- `SOLID` rows require 3 or 4 points in polygon order (converted back to DXF `1-2-4-3` corner order automatically). `HATCH` rows require at least 3 points for polyline boundaries; updating the outer boundary of a multi-path hatch keeps its inner hole paths intact.
- A single-line `TEXT` is listed as `MTEXT` and stays a `TEXT`. With a line break in it, it becomes an `MTEXT` of the same look.
- Entities on a locked layer are neither changed nor deleted, and the command says how many there are.
- `points` accepts semicolon-separated `x:y` pairs; `LWPOLYLINE` vertices also accept optional arc bulge values (`x:y:bulge`), and a new `SPLINE`, or one that gets another number of points, receives a valid clamped uniform B-spline knot vector.
- Validation is atomic: if any row has an error, the command prints the exact `line N:` error and leaves the drawing unchanged. `KEEP` rows are not checked, and of a `DELETE` row only the `handle` counts.
- A leading apostrophe keeps a spreadsheet from changing a text or a layer name and is not part of it. In the file, `''85` stands for the text `'85`.
- In Excel, keep the file type `CSV UTF-8`. Its other CSV types turn characters outside the Windows code page, such as `—`, into `?`.
- Excel rounds numbers to ten digits. It also cuts `points` of more than 32,759 characters: such a polyline or spline can be kept or deleted in a table saved by Excel, but not updated.
- Hangul text and layer names are automatically normalized to Unicode NFC. A new Hangul text, or one that had no Hangul before and has a font without it, gets a Korean-capable text style (`PDF Korean`).
