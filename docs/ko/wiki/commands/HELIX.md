---
summary: 3D 나선을 작성합니다. 높이가 0이면 평평한 나선을 작성합니다.
related: SPLINE, SWEEP
ribbon: 그리기(Draw) 탭 › 그리기(Draw) 패널
---

## 사용법
1. 명령행에 현재 회전 수와 비틀기 방향이 표시됩니다.
2. 밑면의 중심점을 지정합니다.
3. Specify base radius or [Diameter]: 밑면 반지름을 점으로 지정하거나 값으로 입력합니다. Enter 키를 누르면 표시된 값을 유지합니다.
4. Specify top radius or [Diameter]: 상단 반지름을 점으로 지정하거나 값으로 입력합니다. Enter 키를 누르면 밑면 반지름을 사용합니다.
5. Specify helix height or [Axis endpoint/Turns/turn Height/tWist]: 나선 높이를 점으로 지정하거나 값으로 입력합니다. Enter 키를 누르면 표시된 값을 사용합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Diameter**(지름) (`D`) | 밑면이나 상단에 반지름 대신 지름을 입력합니다. |
| **Axis endpoint**(축 끝점) (`A`) | 나선 축의 끝을 지정합니다. 높이와 방향이 함께 설정되므로 나선을 Z축에서 기울일 수 있습니다. |
| **Turns**(회전 수) (`T`) | 회전 수를 설정합니다(최대 500). |
| **turn Height**(회전 높이) (`H`) | 회전 사이의 간격을 설정합니다. 그러면 회전 수는 높이에 따라 정해집니다. |
| **tWist**(비틀기) (`W`) | 감기는 방향을 설정합니다: **Clockwise**(시계 방향) (`CW`) 또는 **Counterclockwise**(반시계 방향) (`CCW`). |

## 참고
- 높이가 0이면 평평한 나선이 됩니다.
- 밑면 반지름과 상단 반지름이 모두 0일 수는 없습니다.
- **Axis endpoint**(축 끝점)을 사용하지 않으면 나선은 현재 UCS의 Z축을 따라 올라갑니다.
- 사용한 밑면 반지름, 높이, 회전 수, 비틀기는 다음 나선의 기본값이 됩니다.
- 꺾쇠괄호 안의 기본값은 도면 단위를 사용합니다. 반지름, 지름, 높이는 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용하고, 회전 수는 소수점 아래 [`LUPREC`](../sysvars/LUPREC.md) 자리의 십진수입니다.
