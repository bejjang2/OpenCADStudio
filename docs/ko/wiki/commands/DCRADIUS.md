---
summary: 원 또는 호의 반지름에 치수 구속조건을 추가합니다.
related: DCDIAMETER, DIMCONSTRAINT, PARAMETERS
ribbon: 파라메트릭(Parametric) 탭 › 치수 구속(Dimensional) 패널
---

## 사용법
1. 호 또는 원을 선택합니다.
2. 치수선 위치를 지정합니다.
3. 값을 입력하거나, `rad1=20`처럼 이름과 값을 함께 입력합니다. Enter 키를 누르면 괄호 안에 표시된 측정값을 유지합니다.

입력한 값에 맞게 호 또는 원이 변경됩니다.

## 참고
- 값은 숫자, 표현식 또는 기존 매개변수의 이름일 수 있습니다.
- 새 구속조건은 현재 구속조건 형식(동적 또는 주석)을 사용합니다. 형식은 [`DCFORM`](DCFORM.md) 또는 [`CCONSTRAINTFORM`](../sysvars/CCONSTRAINTFORM.md)으로 변경합니다.
- 값에는 `2m` 또는 `5'-9 1/2"`처럼 단위를 쓸 수 있으며, [`PARAMETERS`](PARAMETERS.md)에서 설명하는 대로 도면 단위의 숫자로 저장됩니다. 각도는 거부됩니다.
- 꺾쇠괄호 안의 기본값과 구속조건에 표시되는 값은 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다.
