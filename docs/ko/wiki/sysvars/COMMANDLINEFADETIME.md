---
summary: 명령행 위의 기록 줄이 서서히 사라지기 전까지 표시되는 시간을 설정합니다.
type: 정수
saved: 프로그램 설정
default: 3000(밀리초)
related: CLIPROMPTLINES, COMMANDLINEOPACITY, COMMANDLINE
---

## 값
0에서 60000까지의 정수이며 단위는 밀리초입니다. 0이면 줄이 사라지지 않습니다. 마지막 줄들이 [`CLIPROMPTLINES`](CLIPROMPTLINES.md)에서 정한 개수만큼 명령행 위에 계속 남아 있고, 새 줄이 나오면 위로 스크롤됩니다. 하나도 표시하지 않으려면 `CLIPROMPTLINES`를 0으로 설정합니다.

## 참고
- `COMMANDLINEFADETIME`을 입력하면 값을 묻습니다. [`SETVAR`](../commands/SETVAR.md)를 사용할 수도 있습니다.
