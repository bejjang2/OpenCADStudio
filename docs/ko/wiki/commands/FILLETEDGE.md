---
summary: 3D 솔리드의 모서리를 설정한 반지름으로 둥글게 모깎기합니다.
related: CHAMFEREDGE, FILLET, SHELL, UNION
ribbon: 모델(Model) 탭 › 모서리(Edges) 패널
---

## 사용법
1. `FILLETEDGE`를 입력합니다.
2. `Select an edge or [Chain/Loop/Radius]:`에서 둥글게 할 솔리드 모서리를 클릭합니다. 미리보기에 결과가 표시됩니다.
3. 모서리를 모두 선택했으면 Enter 키를 누릅니다.
4. `Press Enter to accept the fillet or [Radius]:`에서 Enter 키를 눌러 적용합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Chain**(체인) (`C`) | 모서리 하나를 선택하면 체인으로 연결된 모서리도 함께 선택됩니다. **Edge**(모서리) (`E`)는 모서리를 하나씩 선택하는 상태로 돌아갑니다. |
| **Loop**(루프) (`L`) | 모서리를 선택하면 면을 둘러싼 모서리 루프 전체가 선택됩니다. `Enter an option [Accept/Next] <Accept>:`에서 **Next**(다음) (`N`)을 입력하면 다른 루프로 바뀌고, **Accept**(승인) (`A`)을 입력하면 그 루프를 유지합니다. |
| **Radius**(반지름) (`R`) | 모깎기 반지름을 입력합니다. **Expression**(표현식) (`E`)을 사용하면 수식으로 입력할 수 있습니다. |

## 참고
- 솔리드 모서리를 먼저 선택하면 명령이 그 모서리로 시작합니다.
- 모깎기 전체를 한 번에 실행 취소할 수 있습니다.
- 꺾쇠괄호 안의 기본 반지름은 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다. 십진 도면에서 `<18.0000>`으로 표시되는 값이 건축 도면에서는 `<1'-6">`으로 표시됩니다.
