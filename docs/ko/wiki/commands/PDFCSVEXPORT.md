---
summary: 도면 객체(선택 영역 또는 전체 도면)를 수동 검수·보정용 UTF-8 BOM CSV 테이블로 내보냅니다.
related: PDFCSVIMPORT, PDFIMPORT, RASTERTRACE, SAVEAS
---

## 사용법
```text
PDFCSVEXPORT [output.csv]
```

`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`(선택적 호 bulge `x:y:bulge` 포함), `SPLINE`, `MTEXT` 객체를 핸들, 레이어, 색상, 선가중치, 좌표, 문자 내용 및 자동 검수 노트(`hangul_text`, `short_segment`, `dense_polyline`, `complex_spline`)와 함께 **Excel 호환 UTF-8 BOM CSV**로 저장합니다.

데스크톱에서 파일 경로 없이 `PDFCSVEXPORT`를 실행하면 저장 대화상자가 열립니다. Excel, LibreOffice Calc 또는 텍스트 편집기에서 항목을 검토·수정한 뒤 [`PDFCSVIMPORT`](PDFCSVIMPORT.md)를 실행하면 **단일 `Undo` 단계**로 원자적(atomic) 반영됩니다.

## 참고
- Excel에서 열고 저장해도 값이 망가지지 않도록 핸들은 `0x1E5` 형식으로 기록합니다(그냥 `1E5`로 쓰면 Excel이 숫자로 변환함).
- Excel이 숫자·날짜·수식으로 바꿀 수 있는 문자나 레이어 이름 앞에는 작은따옴표(`'`)를 붙입니다(예: `'3-1`, `'(5)`, `'007`, `'- see detail`). 앞의 작은따옴표는 실제 문자에 포함되지 않습니다.
