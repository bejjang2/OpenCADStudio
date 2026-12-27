---
summary: 어떤 OLE 객체를 표시할지 제어합니다.
type: 정수
saved: 프로그램 설정
default: 0(모두 표시)
related: INSERTOBJ, OLEFRAME, OLEQUALITY
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 모든 OLE 객체를 표시합니다. |
| 1 | 도면 공간의 OLE 객체만 표시합니다. |
| 2 | 모델 공간의 OLE 객체만 표시합니다. |
| 3 | OLE 객체를 표시하지 않습니다. |

## 참고
- 열려 있는 모든 도면에 적용됩니다. 0~3을 벗어난 값은 거부됩니다.
