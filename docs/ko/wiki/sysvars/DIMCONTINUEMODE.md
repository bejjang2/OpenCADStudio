---
summary: 연속 치수와 기준선 치수가 시작점이 되는 치수의 레이어와 치수 스타일을 따를지 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 1(켜짐)
related: DIMCONTINUE, DIMBASELINE, DIMLAYER
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 새 연속 치수와 기준선 치수가 현재 치수 스타일과 현재 레이어를 사용합니다. |
| 1 | 새 연속 치수와 기준선 치수가 기준 치수의 레이어와 치수 스타일을 사용합니다. |

## 참고
- [`DIMCONTINUE`](../commands/DIMCONTINUE.md)와 [`DIMBASELINE`](../commands/DIMBASELINE.md)에서 사용합니다.
- 옵션 대화상자의 "Continued dimensions inherit the base dimension's layer and style"(연속 치수가 기준 치수의 레이어와 스타일을 상속)에서도 설정할 수 있습니다.
