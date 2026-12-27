---
summary: 다음 PDF 문자 인식에서 설정을 먼저 열게 합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 0(꺼짐)
related: PDFSHXTEXT, PDFSHXLAYER, PDFSHXBESTFONT
---

## 값
| 값 | 의미 |
|---|---|
| 0 | [`PDFSHXTEXT`](../commands/PDFSHXTEXT.md)가 바로 객체를 선택하도록 요청합니다. |
| 1 | 다음 [`PDFSHXTEXT`](../commands/PDFSHXTEXT.md)가 인식 설정을 먼저 엽니다. |

## 참고
- 이 설정은 한 번만 작동합니다. 설정이 열리면 값이 0으로 돌아갑니다.
- 0, 1, ON 또는 OFF를 입력할 수 있습니다. 값은 숫자로 표시됩니다.
