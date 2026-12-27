---
summary: 스케치한 스플라인이 스케치한 점을 얼마나 가깝게 따르는지 설정합니다.
type: 실수
saved: 도면
default: 0.5
related: SKETCH, SKPOLY, SKETCHINC
---

## 값
0에서 1 사이의 숫자입니다. 스플라인과 점 사이에 허용되는 거리는 이 값에 [`SKETCHINC`](SKETCHINC.md)를 곱한 값입니다. 값이 작을수록 점을 더 가깝게 따릅니다.

## 참고
- [`SKPOLY`](SKPOLY.md)가 2(스플라인)일 때만 사용됩니다.
- [`SKETCH`](../commands/SKETCH.md)에서 공차를 변경하면 이 변수도 갱신됩니다.
