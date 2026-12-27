---
summary: TIN 서피스를 더 적은 점으로 줄인 사본을 새 서피스로 추가합니다.
related: SURFACESMOOTH, CREATESURFACE
---

## 사용법
1. `Pick a point on the surface`: 단순화할 서피스를 클릭합니다.
2. `Largest height difference to keep`: 높이를 도면 단위로 입력하거나, Enter 키를 눌러 0.1을 사용합니다.

원본 이름에 "simplified"를 붙인 새 서피스가 현재 레이어에 추가됩니다. 원본 서피스는 변경되지 않습니다.

## 참고
- 서피스 가장자리의 점은 유지됩니다. 안쪽 점은 차이가 가장 큰 점부터 다시 추가하며, 빠진 점과 새 서피스의 차이가 모두 지정한 높이 이하가 될 때까지 계속합니다.
- 새 서피스는 원본과 같은 영역을 덮습니다.
