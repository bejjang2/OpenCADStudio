---
summary: PDFIMPORT에서 제외할 PDF 내용의 종류를 설정합니다. 종류마다 비트 하나를 사용합니다.
type: 정수(비트 코드)
saved: 저장 안 함
default: 8(래스터 이미지 제외)
related: PDFIMPORT, PDFIMPORTMODE, PDFIMPORTLAYERS, PDFIMPORTIMAGEPATH
---

## 값
제외할 종류의 값을 더합니다.

| 값 | 의미 |
|---|---|
| 0 | 모두 가져옵니다. |
| 1 | 벡터 형상을 제외합니다. |
| 2 | 문자를 제외합니다. |
| 4 | 솔리드 채우기를 제외합니다. |
| 8 | 래스터 이미지를 제외합니다. |

## 참고
- [`PDFIMPORT`](../commands/PDFIMPORT.md)의 PDF 가져오기 설정 대화상자도 같은 옵션을 설정합니다.
- 0~15의 정수를 사용할 수 있습니다. 값은 현재 세션 동안만 유지됩니다.
