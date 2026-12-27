---
summary: 3D 솔리드의 선택한 모서리를 두 거리로 모따기합니다.
related: FILLETEDGE, CHAMFER, SOLIDCHAMFER
ribbon: 모델(Model) 탭 › 모서리(Edges) 패널
---

## 사용법
1. `CHAMFEREDGE`를 실행합니다. 현재 거리가 "Distance1 = …, Distance2 = …" 형태로 표시됩니다.
2. "Select an edge or [Loop/Distance]:"에서 솔리드의 모서리를 하나 이상 선택합니다.
3. Enter 키를 누릅니다. 모따기 미리보기가 표시됩니다.
4. "Press Enter to accept the chamfer or [Distance]:"에서 Enter 키를 눌러 적용합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Loop**(루프) (`L`) | 모서리를 선택하면 면을 둘러싼 모서리 루프 전체가 선택됩니다. 그런 다음 **Accept**(승인) (`A`)으로 그 루프를 승인하거나 **Next**(다음) (`N`)으로 그 모서리를 공유하는 다음 루프를 표시합니다. **Edge**(모서리) (`E`)는 모서리를 하나씩 선택하는 상태로 돌아갑니다. |
| **Distance**(거리) (`D`) | "Specify Distance1 or [Expression]"을 물은 다음 "Specify Distance2 or [Expression]"을 묻습니다. Enter 키를 누르면 표시된 값을 유지합니다. |
| **Expression**(표현식) (`E`) | 거리 프롬프트에서 거리를 표현식으로 입력합니다. |

## 참고
- 모든 모서리는 솔리드의 한 면에 있어야 하며, Distance1은 그 면에서 측정합니다. 이미 선택한 모서리와 면을 공유하지 않는 모서리는 메시지와 함께 거부됩니다.
- 명령을 시작하기 전에 선택한 모서리를 사용합니다.
- Esc 키를 누르면 솔리드를 변경하지 않고 취소합니다.
- [`SOLIDCHAMFER`](SOLIDCHAMFER.md)는 같은 명령을 실행합니다.
- 꺾쇠괄호 안의 기본 거리는 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다. 십진 도면에서 `<18.0000>`으로 표시되는 값이 건축 도면에서는 `<1'-6">`으로 표시됩니다.
