---
summary: 피처 라인, 폴리라인 또는 3D 폴리라인을 간격띄우기해 피처 라인을 만듭니다. 표고 차, 경사(%), 비탈 또는 지정한 표고로 높이거나 낮춥니다.
related: DRAWFEATURELINE, CREATEFEATURELINES, EDITFEATURELINE
---

## 사용법
1. 명령행에 `Offset layer = Source`(또는 `Current`)가 표시됩니다.
2. `Specify offset distance or [Through/Layer]`: 거리를 입력하거나(마지막 값이 기본값입니다) 다음 옵션을 사용합니다:
   - **Through**(통과점): 간격띄우기한 선이 4단계에서 지정하는 점을 지납니다.
   - **Layer**(레이어): `Specify the offset layer [Source/Current]`에서 새 선을 원본 객체의 레이어에 둘지 현재 레이어에 둘지 정합니다.
3. `Select an object to offset`: 피처 라인, 2D 폴리라인 또는 3D 폴리라인을 선택합니다. 도면에 이름이 있는 피처 라인이 있으면 **Name**(이름)을 사용해 Select Feature Line 목록에서 고를 수 있습니다.
4. `Specify side to offset or [Multiple]`(또는 `Specify through point`): 간격을 띄울 쪽의 점을 지정합니다. 움직이는 동안 간격띄우기 결과가 표시됩니다. **Multiple**(다중)은 Enter 키를 누를 때까지 쪽을 지정하는 점마다 하나씩, 같은 객체를 여러 번 간격띄우기합니다.
5. `Specify elevation difference or [Grade/Slope/Elevation/Variable]`: 간격띄우기한 선의 표고를 원본에서 구하는 방법을 정합니다:
   - **Difference**(차이): 각 점의 표고는 원본 점의 표고에 입력한 값을 더한 값입니다.
   - **Grade**(경사, 퍼센트) 또는 **Slope**(비탈, 수평 대 수직)을 간격띄우기 거리에 적용합니다.
   - **Elevation**(표고): 모든 점을 입력한 표고로 설정합니다.
   - **Variable**(가변): 점마다 차례로 표고 차를 묻습니다.
6. 새 선이 기록되고, 명령이 다음 객체를 요청합니다. Enter 키를 눌러 끝냅니다.

## 참고
- 선은 평행하게, 호는 동심으로 간격띄우기합니다. 모서리는 간격띄우기한 선이 만나는 곳입니다.
- 피처 라인을 간격띄우기한 선은 원본의 사이트에 원본의 스타일로 만들어집니다. 폴리라인을 간격띄우기한 선은 사이트에 속하지 않고 스타일도 없습니다. 새 선에는 이름이 없습니다.
- 거리, 레이어 선택, 높이 지정 방식과 그 값은 세션 동안 다음 실행을 위해 유지됩니다.
- "Unable to offset the object."는 그 거리로는 간격띄우기를 할 수 없다는 뜻입니다.
