---
summary: 모델 공간의 도면 한계를 벗어난 점을 거부할지 여부를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 0(꺼짐)
related: LIMITS, PLIMCHECK
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 점을 어디에나 놓을 수 있습니다. |
| 1 | 한계를 벗어난 점은 "Outside limits." 메시지와 함께 거부됩니다. |

## 참고
- [`LIMITS`](../commands/LIMITS.md)는 한계를 설정합니다. 모델 공간에서 작업하는 동안 이 명령의 ON 및 OFF 옵션은 이 변수를 설정합니다.
- [`LIMITS`](../commands/LIMITS.md) 명령 자체에서는 항상 이전 한계 밖의 점을 지정할 수 있습니다.
- 도면 공간에서는 대신 [`PLIMCHECK`](PLIMCHECK.md)를 사용합니다.
