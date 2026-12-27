---
summary: 이미지, 언더레이, 가리기, 잘린 참조, 포인트 클라우드 자르기의 프레임 표시를 한 번에 설정합니다.
type: 정수
saved: 도면
default: 새 도면에서는 3(혼합)
related: IMAGEFRAME, PDFFRAME, DWFFRAME, DGNFRAME, WIPEOUTFRAME, XCLIPFRAME, POINTCLOUDCLIPFRAME, FRAMES0, FRAMES1, FRAMES2
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 프레임을 숨기고 플롯하지 않습니다. |
| 1 | 프레임을 표시하고 플롯합니다. |
| 2 | 프레임을 표시하지만 플롯하지 않습니다. |
| 3 | 읽기 전용: 프레임 변수의 값이 서로 다릅니다. |

## 참고
- 0, 1 또는 2를 설정하면 [`IMAGEFRAME`](IMAGEFRAME.md), [`PDFFRAME`](PDFFRAME.md), [`DWFFRAME`](DWFFRAME.md), [`DGNFRAME`](DGNFRAME.md), [`WIPEOUTFRAME`](WIPEOUTFRAME.md), [`XCLIPFRAME`](XCLIPFRAME.md), [`POINTCLOUDCLIPFRAME`](POINTCLOUDCLIPFRAME.md)이 그 값으로 설정됩니다.
- 3은 설정할 수 없습니다. 새 도면에서는 프레임 변수의 시작 값이 서로 다르므로 3으로 표시됩니다.
- 리본 삽입 탭의 Frames(프레임) 목록은 이 값을 표시하고 설정합니다.
- 값 변경은 실행 취소할 수 있습니다.
