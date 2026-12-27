---
summary: TIN 서피스에서 같은 폭의 표고 구간에 속하는 부분의 외곽선을 구간마다 다른 색상으로 그립니다.
related: SURFACESLOPEBANDS, SURFACEASPECTS, SURFACEEXTRACT
---

## 사용법
1. `Pick a point on the surface`: 서피스를 클릭합니다.
2. `Number of elevation bands`: 구간 수를 입력하거나, Enter 키를 눌러 5개로 합니다.

서피스의 가장 낮은 점부터 가장 높은 점까지의 범위를 같은 폭의 구간으로 나눕니다. 각 구간의 외곽선은 현재 레이어에 닫힌 3D 폴리라인으로 그려지며, 가장 낮은 구간은 색상 1, 다음은 색상 2의 순서입니다.

## 참고
- 각 삼각형은 평균 표고가 속한 구간으로 들어가므로, 외곽선은 삼각형의 모서리를 따라갑니다. 정확한 구간 경계가 필요하면 SURFACEEXTRACT로 등고선을 그립니다.
