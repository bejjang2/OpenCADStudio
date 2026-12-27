---
summary: 블록 편집기에서 선택한 객체를 현재 가시성 상태에서 보이지 않게 합니다.
related: BVSHOW, BVSTATE, BEDIT
ribbon: 블록 편집기(Block Editor) 탭 › 가시성(Visibility) 패널
---

## 사용법
1. 블록 편집기에서 블록을 엽니다.
2. 숨길 객체를 선택하거나, `BVHIDE`를 실행하고 "Select objects to hide:"에서 객체를 선택합니다.
3. Enter 키를 누릅니다. 객체가 현재 가시성 상태에서 숨겨집니다.

## 참고
- 편집 중인 블록에 속한 객체만 변경됩니다.
- 블록에 가시성 매개변수가 아직 없으면 블록의 기준점에 하나가 추가되고, 블록은 동적 블록이 됩니다.
- 숨긴 객체는 [`BVMODE`](../sysvars/BVMODE.md)에 따라 편집기 뷰에서 빠지거나 흐리게 표시됩니다. 같은 패널의 **Visibility Mode**(가시성 모드) 버튼으로 둘 사이를 전환합니다.
- 리본 버튼의 이름은 **Make Invisible**(보이지 않게 하기)입니다.
