---
summary: DIMTAD가 0일 때 문자가 치수선 위나 아래로 떨어지는 거리를 설정합니다.
type: 실수
saved: 도면(치수 스타일)
default: 현재 치수 스타일의 값
related: DIMSTYLE, DIMOVERRIDE
---

## 참고
- `DIMTVP` 뒤에 값을 입력하거나 [`SETVAR`](../commands/SETVAR.md)로 설정하면 이후에 그리는 치수에 대해 현재 치수 스타일을 재지정합니다. 다른 치수 스타일이 현재 스타일이 되면 재지정은 해제됩니다.
- 값 없이 `DIMTVP`만 입력하면 현재 적용되는 값을 확인하고 새 값을 입력할 수 있습니다.
- [`DIMSTYLE`](../commands/DIMSTYLE.md)은 스타일 자체를 변경하고, [`DIMOVERRIDE`](../commands/DIMOVERRIDE.md)는 이미 그린 치수를 변경합니다.
