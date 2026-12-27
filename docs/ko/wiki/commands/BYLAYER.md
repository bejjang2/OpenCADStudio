---
summary: 새 객체의 현재 색상을 ByLayer로 설정합니다.
related: COLOR, SETBYLAYER, LAYER
---

## 사용법
1. `BYLAYER`를 실행합니다. 프롬프트는 표시되지 않습니다.
2. 이후에 그리는 새 객체는 해당 레이어의 색상을 사용합니다. 명령행에 "Object colour set to ByLayer."가 표시됩니다.

## 참고
- 기존 객체는 변경되지 않습니다. 기존 객체의 특성을 ByLayer로 재설정하려면 [`SETBYLAYER`](SETBYLAYER.md)를 사용합니다.
- 색상만 변경됩니다. 현재 선종류와 선가중치는 그대로 유지됩니다.
- 다른 현재 색상을 선택하려면 [`COLOR`](COLOR.md)를 사용합니다.
