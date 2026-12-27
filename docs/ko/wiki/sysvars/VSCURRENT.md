---
summary: 현재 뷰의 비주얼 스타일을 설정합니다.
type: 명령
saved: 도면
default: Wireframe 2D
related: VISUALSTYLES, VSEDGECOLOR, VSEDGESMOOTH
---

## 값
| 값 | 의미 |
|---|---|
| WIREFRAME2D(또는 2) | Wireframe 2D(2D 와이어프레임) |
| WIREFRAME3D(또는 3, W) | Wireframe 3D(3D 와이어프레임) |
| HIDDENLINE(또는 H) | Hidden Line(숨은선) |
| FLATSHADED | Flat Shaded(플랫 음영처리) |
| GOURAUDSHADED(또는 S, R, C) | Gouraud Shaded(고러드 음영처리) |
| FLATSHADEDWITHEDGES | Flat Shaded + Edges(플랫 음영처리 + 모서리) |
| GOURAUDSHADEDWITHEDGES(또는 E) | Gouraud Shaded + Edges(고러드 음영처리 + 모서리) |

## 참고
- `VSCURRENT`를 입력하여 목록에서 선택하거나, `VSCURRENT HIDDENLINE`처럼 스타일을 한 줄로 지정합니다.
- 활성 뷰포트가 있는 도면 공간 배치에서는 그 뷰포트의 스타일을 설정합니다.
- `VS`와 `SHADEMODE`도 같은 기능을 합니다.
- 스타일은 도면에 뷰포트와 함께 저장됩니다.
