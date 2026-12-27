---
summary: 기하학적 구속조건의 구속조건 막대를 언제 표시할지 제어합니다.
type: 정수(비트 코드)
saved: 프로그램 설정
default: 3(둘 다)
related: CONSTRAINTBARMODE, CONSTRAINTBAR, GEOMCONSTRAINT, AUTOCONSTRAIN
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 아래 옵션을 모두 사용하지 않습니다. |
| 1 | 구속조건을 적용한 직후 그 구속조건 막대를 표시합니다. |
| 2 | 선택한 객체의 구속조건 막대를 표시합니다. |

값을 더해 사용합니다. 3은 둘 다를 뜻합니다.

## 참고
- 이 설정과 관계없이 [`CONSTRAINTBAR`](../commands/CONSTRAINTBAR.md)로 막대를 직접 표시하거나 숨길 수 있습니다.
