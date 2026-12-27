---
summary: PDF, DWF, DGN 언더레이 안의 형상에 대한 객체 스냅을 한꺼번에 켜거나 끕니다.
type: 정수
saved: 저장 안 함
default: 1(켜짐)
related: PDFOSNAP, DWFOSNAP, DGNOSNAP, UOSNAP0, UOSNAP1
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 스냅이 언더레이 형상을 찾지 않습니다. |
| 1 | 스냅이 모든 종류의 언더레이 형상을 찾습니다. |
| 2 | 읽기 전용: 세 종류의 언더레이 설정이 서로 다릅니다. |

## 참고
- 0 또는 1로 설정하면 [`PDFOSNAP`](PDFOSNAP.md), [`DWFOSNAP`](DWFOSNAP.md), [`DGNOSNAP`](DGNOSNAP.md)이 함께 설정됩니다. 2로는 설정할 수 없습니다.
- 리본의 삽입(Insert) 탭에 있는 언더레이 스냅 목록에서 값을 확인하고 설정합니다.
- 값은 세션 사이에 유지되지 않으며, 1로 시작합니다.
