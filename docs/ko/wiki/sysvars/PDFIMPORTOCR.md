---
summary: 래스터 트레이싱 전에 선택적 한글/영문 OCR을 실행해 문자 영역을 마스킹하고 편집 가능한 MTEXT로 복원할지 설정합니다.
type: 정수
saved: 저장 안 함
default: 0(꺼짐)
related: PDFIMPORT, PDFIMPORTRASTERMODE, PDFIMPORTTRACESPLIT, RASTERTRACE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 래스터 트레이싱 중 외부 OCR을 실행하지 않습니다. |
| 1 | 외부 프로세스 한글/영문 OCR(`OCS_OCR_COMMAND` — 예: `plugins/opencad-ocr/ocr_worker.py` 또는 시스템 `tesseract -l kor+eng`)을 실행해 검출된 문자 박스를 트레이싱 전에 마스킹하고, 완성형(Unicode NFC) `MTEXT`를 `PDF_Text` / `RASTER_Text`(한글은 `PDF Korean` 스타일)에 배치합니다. |

## 참고
- 외부 프로세스로 분리되어 있어 코어 바이너리와 웹(WASM) 번들에 대용량 OCR 모델이 포함되지 않습니다.
- 보안 기본값: `OCS_OCR_BACKEND`를 지정하지 않으면 로컬 엔진(`rapidocr` → `paddleocr` → `tesseract`)만 사용하며, 도면 이미지를 외부 API로 자동 전송하지 않습니다. 클라우드 보정이 필요하면 `OCS_OCR_BACKEND=hybrid` 또는 `OCS_OCR_BACKEND=gemini`를 명시적으로 지정하세요(`store=False` 적용).
- 호스트에 OCR 백엔드가 설치되어 있지 않아도 트레이싱은 정상 완료되며 안내 메시지를 출력합니다.
- 값은 현재 세션 동안만 유지됩니다.
