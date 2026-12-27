---
summary: 새 서피스를 만들 때 사용한 객체와 서피스의 연결을 유지할지 여부를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 1(켜짐)
related: EXTRUDE, REVOLVE, SWEEP, LOFT, DELOBJ
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 새 서피스는 원본 객체와 독립적입니다. |
| 1 | 새 서피스가 프로파일(및 축 또는 경로)을 계속 읽으므로, 그 객체를 편집하면 서피스도 따라 바뀝니다. |

## 참고
- [`EXTRUDE`](../commands/EXTRUDE.md), [`REVOLVE`](../commands/REVOLVE.md), [`SWEEP`](../commands/SWEEP.md), [`LOFT`](../commands/LOFT.md)로 만든 서피스에 적용됩니다.
- [`SWEEP`](../commands/SWEEP.md)에서는 [`DELOBJ`](DELOBJ.md)에 따라 경로가 삭제될 경우에도 연결된 서피스의 경로는 유지됩니다.
- 0 또는 1만 사용할 수 있습니다.
