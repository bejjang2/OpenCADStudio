---
summary: 현재 도면 공간 배치에서 한계 검사를 켜거나 끕니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 0(꺼짐)
related: LIMCHECK, LIMITS
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 배치 한계를 벗어난 점을 허용합니다. |
| 1 | 배치 한계를 벗어난 점은 "Outside limits." 메시지와 함께 거부됩니다. |

## 참고
- 배치마다 값을 따로 유지합니다.
- 배치에서 [`LIMITS`](../commands/LIMITS.md) ON 또는 OFF를 사용하면 이 값이 설정됩니다. 모델 공간에서는 대신 [`LIMCHECK`](LIMCHECK.md)가 설정됩니다.
