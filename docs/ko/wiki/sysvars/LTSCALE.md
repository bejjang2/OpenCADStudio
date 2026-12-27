---
summary: 도면에 있는 모든 객체의 전체 선종류 축척을 설정합니다.
type: 실수
saved: 도면
default: 1.0
related: CELTSCALE, PSLTSCALE, MSLTSCALE, LINETYPE
---

## 값
0보다 큰 숫자입니다. 0과 음수는 거부됩니다. 값이 클수록 대시와 간격이 길어집니다.

## 참고
- 각 객체의 자체 선종류 축척(새 객체는 [`CELTSCALE`](CELTSCALE.md))에 이 값을 곱합니다.
- 값이 바뀌면 도면의 선종류가 바로 다시 그려집니다.
- 변경은 실행 취소할 수 있습니다.
