---
summary: 커서가 ViewCube에서 떨어져 있을 때 ViewCube의 불투명도를 설정합니다.
type: 정수
saved: 프로그램 설정
default: 50(퍼센트)
related: NAVVCUBE
---

## 값
0~100의 정수이며, 퍼센트 단위입니다. 커서가 뷰포트에서 큐브가 있는 구석에 닿으면 큐브가 완전히 불투명해집니다. 100이면 항상 불투명하고, 0이면 커서가 그곳에 닿을 때까지 숨겨집니다.

## 참고
- 값을 묻는 프롬프트를 표시하려면 `NAVVCUBEOPACITY`를 입력하고, 그렇지 않으면 [`SETVAR`](../commands/SETVAR.md)를 사용합니다.
