---
summary: 코리더의 피처 라인을 직접 선택하거나, 코리더별로, 또는 다각형 안에서 골라 피처 라인으로 추출합니다.
related: CREATECORRIDOR, CREATEFEATURELINES, CORRIDOREXTRACTSURFACES
---

## 사용법
1. `Select corridor feature lines or [All/by Regions/within Polygon]`: 코리더 피처 라인을 하나씩 선택하고 Enter 키를 누릅니다. 또는 다음 옵션을 사용합니다:
   - **All**(모두): 도면에 있는 모든 코리더의 모든 피처 라인입니다.
   - **by Regions**(구간별): `Select corridor regions or [All/within Polygon/Feature line]`에서 코리더를 선택하면 선택한 코리더마다 모든 피처 라인을 추출합니다.
   - **within Polygon**(다각형 안): `Select polygons: or [All/by Region/Feature line]`에서 닫힌 폴리라인을 선택하면 코리더 피처 라인 중 그 안에 있는 부분만 추출합니다.
2. **Extract Corridor Feature Lines**(코리더 피처 라인 추출) 창에 찾은 피처 라인이 코드별로 구간 수와 함께 표시됩니다. 추출할 항목을 선택하고 각각의 **Site**(사이트), **Style**(스타일), **Layer**(레이어)를 설정합니다(처음 값은 `<None>`, 코드의 스타일, 피처 라인 레이어입니다).
3. **Extract**(추출)을 누릅니다.

## 참고
- 코리더 피처 라인의 각 구간은 별도의 피처 라인이 되며, 코리더의 점을 직선 세그먼트로 잇습니다.
- 추가된 각 피처 라인과 그 코드가 명령행에 표시됩니다.
- 코리더가 없는 도면에서는 "There are no corridors in the current drawing."이 표시되고 명령이 끝납니다.
- 이미 선택한 피처 라인을 다시 선택하면 "No new feature line selected"와 지금까지의 합계가 표시됩니다. 아무것도 선택하지 않고 Enter 키를 누르면 명령이 끝납니다.
- **Join feature lines in adjacent regions**(인접 구간의 피처 라인 결합)과 **Settings**(설정)(동적 링크, 다듬기, 이름 템플릿, 코드 세트 스타일)은 표시되지만 아직 적용되지 않습니다. 추출된 피처 라인은 이름이 없고 결합되지 않으며 코리더를 따라가지 않습니다.
