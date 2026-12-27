---
summary: 객체 스냅이 부착된 DWF 언더레이 안의 형상을 찾을지를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 저장 안 함
default: 1(켜짐)
related: UOSNAP, PDFOSNAP, DGNOSNAP, DWFFRAME, DWFATTACH
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 객체 스냅이 DWF 언더레이의 형상을 무시합니다. |
| 1 | 객체 스냅이 DWF 언더레이의 형상을 찾을 수 있습니다. |

## 참고
- [`UOSNAP`](UOSNAP.md)은 PDF, DWF, DGN 스냅 변수를 한 번에 설정합니다.
- 값은 열려 있는 모든 도면에 적용되며 현재 세션 동안만 유지됩니다.
