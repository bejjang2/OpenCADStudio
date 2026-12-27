---
summary: 꺾기 반지름 치수에서 꺾기의 각도를 설정합니다.
type: 실수
saved: 도면(치수 스타일)
default: 현재 치수 스타일의 값
related: DIMSTYLE, DIMOVERRIDE
---

## 값
도면의 각도 단위와 관계없이 5에서 90까지의 도 단위 각도입니다. 산술식을 쓸 수 있으며(`=90/2`), 각도 단위 이름을 쓰면 변환됩니다(`50g`는 45입니다).

## 참고
- `DIMJOGANG` 뒤에 값을 입력하거나 [`SETVAR`](../commands/SETVAR.md)로 설정하면 이후에 그리는 치수에 대해 현재 치수 스타일을 재지정합니다. 다른 치수 스타일이 현재 스타일이 되면 재지정은 해제됩니다.
- 값 없이 `DIMJOGANG`만 입력하면 현재 적용되는 값을 확인하고 새 값을 입력할 수 있습니다.
- [`DIMSTYLE`](../commands/DIMSTYLE.md)은 스타일 자체를 변경하고, [`DIMOVERRIDE`](../commands/DIMOVERRIDE.md)는 이미 그린 치수를 변경합니다.
