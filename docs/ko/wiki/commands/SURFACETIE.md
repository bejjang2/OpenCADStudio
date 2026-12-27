---
summary: 기준선에서 대상 서피스까지 절토 경사와 성토 경사로 비탈면을 내리거나 올리고, 비탈면이 서피스와 만나는 선을 그립니다. 기준선이나 서피스가 바뀌면 자동으로 갱신됩니다.
related: SURFACEINTERSECT, CREATESURFACE, CREATEFEATURELINE, QUICKPROFILE
---

## 사용법
1. `Select the base string (3D polyline, feature line or survey figure)`: 비탈면의 위쪽(또는 아래쪽) 끝이 되는 기준선을 선택합니다.
2. `Select the target surface`: 비탈면이 닿을 TIN 서피스를 선택합니다.
3. `Select an alignment for the chainages, or Enter for the base string's own`: 선형을 선택하면 시작 측점과 끝 측점을 선형을 따라 재고, 선택하지 않으면 기준선을 따라 잽니다.
4. `Interval between batters along the base string`(기본값 1 m).
5. `Longest batter (plan distance)`(기본값 50 m): 이 거리 안에서 서피스와 만나지 못한 비탈면은 제외됩니다.
6. `Press Enter to create the tie or [Side/Cut slope/Fill slope/Corners/Start chainage/End chainage/Batter lines/Surface]`:

| 옵션 | 설정 내용 |
|---|---|
| **Side**(방향) | 기준선의 진행 방향을 바라볼 때 오른쪽(Right), 왼쪽(Left) 또는 양쪽(Both)입니다. |
| **Cut slope**(절토 경사) / **Fill slope**(성토 경사) | `1 in 2`, `2:1`(수평 대 수직) 또는 `50%`처럼 입력합니다. 초기값은 절토 1 in 2, 성토 1 in 4입니다. |
| **Corners**(모서리) (`R`) | Round(둥글게)는 모서리 바깥쪽을 따라 비탈면을 부채꼴로 배치하며, 서피스와 만나는 곳에서의 간격은 대략 한 간격입니다. Square(각지게)는 두 면을 서로 만날 때까지 연장합니다. |
| **Start chainage**(시작 측점) / **End chainage**(끝 측점) | 비탈면이 시작하고 끝나는 곳입니다(`.`은 기준선의 시작 또는 끝). |
| **Batter lines**(비탈선) | 각 비탈면을 선으로도 그립니다. |
| **Surface**(서피스) | 기준선, 비탈 끝선, 비탈면으로 TIN 서피스를 만듭니다. |

## 만들어지는 내용
- 비탈 끝선(daylight string): 비탈면이 서피스와 만나는 곳을 잇는 3D 폴리라인입니다. 원점에 그려지는 객체 하나로 만들어집니다.
- 비탈면은 기준선을 따라 간격마다, 그리고 모든 정점에서 기준선에 직각으로 시작합니다. 기준선이 서피스보다 위에 있으면 성토 경사로 내려가고, 아래에 있으면 절토 경사로 올라갑니다.
- 모서리 안쪽에서는 두 면이 골을 따라 만나며, 골을 넘어가는 비탈면은 잘립니다.
- 비탈면이 서피스와 만나지 못하는 측점(서피스 밖으로 벗어나거나, 최대 비탈면 길이를 넘거나, 서피스의 구멍에 들어가는 경우)은 제외되고 비탈 끝선이 그곳에서 끊기며, 명령이 그 측점과 이유를 나열합니다.

## 실시간 갱신
비탈 접속 객체는 기준선, 대상 서피스, 설정을 보관합니다. 기준선이나 서피스를 편집하면(예: 서피스 올리기) 비탈 끝선, 비탈선, 비탈 접속 서피스를 다시 계산합니다. EXPLODE를 사용하면 더 이상 따라 바뀌지 않는 일반 3D 폴리라인이 남으며, 내보내기에 쓸 수 있습니다. 명령 전체가 UNDO 한 단계입니다.
