---
summary: Calibrates the scale of selected images, PDF underlays, or traced drawing geometry using two known reference points and a real-world length.
related: RASTERTRACE, SCALE, PDFIMPORT, PDFATTACH
---

## Usage
```text
RASTERCALIBRATE
CALIBRATESCALE
```

1. Select the image, PDF underlay, and/or traced entities to calibrate (if nothing is selected, you are prompted to select objects first).
2. Specify the **first calibration point** on a feature with a known real-world dimension.
3. Specify the **second calibration point** at the opposite end of that feature (a live measurement line and distance are displayed).
4. Enter the **actual real-world length** (supports decimal or arithmetic expressions such as `=3600` or `=1200*3`), or pick a point from the first point.

## Notes
- Scales all selected entities uniformly about the first calibration point by `actual_length / measured_distance` in one single `Undo` step.
- Works on `IMAGE`, `PDF` underlays, `LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`, `SPLINE`, `MTEXT`, and blocks together so underlays and traced geometry remain aligned.
