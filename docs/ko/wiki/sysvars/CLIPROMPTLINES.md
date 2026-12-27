---
summary: 실행 중인 명령의 임시 프롬프트 줄을 명령행 위에 몇 줄까지 표시할지 설정합니다.
type: 정수
saved: 프로그램 설정
default: 3
related: COMMANDLINEFADETIME, COMMANDLINEOPACITY, COMMANDLINE
---

## 값
0에서 50까지의 정수입니다.

## 참고
- 줄은 [`COMMANDLINEFADETIME`](COMMANDLINEFADETIME.md)이 지나면 사라집니다. 이 값이 0이면 줄이 계속 남습니다. `CLIPROMPTLINES`가 3이고 `COMMANDLINEFADETIME`이 0이면 아래쪽에 고정된 팔레트 위에서도 마지막 세 줄이 항상 표시됩니다.
