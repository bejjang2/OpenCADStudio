---
summary: OLE 객체의 프레임을 표시하고 플롯할지 여부를 제어합니다.
type: 정수
saved: 도면
default: 2(표시하고 플롯하지 않음)
related: INSERTOBJ, OLEHIDE, OLEQUALITY, FRAME
---

## 값
| 값 | 의미 |
|---|---|
| 0 | OLE 프레임을 숨깁니다. |
| 1 | OLE 프레임을 표시하고 플롯합니다. |
| 2 | OLE 프레임을 표시하지만 플롯하지 않습니다. |

## 참고
- 0~2를 벗어난 값은 거부됩니다.
- 값은 블록 안의 OLE 객체에도 적용됩니다.
