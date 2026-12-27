---
summary: TIN 서피스를 부드럽게 만든 사본을 새 서피스로 추가합니다.
related: SURFACESIMPLIFY, CREATESURFACE
---

## 사용법
1. `Pick a point on the surface`: 부드럽게 할 서피스를 클릭합니다.
2. `Number of smoothing passes`: 정수를 입력하거나, Enter 키를 눌러 3을 사용합니다.

원본 이름에 "smoothed"를 붙인 새 서피스가 현재 레이어에 추가됩니다. 원본 서피스는 변경되지 않습니다.

## 참고
- 한 번 처리할 때마다 안쪽의 모든 점을, 그 점과 연결된 점들의 평균 높이 쪽으로 절반만큼 옮깁니다. 점의 평면 위치는 그대로입니다.
- 서피스 가장자리의 점은 높이를 유지합니다.
