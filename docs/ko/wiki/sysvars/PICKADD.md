---
summary: 객체를 클릭하면 선택에 추가할지, 기존 선택을 대체할지를 설정합니다.
type: 정수(0~2)
saved: 프로그램 설정
default: 2(추가)
related: PICKDRAG, PICKBOX, PICKSTYLE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 클릭하면 기존 선택을 대체합니다. Shift 키를 누른 채 클릭하면 객체를 추가하고, 이미 선택된 객체이면 제거합니다. |
| 1 | 선택한 객체를 세트에 추가하고, Shift 키를 누르면 객체를 제거합니다. SELECT는 세트를 이전 선택(Previous)으로 저장합니다. |
| 2 | 1과 같으며, SELECT가 끝나도 객체가 화면에서 선택된 상태로 유지됩니다. |

## 참고
- [`OPTIONS`](../commands/OPTIONS.md), Selection Modes(선택 모드)의 "Use Shift to add to selection"(Shift 키로 선택에 추가)에서 설정합니다. 값이 0이면 확인란이 선택되어 있습니다.
