---
summary: 선, 폴리라인, 3D 폴리라인, 피처 라인을 TIN 서피스에 브레이크라인으로 추가합니다. 빈 서피스에도 추가할 수 있습니다.
related: CREATESURFACE, ADDSURFACEBOUNDARIES, SURFACEADDPOINT
ribbon: 토목(Civil) 탭 › 지반 데이터 작성(Create Ground Data) 패널 › 서피스(Surfaces)
---

## 사용법
1. `Select a TIN surface or press Enter for the newest empty one`: 서피스를 클릭하거나, Enter 키를 눌러 [`CREATESURFACE`](CREATESURFACE.md)로 방금 만든 서피스를 사용합니다. 빈 서피스는 화면에 그려지는 것이 없어 클릭할 수 없습니다.
2. `Select lines, polylines or feature lines to add as breaklines`: 객체를 선택하고 Enter 키를 누릅니다.
3. Enter 키를 눌러 추가하거나, 다른 종류의 브레이크라인을 원하면 먼저 **Type**(유형)을 선택합니다.

서피스는 선의 정점을 받아들이며, 서피스의 삼각형은 이 선을 가로지르지 않습니다.

## 옵션
| 유형 | 기능 |
|---|---|
| **Standard**(표준) | 선 자체의 표고를 사용합니다. |
| **Proximity**(근접) | 각 정점은 가장 가까운 서피스 점의 표고를 사용합니다. |
| **Non-destructive**(비파괴) | 선을 따라 서피스를 자르되 서피스의 모양은 그대로 둡니다. |

## 참고
- 2D 폴리라인은 모든 정점의 표고가 하나이고, 선과 3D 폴리라인은 정점마다 표고가 있습니다. 표고 0에 그린 선은 평평한 서피스를 만들므로, 먼저 [`CHANGEELEVATION`](CHANGEELEVATION.md) 등으로 표고를 설정하십시오.
- 등고선도 사용할 수 있습니다. 해당 표고에 있는 폴리라인을 표준 브레이크라인으로 추가합니다.
- 실행 취소하면 브레이크라인이 다시 제거됩니다.
