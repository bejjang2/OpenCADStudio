---
summary: 곡선을 서피스나 솔리드 면에 투영합니다.
related: SURFTRIM, SURFEXTRACTCURVE, SURFACEAUTOTRIM
---

## 사용법
1. 곡선을 선택한 다음 Enter 키를 누릅니다.
2. 투영할 서피스 또는 면을 선택합니다.
3. 2 Points(2점) 방향을 사용할 때는 방향의 시작점과 끝점을 지정합니다.

## 옵션
- `PROJECTGEOMETRY UCS`(UCS로 투영): UCS Z축 방향으로 투영합니다.
- `PROJECTGEOMETRY VIEW`(뷰로 투영): 현재 뷰 방향으로 투영합니다.
- `PROJECTGEOMETRY POINTS`(2점으로 투영): 두 점 사이의 방향으로 투영합니다.

## 참고
- 투영된 곡선은 새 곡선으로 그려지며, 원래 곡선은 유지됩니다.
- [`SURFACEAUTOTRIM`](../sysvars/SURFACEAUTOTRIM.md)이 켜져 있으면(Auto Trim 버튼), 곡선을 그리는 대신 서피스에서 투영된 곡선이 둘러싼 영역이 제거됩니다.
