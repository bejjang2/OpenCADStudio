---
summary: 새 치수를 연관 치수로 할지, 일반 치수 객체로 할지, 개별 조각으로 분해할지 제어합니다.
type: 정수
saved: 도면
default: 2(연관)
related: DIMASO, DIMLAYER, DIMREASSOCIATE, DIMDISASSOCIATE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 새 치수가 즉시 별도의 선, 화살촉, 문자로 분해됩니다. |
| 1 | 새 치수가 하나의 치수 객체이지만, 측정하는 형상을 따라가지 않습니다. |
| 2 | 새 치수가 연관 치수입니다. 측정하는 형상이 이동하거나 변경되면 따라갑니다. |

## 참고
- 변경한 뒤에 작성하는 치수에만 영향을 줍니다. 기존 치수는 원래 상태를 유지합니다.
- 기존 치수를 변경하려면 [`DIMREASSOCIATE`](../commands/DIMREASSOCIATE.md)와 [`DIMDISASSOCIATE`](../commands/DIMDISASSOCIATE.md)를 사용합니다.
- SETVAR에는 모든 정수를 입력할 수 있지만 0, 1 또는 2를 사용하십시오.
