---
summary: 부착된 IMAGE 또는 PDF 언더레이 객체를 편집 가능한 CAD 선, 호, 원, 폴리라인 및 선택적 OCR MTEXT로 직접 벡터화합니다.
related: PDFIMPORT, RASTERCALIBRATE, PDFIMPORTRASTERMODE, PDFIMPORTTRACESPLIT, PDFIMPORTOCR
---

## 사용법
```text
RASTERTRACE [CENTERLINE | OUTLINE] [SPLIT | NOSPLIT] [OCR | NOOCR]
```

부착된 `IMAGE`(`IMAGEATTACH`) 또는 PDF 언더레이(`PDFATTACH`) 객체를 하나 이상 선택한 뒤 `RASTERTRACE`를 실행합니다(선택된 객체가 없고 모델 공간에 이미지나 PDF 언더레이가 정확히 하나만 있으면 자동으로 대상이 됩니다).

## 옵션
| 옵션 | 기능 |
|---|---|
| `CENTERLINE` | 스캔된 2D CAD 선 도면용으로 1픽셀 중심선과 추정 선 두께를 추출합니다(기본값). 속이 찬 점과 화살촉은 솔리드 해치로 보존합니다. |
| `OUTLINE` | 로고나 채워진 도형용으로 닫힌 윤곽 폴리라인을 추출합니다. |
| `SPLIT` / `NOSPLIT` | 길이 가중 선폭 히스토그램으로 굵은 구조선(`*_Thick`)과 가는 치수·보조선(`*_Thin`)을 자동 분리합니다. |
| `OCR` / `NOOCR` | 선택적 한글/영문 외부 프로세스 OCR(`plugins/opencad-ocr` 또는 `tesseract -l kor+eng`)을 실행해 트레이싱 전에 문자 영역을 마스킹하고, 완성형(Unicode NFC) `MTEXT`를 `RASTER_Text` / `PDF_Text`(`PDF Korean` 스타일) 레이어에 배치합니다. |

## 참고
- 2,500만 픽셀을 넘는 큰 이미지(A3 400 dpi 이상)는 절반·3분의 1 등의 축소 해상도로 트레이싱한 뒤 원래 크기로 되돌려 배치합니다.
- 생성된 레이어, 문자 스타일, 벡터 객체 및 OCR `MTEXT`는 **단일 `Undo` 단계**로 반영됩니다.
- OCR 결과 중 신뢰도가 낮은 항목(`75%` 미만)이 있거나 기호 오탐지가 의심되면 [`PDFCSVEXPORT`](PDFCSVEXPORT.md)로 내보내 검토·수정할 수 있습니다.
- 스캔 도면 트레이싱 후에는 [`RASTERCALIBRATE`](RASTERCALIBRATE.md)로 두 기준점과 실제 길이를 지정해 정확한 축척으로 보정하세요.
