---
summary: 선형을 따라 피처 라인을 만들고, 표고는 선형의 종단 중 하나에서 가져옵니다.
related: CREATEALIGNMENT, CREATEPROFILE, CREATEFEATURELINES, DRAWFEATURELINE
---

## 사용법
1. `Select an alignment <or press enter key to select from list>`: 선형을 지정하거나, Enter 키를 누르고 Select Alignment(선형 선택) 목록에서 선택합니다. 다른 종류의 객체를 지정하면 "선택한 객체의 유형은 선형이어야 합니다."라는 메시지가 표시됩니다.
2. **Create Feature Line from Alignment**(선형에서 피처 라인 만들기) 창에서 **Site**(사이트), **Name**(이름), **Style**(스타일), **Layer**(레이어)를 [`CREATEFEATURELINES`](CREATEFEATURELINES.md)와 같은 방법으로 설정하고, 다음 항목을 설정합니다:
   - **Profile**(종단): 표고를 가져올 선형의 종단입니다(각 종단이 종류 및 측점 범위와 함께 나열됩니다).
   - **Mid-ordinate distance**(중앙종거)(처음 값 0.1): 종단곡선을 따라, 점 사이의 현이 곡선에서 이 거리 안에 있도록 점을 촘촘하게 추가합니다.
   - **Weed points**(점 솎아내기): 기본적으로 켜져 있습니다. OK를 누른 뒤 **Weed Vertices**(정점 솎아내기)를 엽니다(이 명령에서는 각도 조건이 꺼져 있습니다).
3. **OK**(확인)을 누릅니다.

## 참고
- 피처 라인은 선형의 각 형상 점에 점을 둡니다. 곡선은 하나의 호로 유지되고, 완화곡선은 계산된 점을 따라갑니다.
- 종단의 PVI와 종단곡선을 따라 표고점을 추가하며, 호는 그 위치에서 여러 호로 나뉩니다.
- 종단이 없는 선형은 표고 0의 피처 라인이 됩니다.
- **Spiral tessellation factor**(완화곡선 분할 계수)와 **Create dynamic link to the alignment**(선형에 동적 링크 만들기)는 창에 표시되지만 아직 사용되지 않습니다. 이후 선형이 바뀌어도 피처 라인은 따라 바뀌지 않습니다.
