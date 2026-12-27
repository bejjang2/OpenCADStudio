---
summary: 새 여러 줄(MLINE)을 그릴 때 사용하는 자리맞추기를 설정합니다.
type: 정수
saved: 도면
default: 0(위)
related: CMLSCALE, CMLSTYLE, MLINE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | Top(맨 위): 지정한 점이 맨 위 선을 따릅니다. |
| 1 | Zero(0): 지정한 점이 중심(간격띄우기 0)을 따릅니다. |
| 2 | Bottom(맨 아래): 지정한 점이 맨 아래 선을 따릅니다. |

## 참고
- [`MLINE`](../commands/MLINE.md)은 이 값을 읽고, 그 명령에서 선택한 자리맞추기를 저장합니다.
