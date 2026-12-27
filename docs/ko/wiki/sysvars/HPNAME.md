---
summary: 새 해치가 시작할 때 사용하는 패턴을 설정합니다.
type: 문자열
saved: 저장 안 함
default: _SOLID(솔리드 채우기)
related: HATCH, HPSCALE, HPANG, HPGAPTOL, HPASSOC
---

## 값
패턴 파일에 있는 패턴의 이름입니다(예: `ANSI31` 또는 `SOLID`). 패턴 파일의 첫 번째 패턴을 사용하려면 `.`을 입력합니다. 패턴 파일에 없는 이름은 거부됩니다.

## 참고
- 단독으로 입력하면 새 이름을 묻습니다. `SETVAR HPNAME name`은 이름을 바로 설정합니다.
- [`HATCH`](../commands/HATCH.md)에서 패턴이나 솔리드 채우기를 선택하면 변수도 그 이름으로 바뀝니다. 그라데이션을 만들면 `SOLID`로 설정됩니다.
- 값은 현재 세션 동안만 유지되며, 프로그램을 시작할 때마다 `_SOLID`로 시작합니다.
