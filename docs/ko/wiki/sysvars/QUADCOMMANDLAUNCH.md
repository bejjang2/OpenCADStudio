---
summary: 객체 위에서 마우스 오른쪽 버튼을 클릭하면 해당 객체의 기본 명령을 바로 실행할지 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 0(꺼짐)
related: QUAD, QUADWIDTH, SHORTCUTMENUDURATION
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 마우스 오른쪽 버튼을 클릭하면 평소처럼 Quad 메뉴가 표시됩니다. |
| 1 | 객체 위에서 마우스 오른쪽 버튼을 짧게 클릭하면 메뉴 없이 그 객체 유형의 기본 명령이 실행됩니다. |

## 참고
- 기본 명령은 그 객체 유형에 마지막으로 사용한 명령이며, 없으면 해당 Quad 메뉴의 첫 번째 명령입니다.
- 마우스 오른쪽 버튼을 [`SHORTCUTMENUDURATION`](SHORTCUTMENUDURATION.md)보다 오래 누르고 있으면 대신 선택 항목이 없을 때의 Quad 메뉴가 열립니다.
- [`QUAD`](QUAD.md)가 켜져 있고 실행 중인 명령이 없을 때만 동작합니다.
- [`OPTIONS`](../commands/OPTIONS.md)의 Quad Cursor Menu(쿼드 커서 메뉴) 섹션에서 설정합니다.
