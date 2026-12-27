---
summary: 블록을 삽입할 때 속성 값을 대화상자에서 물을지 명령행에서 물을지 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 1(대화상자)
related: ATTREQ, INSERT, ATTDEF
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 속성 값을 명령행에서 묻습니다 |
| 1 | 속성 값을 대화상자에서 묻습니다 |

## 참고
- Constant(상수)도 Preset(사전 설정)도 아닌 속성만 묻습니다.
- [`ATTREQ`](ATTREQ.md)가 0이면 값을 전혀 묻지 않습니다.
