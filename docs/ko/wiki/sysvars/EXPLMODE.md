---
summary: EXPLODE와 BURST가 축척이 균일하지 않은 블록 참조를 분해할지를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 1(켜짐)
related: EXPLODE, BURST
---

## 값
| 값 | 의미 |
|---|---|
| 0 | X, Y, Z 축척이 서로 다르거나 음수 축척인 블록 참조는 분해되지 않습니다. 건너뛴 객체를 알리는 메시지가 표시됩니다. |
| 1 | 축척과 관계없이 모든 블록 참조를 분해할 수 있습니다. |

## 참고
- [`EXPLODE`](../commands/EXPLODE.md)와 [`BURST`](../commands/BURST.md)에서 사용합니다.
- 값 변경은 실행 취소할 수 있습니다.
