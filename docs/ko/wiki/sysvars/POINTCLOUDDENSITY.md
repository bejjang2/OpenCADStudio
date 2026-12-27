---
summary: 포인트 클라우드에 표시할 점의 수를 점 제한에 대한 백분율로 설정합니다.
type: 정수
saved: 도면
default: 15
related: POINTCLOUDPOINTMAX, POINTCLOUDLOD, POINTCLOUDRTDENSITY
---

## 값
1~100의 정수를 사용할 수 있습니다.

## 참고
- 클라우드 하나에 표시되는 점의 수는 [`POINTCLOUDPOINTMAX`](POINTCLOUDPOINTMAX.md)에 이 백분율을 적용한 다음, 10분의 1 단위인 [`POINTCLOUDLOD`](POINTCLOUDLOD.md)를 곱한 값입니다. 점이 이보다 많은 클라우드는 n번째 점마다 하나씩 표시합니다.
