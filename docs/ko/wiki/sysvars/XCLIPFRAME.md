---
summary: 잘린 블록과 외부 참조의 자르기 경계를 표시하고 플롯할지 설정합니다.
type: 정수
saved: 도면
default: 2(표시하고 플롯하지 않음)
related: XCLIP, FRAME, WIPEOUTFRAME, IMAGEFRAME
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 자르기 경계를 숨기고 플롯하지 않습니다. |
| 1 | 자르기 경계를 표시하고 플롯합니다. |
| 2 | 자르기 경계를 표시하지만 플롯하지 않습니다. |

## 참고
- 자르기 경계는 [`XCLIP`](../commands/XCLIP.md)으로 만듭니다.
- [`FRAME`](FRAME.md)은 이 변수와 다른 프레임 변수를 함께 설정합니다.
