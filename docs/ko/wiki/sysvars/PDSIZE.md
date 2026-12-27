---
summary: 점 객체의 표시 크기를 설정합니다.
type: 실수
saved: 도면
default: 0(뷰포트 높이의 5%)
related: PDMODE, DDPTYPE, PTYPE, POINT
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 점의 크기가 뷰포트 높이의 5%입니다. 줌해도 화면에서 크기가 그대로 유지됩니다. |
| 0보다 큼 | 도면 단위의 절대 크기입니다. |
| 0보다 작음 | 뷰포트 높이의 백분율입니다. 예를 들어 -10은 10%를 뜻합니다. |

## 참고
- [`PDMODE`](PDMODE.md)가 0(작은 점)이면 크기는 영향을 주지 않습니다.
- 값을 변경하면 도면의 모든 점이 한 번에 바뀝니다.
- [`DDPTYPE`](../commands/DDPTYPE.md)과 [`PTYPE`](../commands/PTYPE.md)은 대화상자에서 이 값을 설정합니다.
