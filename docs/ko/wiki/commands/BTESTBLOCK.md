---
summary: 블록 편집기에 열려 있는 블록을 시험해 볼 수 있는 임시 블록 테스트 창을 엽니다.
related: BCLOSETESTBLOCK, BEDIT, BSAVE
ribbon: 블록 편집기(Block Editor) 탭 › 열기 및 저장(Open and Save) 패널
---

## 사용법
1. 블록 편집기에 블록이 열려 있을 때 `BTESTBLOCK`을 실행합니다.
2. "Test Block Window - <block name>"이라는 새 탭이 열립니다. 이 탭에는 속성을 포함한 블록 참조가 하나 있으며, 블록 참조와 매개변수 그립이 모두 보이도록 뷰가 줌됩니다.
3. 참조의 그립을 끌어 블록이 어떻게 동작하는지 확인합니다.
4. [`BCLOSETESTBLOCK`](BCLOSETESTBLOCK.md)을 실행하거나 탭을 닫아 블록 편집기로 돌아갑니다.

## 참고
- 테스트에는 저장하지 않은 변경을 포함하여 편집기에 있는 블록의 현재 상태를 사용합니다.
- 블록 테스트 창은 임시 창입니다. 이 창에서는 저장, 내보내기, `WBLOCK`, `BEDIT`, `REFEDIT`, `BSAVE`, `BSAVEAS`가 거부됩니다.
- `BTESTBLOCK`을 다시 실행하면 이전 테스트 창이 새 창으로 바뀝니다.
