---
summary: 선, 호, 폴리라인을 피처 라인으로 변환합니다. 창에서 사이트, 이름, 스타일, 레이어, 표고, 솎아내기를 설정합니다.
related: DRAWFEATURELINE, CREATEFEATURELINE, CREATEFEATURELINEFROMALIGN, EDITFEATURELINE, CREATESITE
---

## 사용법
1. `Select lines, arcs, polylines or 3d polylines to convert to feature lines or [Xref]`: 객체를 선택하고 Enter 키를 누릅니다.
2. **Create Feature Lines**(피처 라인 만들기) 창에서 다음을 설정합니다:
   - **Site**(사이트): 기존 사이트, `<None>`, 또는 목록 옆의 버튼으로 만드는 새 사이트입니다(새 사이트의 Site Properties(사이트 특성)가 열립니다).
   - **Name**(이름): 기본적으로 꺼져 있습니다. 켜면 이름 템플릿(처음 값 `Feature <[Next Counter(CP)]>`)으로 선의 이름을 정합니다. 버튼을 누르면 번호 스타일, 시작 번호, 증분이 있는 Name Template(이름 템플릿)이 열립니다.
   - **Style**(스타일): 기본적으로 꺼져 있습니다(스타일 없음). 켜면 선택한 피처 라인 스타일을 사용합니다.
   - **Layer**(레이어): 지정한 레이어, 현재 레이어, 또는 각 객체 자체의 레이어입니다.
   - **Conversion options**(변환 옵션): **Erase existing entities**(기존 객체 지우기)(켜짐), **Assign elevations**(표고 지정), **Weed points**(점 솎아내기)입니다.
3. **OK**(확인)을 누릅니다. **Assign elevations**를 켜면 다음으로 **Assign Elevations**(표고 지정) 창이 열리고, **Weed points**를 켜면 그다음에 **Weed Vertices**(정점 솎아내기)가 열립니다.

## 표고 지정(Assign Elevations)
- **Elevation**(표고): 모든 점에 이 표고를 적용합니다. 3D 폴리라인은 자체 표고를 유지합니다.
- **From surface**(서피스에서)(도면에 서피스가 있을 때 사용할 수 있으며, 이 경우 처음에 선택되어 있음): 모든 점에 서피스의 표고를 적용합니다. **Insert intermediate grade break points**(중간 경사 변화점 삽입)은 직선 세그먼트가 서피스의 삼각형 모서리를 가로지르는 곳마다 점을 추가합니다. **Relative elevation to surface**(서피스 기준 상대 표고)는 입력한 값을 서피스의 표고에 더합니다.
- **From gradings**(정지에서)는 아직 사용할 수 없습니다.

## 정점 솎아내기(Weed Vertices)
형상에 별 영향을 주지 않는 점을 제거합니다. 점에서 꺾이는 각도가 **Angle**(각도)보다 작고, 그 점을 제거해서 생기는 세그먼트가 **Length**(길이)보다 길지 않으면 점을 제거합니다. **3D distance**(3D 거리)는 앞에서 남긴 점과의 거리가 이 값보다 가까운 점을 제거합니다. 제목에는 이 조건으로 제거되는 정점의 수가 표시됩니다. 호의 끝점은 유지됩니다.

## 참고
- 객체마다 피처 라인 하나를 만듭니다. 폴리라인의 호는 호로 유지되며, 닫힌 폴리라인은 닫힌 피처 라인이 됩니다.
- 명령행에 추가된 피처 라인의 수와 추가된 사이트가 표시됩니다.
- 프롬프트에 **Xref**(외부 참조) 옵션이 나오지만, 이 명령은 참조 안에서 선택한 객체를 아직 사용하지 않습니다.
- [`CREATEFEATURELINE`](CREATEFEATURELINE.md)은 창 없이 객체를 바로 변환합니다.
