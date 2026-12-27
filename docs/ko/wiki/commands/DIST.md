---
summary: 두 점 사이의 거리와 각도, X, Y, Z 간격을 측정합니다.
related: MEASUREGEOM, AREA, ID, LIST
ribbon: 그리기(Draw) 탭 › 측정(Measure) 패널
---

## 사용법
1. 첫 번째 점을 지정합니다.
2. 두 번째 점을 지정합니다. 커서를 움직이는 동안 고무줄 선과 실시간 거리 값이 커서를 따라갑니다.

명령행에 결과가 표시되고 명령이 끝납니다:

- **Distance**(거리): 두 점 사이의 직선 거리입니다.
- **Angle in XY Plane**(XY 평면에서의 각도): XY 평면에서 첫 번째 점에서 두 번째 점으로 향하는 방향입니다.
- **Angle from XY Plane**(XY 평면으로부터의 각도): 선이 XY 평면에서 솟아오르는 각도입니다.
- **Delta X**(X 증분), **Delta Y**(Y 증분), **Delta Z**(Z 증분): 첫 번째 점에서 두 번째 점까지의 간격입니다.

## 참고
- 값은 현재 UCS에서 측정합니다.
- 길이는 도면의 길이 단위와 정밀도([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))를 사용하며, [`DIMZIN`](../sysvars/DIMZIN.md) 설정과 관계없이 모든 자릿수와 0인치를 표시합니다(`1'-0"`). 각도는 [`AUPREC`](../sysvars/AUPREC.md) 소수 자릿수를 사용하고, [`ANGBASE`](../sysvars/ANGBASE.md)를 기준으로 [`ANGDIR`](../sysvars/ANGDIR.md)에 설정된 방향으로 잽니다.
- 객체의 정확한 점 사이를 측정하려면 객체 스냅을 사용합니다.
