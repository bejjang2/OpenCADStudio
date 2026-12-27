---
summary: 선택한 필지를 가로지르는 선형을 따라 도로 용지(right of way) 필지를 만듭니다.
related: CREATEPARCELFROMOBJECTS, CREATEPARCELBYLAYOUT, CREATEALIGNMENT
---

## 사용법
1. `Select parcels`: 자를 필지를 선택하고 Enter 키를 누릅니다.
2. **Create Right Of Way**(도로 용지 만들기) 창에서 다음을 설정합니다:
   - **Offset From Alignment**(선형에서 간격띄우기): 도로 용지선이 선형의 양쪽에서 떨어진 거리입니다(처음 값은 20 도면 단위).
   - **Cleanup at Parcel Boundaries**(필지 경계에서 정리): 도로 용지선이 필지의 경계와 만나는 곳의 모깎기 반지름과 정리 방법(Fillet(모깎기), Chamfer(모따기) 또는 None(없음))입니다.
   - **Cleanup at Alignment Intersections**(선형 교차점에서 정리): 두 선형이 만나는 곳에 적용하는 같은 설정입니다.
3. **OK**(확인)을 누릅니다.

## 참고
- 선택한 각 필지와, 같은 사이트에서 그 필지를 가로지르는 각 선형에 대해 양쪽 간격띄우기 위치에 필지 경계선을 추가합니다. 두 경계선 사이의 띠가 도로 용지 필지가 됩니다.
- 새 필지 경계선과 필지는 현재 레이어에 놓이고, 자른 필지의 스타일과 면적 레이블 스타일을 사용합니다.
- 간격띄우기는 양수여야 하며, 반지름은 음수가 아니어야 합니다.
- 선형은 필지와 같은 사이트에 있어야 합니다.
