---
summary: 두 점 사이의 수평 거리 또는 수직 거리에 치수 구속조건을 추가합니다.
related: DCHORIZONTAL, DCVERTICAL, DCALIGNED, DIMCONSTRAINT
ribbon: 파라메트릭(Parametric) 탭 › 치수 구속(Dimensional) 패널
---

## 사용법
1. 첫 번째 구속조건 점을 지정하거나, Enter 키를 눌러(또는 `O`를 입력하여) 객체를 선택합니다.
2. 두 번째 구속조건 점을 지정합니다. **Object**(객체)를 사용하면 대신 선 또는 호를 선택하며, 그 두 끝점이 사용됩니다.
3. 치수선 위치를 지정합니다. 치수선을 놓는 위치에 따라 수평 거리와 수직 거리 중 어느 것을 구속할지 결정됩니다.
4. 값을 입력하거나, `width=50`처럼 이름과 값을 함께 입력합니다. Enter 키를 누르면 괄호 안에 표시된 측정값을 유지합니다.

입력한 값에 맞게 형상이 변경됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Object**(객체) (`O`) | 객체 하나를 선택하여 그 끝점 사이의 거리를 구속합니다. |

## 참고
- 값은 숫자, 표현식 또는 기존 매개변수의 이름일 수 있습니다. 매개변수는 [`PARAMETERS`](PARAMETERS.md)로 관리합니다.
- 새 구속조건은 현재 구속조건 형식(동적 또는 주석)을 사용합니다. 형식은 [`DCFORM`](DCFORM.md) 또는 [`CCONSTRAINTFORM`](../sysvars/CCONSTRAINTFORM.md)으로 변경합니다.
- 값에는 `2m` 또는 `5'-9 1/2"`처럼 단위를 쓸 수 있으며, [`PARAMETERS`](PARAMETERS.md)에서 설명하는 대로 도면 단위의 숫자로 저장됩니다. 각도는 거부됩니다.
- 꺾쇠괄호 안의 기본값과 구속조건에 표시되는 값은 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다.
