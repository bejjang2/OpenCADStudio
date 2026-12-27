---
summary: 스플라인 또는 NURBS 서피스를 새로운 조정 정점 수와 차수로 재구성합니다.
related: CVSHOW, CONVTONURBS, SPLINEDIT, REBUILD2DCV, REBUILD2DDEGREE, REBUILD2DOPTION
---

## 사용법
1. 스플라인 또는 서피스를 선택한 다음 Enter 키를 누릅니다.
2. 서피스이면 U와 V 방향의 조정 정점 수를 입력하고, 이어서 U와 V 방향의 차수를 입력합니다.
3. 스플라인이면 조정 정점 수와 차수를 입력한 다음 Enter 키를 눌러 재구성합니다. 원래 스플라인을 지울지(1) 남길지(0) 지정하려면 먼저 Delete input(입력 객체 삭제)을 선택합니다.

## 참고
- 스플라인은 다시 맞춰집니다. 새 조정 정점은 원래 곡선을 근사하며, 곡선의 양 끝은 유지됩니다. 차수가 1이면 조정 정점 사이가 직선 세그먼트가 됩니다.
- 명령행에 재구성한 곡선 또는 서피스가 원래 형상에서 얼마나 벗어났는지 표시됩니다.
- 스플라인에 사용한 값은 [`REBUILD2DCV`](../sysvars/REBUILD2DCV.md), [`REBUILD2DDEGREE`](../sysvars/REBUILD2DDEGREE.md), [`REBUILD2DOPTION`](../sysvars/REBUILD2DOPTION.md)에 저장되어 다음 실행의 기본값이 됩니다.
