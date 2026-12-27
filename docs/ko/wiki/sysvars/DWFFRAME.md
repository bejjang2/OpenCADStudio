---
summary: DWF 언더레이의 프레임을 표시하고 플롯할지를 제어합니다.
type: 정수
saved: 도면
default: 2(표시하고 플롯하지 않음)
related: FRAME, PDFFRAME, DGNFRAME, IMAGEFRAME, DWFOSNAP, DWFATTACH
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 프레임을 숨기고 플롯하지 않습니다. |
| 1 | 프레임을 표시하고 플롯합니다. |
| 2 | 프레임을 표시하지만 플롯하지 않습니다. |

## 참고
- [`FRAME`](FRAME.md)은 다른 프레임 변수와 함께 이 변수를 설정합니다.
- 변경하면 도면의 DWF 언더레이가 다시 그려집니다.
