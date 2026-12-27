---
summary: PEDIT가 다각형 메시를 부드럽게 할 때 N 방향의 표면 밀도를 설정합니다.
type: 정수
saved: 도면
default: 6
related: SURFU, SURFTYPE, PEDIT
---

## 값
0에서 200 사이의 정수입니다. 메시를 부드럽게 할 때 2보다 작은 값은 2로 사용됩니다.

## 참고
- 3D 다각형 메시에 [`PEDIT`](../commands/PEDIT.md)의 Smooth surface(표면 부드럽게) 옵션을 적용할 때 사용됩니다. 값이 클수록 메시가 더 부드럽고 촘촘해집니다.
- 옵션(Options) › 3D 모델링(3D Modeling)에서도 설정합니다.
