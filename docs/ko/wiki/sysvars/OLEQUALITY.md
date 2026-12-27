---
summary: 새 OLE 객체에 적용할 플롯 품질을 설정합니다.
type: 정수
saved: 프로그램 설정
default: 3(자동)
related: INSERTOBJ, OLEFRAME, OLEHIDE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 단색 |
| 1 | 저품질 그래픽 |
| 2 | 고품질 그래픽 |
| 3 | 자동(새 객체에 고품질 그래픽을 적용) |

## 참고
- 값은 [`INSERTOBJ`](../commands/INSERTOBJ.md)로 배치하는 각 OLE 객체에 기록됩니다. 이미 도면에 있는 객체는 변경되지 않습니다.
- 0~3을 벗어난 값은 거부됩니다.
