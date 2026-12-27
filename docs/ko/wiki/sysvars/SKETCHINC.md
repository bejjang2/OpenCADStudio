---
summary: SKETCH의 기록 간격, 즉 기록되는 점 사이의 최소 거리를 설정합니다.
type: 실수
saved: 도면
default: 0.1
related: SKETCH, SKPOLY, SKTOLERANCE
---

## 값
도면 단위의 양수를 사용할 수 있습니다. 0, 음수, 숫자가 아닌 값은 거부됩니다.

## 참고
- [`SKETCH`](../commands/SKETCH.md)는 커서가 이 거리 이상 움직인 뒤에만 새 점을 기록합니다. 값이 작을수록 더 부드럽고 촘촘하게 스케치됩니다.
- SKETCH에서 간격을 변경하면 이 변수도 갱신됩니다.
