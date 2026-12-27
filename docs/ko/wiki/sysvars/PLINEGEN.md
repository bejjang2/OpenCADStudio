---
summary: 2D 폴리라인의 정점에서 선종류 패턴을 이어 가는 방법에 대한 도면 기본값입니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 0(꺼짐)
related: PEDIT, PLINE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 선종류 패턴이 정점마다 다시 시작합니다. |
| 1 | 선종류 패턴이 폴리라인 전체의 정점을 지나 계속 이어집니다. |

## 참고
- 도면과 함께 저장됩니다. 아직 Open CAD Studio에서는 아무것도 바꾸지 않습니다. 새 폴리라인은 이 변수에서 설정을 가져오지 않습니다.
- 폴리라인을 변경하려면 [`PROPERTIES`](../commands/PROPERTIES.md)의 선종류 생성 특성이나 [`PEDIT`](../commands/PEDIT.md)의 Ltype gen(선종류 생성) 옵션을 사용합니다.
