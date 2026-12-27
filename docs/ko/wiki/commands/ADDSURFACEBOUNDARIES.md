---
summary: 닫힌 폴리라인을 외부, 표시, 숨기기 또는 데이터 자르기 경계로 TIN 서피스에 추가합니다.
related: ADDSURFACEBREAKLINES, CREATESURFACE, CREATECROPSURFACE
ribbon: 토목(Civil) 탭 › 지반 데이터 작성(Create Ground Data) 패널 › 서피스(Surfaces)
---

## 사용법
1. `Select a TIN surface or press Enter for the newest empty one`: 서피스를 클릭합니다.
2. `Select a closed polyline to add as a boundary`: 폴리라인을 선택하고 Enter 키를 누릅니다.
3. Enter 키를 눌러 추가하거나, 다른 종류의 경계를 원하면 먼저 **Type**(유형)을 선택합니다.

## 옵션
| 유형 | 기능 |
|---|---|
| **Outer**(외부) | 경계 바깥쪽의 삼각형을 숨깁니다. |
| **Show**(표시) | 경계 안쪽의 삼각형을 표시합니다. 다른 경계가 숨긴 삼각형도 표시합니다. |
| **Hide**(숨기기) | 경계 안쪽의 삼각형을 숨깁니다. 예를 들어 건물 아래의 삼각형을 숨길 때 사용합니다. |
| **Data clip**(데이터 자르기) | 이 경계보다 나중에 추가하는 점과 브레이크라인 중 경계 바깥쪽에 있는 것을 제외합니다. |

**Non-destructive**(비파괴)는 외부, 표시 또는 숨기기 경계가 가로지르는 삼각형을 경계선을 따라 자릅니다. 이 옵션이 없으면 경계가 가로지르는 삼각형은 통째로 제외됩니다.

## 참고
- 서피스에 먼저 점이나 브레이크라인이 있어야 합니다. [`ADDSURFACEBREAKLINES`](ADDSURFACEBREAKLINES.md)를 참고하십시오.
- 실행 취소하면 경계가 다시 제거됩니다.
