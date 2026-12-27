---
summary: 연관 치수를 치수 구속조건으로 변환합니다.
related: DIMCONSTRAINT, DCFORM, PARAMETERS
ribbon: 파라메트릭(Parametric) 탭 › 치수 구속(Dimensional) 패널
---

## 사용법
1. 변환할 연관 치수를 선택합니다.
2. Enter 키를 누릅니다. 각 치수가 새 매개변수로 구동되는 치수 구속조건이 됩니다.

## 참고
- 연관 치수만 선택할 수 있습니다.
- 잠긴 레이어에 있거나, 이미 구속조건을 구동하고 있거나, 유효한 구속조건으로 바꿀 수 없는 치수는 건너뜁니다.
- 변환된 구속조건은 [`DCFORM`](DCFORM.md) 또는 [`CCONSTRAINTFORM`](../sysvars/CCONSTRAINTFORM.md)으로 설정한 현재 구속조건 형식을 사용합니다.
- 새 매개변수의 이름은 구속조건을 직접 추가할 때와 같은 방식으로 붙습니다.
