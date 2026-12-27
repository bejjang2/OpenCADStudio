---
summary: 도면에서 블록 속성을 표시하는 방법을 설정하는 명령입니다.
type: 명령(ATTMODE 설정)
saved: 도면
default: Normal
related: ATTMODE, ATTMODE0, ATTMODE1, ATTMODE2
---

## 값
| 값 | 의미 |
|---|---|
| Normal | 보이는 속성은 표시되고, 숨김 속성은 계속 숨겨집니다 |
| ON | 숨김 속성을 포함하여 모든 속성이 표시됩니다 |
| OFF | 속성이 표시되지 않습니다 |

## 참고
- 명령을 실행하면 "Enter attribute visibility setting [Normal/ON/OFF]"(속성 가시성 설정 입력)이 표시됩니다. `ATTDISP ON`처럼 한 줄로 입력할 수도 있습니다.
- 선택한 값을 [`ATTMODE`](ATTMODE.md)에 1(Normal), 2(ON) 또는 0(OFF)으로 저장하고 도면을 다시 그립니다.
- 속성 정의 자체는 변경되지 않습니다.
