---
summary: DIESEL 문자열로 계산한 사용자 문자를 상태 막대의 왼쪽 끝에 표시합니다.
type: 문자열
saved: 저장 안 함
default: ""(표시 안 함)
related: SETVAR, FIELD
---

## 값
임의의 문자열입니다. DIESEL 함수 `$(function,argument,…)`로 쓴 부분은 상태 막대를 그릴 때마다 그 값으로 바뀝니다. 예를 들어 `Layer: $(getvar,clayer)`는 현재 레이어를 표시하고, `$(edtime,$(getvar,date),HH:MM)`은 시각을 표시합니다.

## 참고
- 단독으로 입력하면 새 문자열을 묻습니다. `SETVAR MODEMACRO string`은 문자열을 바로 설정합니다. 지우려면 `.`을 입력합니다.
- 계산할 수 없는 부분(알 수 없는 변수, 잘못된 인수)에는 `$?`가 표시됩니다.
- 사용자 리본 패널([`CUI`](../commands/CUI.md))에서 `$M=`으로 시작하는 명령에도 같은 DIESEL 함수를 사용할 수 있습니다. 이때 실행되는 매크로는 문자열의 값입니다. 예: `$M=$(if,$(eq,$(getvar,clayer),0),-LAYER;SET;Notes;;,LINE)`.
- 값은 현재 세션 동안만 유지되며, 프로그램을 시작할 때마다 빈 값으로 시작합니다.
