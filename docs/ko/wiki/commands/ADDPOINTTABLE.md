---
summary: 선택한 COGO 점, 점, 폴리라인 정점의 좌표표(열: Point Number, Easting, Northing, Elevation, Description)를 배치합니다.
related: COUNTTABLE, TABLE, ID
---

## 사용법
1. COGO 점, POINT 객체 또는 폴리라인을 선택하고 Enter 키를 누릅니다. 아무것도 선택하지 않고 Enter 키를 누르면 모델 공간의 모든 COGO 점과 POINT를 나열합니다.
2. 표의 삽입점을 지정합니다.

## 참고
- COGO 점은 자체 번호와 원시 설명을 표시합니다. POINT 객체와 폴리라인 정점에는 찾은 순서대로 1, 2, 3… 번호를 매기며, 설명은 비어 있습니다.
- 폴리라인은 정점마다 한 행을 만듭니다. 2D 폴리라인의 정점은 폴리라인의 표고를 사용합니다.
- 좌표는 도면의 길이 정밀도(LUPREC)로 표시합니다.
- 표는 COUNTTABLE과 마찬가지로 현재 표 스타일을 사용합니다. 일반 표이므로 점이 이동해도 갱신되지 않습니다.
