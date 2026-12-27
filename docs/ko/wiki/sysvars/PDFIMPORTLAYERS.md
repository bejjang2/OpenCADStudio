---
summary: PDFIMPORT가 가져온 객체를 배치할 레이어를 설정합니다.
type: 정수
saved: 저장 안 함
default: 0(PDF 레이어)
related: PDFIMPORT, PDFIMPORTMODE, PDFIMPORTFILTER
---

## 값
| 값 | 의미 |
|---|---|
| 0 | PDF 자체의 레이어이며, 이름은 `PDF_` 뒤에 레이어 이름을 붙인 것입니다. 레이어에 속하지 않은 내용은 객체 종류별 레이어로 갑니다. |
| 1 | 객체 종류별로 레이어를 하나씩 사용합니다: 형상, 솔리드 채우기, 문자, 이미지. |
| 2 | 현재 레이어입니다. |

## 참고
- [`PDFIMPORT`](../commands/PDFIMPORT.md)의 PDF 가져오기 설정 대화상자도 같은 옵션을 설정합니다.
- 값은 현재 세션 동안만 유지됩니다.
