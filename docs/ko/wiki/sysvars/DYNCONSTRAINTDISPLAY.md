---
summary: 동적 치수 구속조건을 표시할지를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 저장 안 함
default: 1(켜짐)
related: DCDISPLAY, CCONSTRAINTFORM, CONSTRAINTBARDISPLAY
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 모든 동적 치수 구속조건을 숨깁니다. |
| 1 | 하나씩 숨긴 것을 제외하고 동적 치수 구속조건을 표시합니다. |

## 참고
- 주석 치수 구속조건은 영향을 받지 않습니다.
- [`DCDISPLAY`](../commands/DCDISPLAY.md)는 구속조건을 개별적으로 표시하거나 숨깁니다.
- 값은 현재 도면이 열려 있는 동안 그 도면에 적용됩니다. 나중에 여는 도면은 1로 시작합니다.
