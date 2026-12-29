---
summary: PDFIMPORT가 PDF 페이지의 래스터 이미지를 처리하는 방식을 설정합니다.
type: 정수
saved: 저장 안 함
default: 0(PNG 파일 첨부)
related: PDFIMPORT, PDFIMPORTFILTER, PDFIMPORTMODE, PDFIMPORTLAYERS
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 래스터 이미지를 PNG 파일로 저장해 부착합니다(`IMAGE` 객체). |
| 1 | 단색 위주의 이미지를 색이 있는 `SOLID` 객체로 도면에 직접 포함합니다(이미지당 최대 32,768개). |
| 2 | 스캔된 2D CAD 선 도면을 중심선 벡터(`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`)로 트레이싱합니다. 속이 찬 점과 화살촉은 솔리드 `HATCH`로 보존합니다. |
| 3 | 로고나 채워진 도형을 닫힌 윤곽 폴리라인으로 트레이싱합니다. |

## 참고
- 래스터 이미지 가져오기가 켜져 있을 때(`PDFIMPORTFILTER` 비트 8 해제)만 적용됩니다.
- 순수 Rust, C 비의존 구현(`ocs_raster_trace`)으로 데스크톱과 웹(WASM) 빌드를 모두 지원합니다.
- 값은 현재 세션 동안만 유지됩니다.
