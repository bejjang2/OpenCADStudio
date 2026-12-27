---
summary: 사용자가 정한 정수를 USERI1~USERI5의 다섯 개 레지스터에 저장합니다.
type: 정수
saved: 도면
default: 0
related: USERR, FIELD, QUICKCALC
---

각 레지스터에는 -32768에서 32767 사이의 정수를 넣을 수 있습니다.

## 참고
- 값을 읽거나 변경하려면 `USERI1`처럼 레지스터 이름을 입력하거나 [`SETVAR`](../commands/SETVAR.md)를 사용합니다.
- `USERI`를 입력한 다음 레지스터 번호(1~5)와 값을 차례로 입력합니다. 또는 `USERI 1 42`처럼 한 줄로 입력합니다.
- 필드와 [`QUICKCALC`](../commands/QUICKCALC.md)에서 레지스터(USERI1~USERI5)를 읽을 수 있습니다.
- `USERS1`~`USERS5`는 같은 방식으로 텍스트를 보관합니다. 텍스트는 열려 있는 도면에만 유지되고 저장되지 않습니다.
- Open CAD Studio 자체는 이 값을 사용하지 않습니다.
