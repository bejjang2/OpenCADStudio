---
summary: 래스터 트레이싱 결과를 선폭 기준으로 굵은/가는 CAD 레이어로 자동 분리할지 설정합니다.
type: 정수
saved: 저장 안 함
default: 0(단일 형상 레이어)
related: PDFIMPORT, PDFIMPORTRASTERMODE, PDFIMPORTOCR, RASTERTRACE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 트레이싱된 모든 형상을 하나의 레이어(`PDF_Geometry` / `RASTER_Geometry`)에 배치합니다. |
| 1 | 길이 가중 Otsu 임계치로 선폭을 분류해 굵은 선(`*_Thick`)과 가는 선(`*_Thin`)을 분리합니다. 선폭이 균일한 도면은 기본 레이어를 유지합니다. |

## 참고
- [`PDFIMPORT`](../commands/PDFIMPORT.md)(`PDFIMPORTRASTERMODE` = `2` 또는 `3`)와 [`RASTERTRACE`](../commands/RASTERTRACE.md)의 기본 동작에 적용됩니다.
- 값은 현재 세션 동안만 유지됩니다.
