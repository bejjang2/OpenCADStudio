---
summary: 도면을 열 때 그 도면의 시트 세트를 찾아서 열지 여부를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 1(켜짐)
related: SSMAUTOOPEN, SSFOUND, SHEETSET
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 시트 세트를 찾지 않습니다. |
| 1 | 시트 세트의 시트인 도면을 열면 시트 세트도 찾아서 엽니다. |

## 참고
- 시트 세트 파일은 저장된 경로에서 찾고, 그다음 도면 옆에서 찾습니다. 결과는 [`SSFOUND`](SSFOUND.md)에 있습니다.
- 시트 세트 관리자를 동시에 표시할지는 [`SSMAUTOOPEN`](SSMAUTOOPEN.md)에서 설정합니다.
