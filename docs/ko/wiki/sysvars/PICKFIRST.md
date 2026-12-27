---
summary: 명령을 시작하기 전에 객체를 선택할 수 있는지 여부를 설정합니다.
type: 정수(0~1)
saved: 프로그램 설정
default: 1(켜짐)
related: PICKADD, PICKAUTO, PICKDRAG
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 명령을 시작한 뒤에 객체를 선택합니다. 명령 밖에서 클릭하면 아무것도 선택되지 않습니다. |
| 1 | 먼저 선택한 객체가 다음 명령의 대상이 됩니다. |

## 참고
- [`OPTIONS`](../commands/OPTIONS.md), Selection(선택)의 "Noun/Verb Selection"(명령 전 선택)에서 설정합니다.
