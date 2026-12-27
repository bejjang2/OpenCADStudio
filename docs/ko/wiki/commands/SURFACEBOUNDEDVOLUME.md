---
summary: 닫힌 폴리라인 안에 있는 토량 서피스의 절토, 성토, 순 토량을 보고합니다.
related: CREATESURFACE, SURFACEEXTRACT
---

## 사용법
1. `Pick a point on the volume surface`: TIN 또는 그리드 토량 서피스를 클릭합니다.
2. `Select the closed polyline that bounds the volume`: 외곽선을 선택합니다.

외곽선 안에서 토량 서피스의 기준 서피스와 비교 서피스 사이의 절토, 성토, 순 토량(성토에서 절토를 뺀 값)이 서피스의 절토·성토 계수를 적용해 명령행에 표시되며, 그 토량이 차지하는 평면 면적도 함께 표시됩니다. 도면에는 아무것도 추가되지 않습니다.

## 참고
- 외곽선 중 두 서피스가 모두 있는 부분만 계산에 포함됩니다.
