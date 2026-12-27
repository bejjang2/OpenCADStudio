---
summary: 선, 호, 폴리라인을 필지 경계선과 그 경계선이 둘러싸는 필지로 변환합니다. 창에서 사이트, 스타일, 레이어, 레이블을 설정합니다.
related: CREATEPARCEL, CREATEPARCELBYLAYOUT, CREATEPARCELROW, ADDPARCELSEGMENTLABEL, ADDPARCELTABLE
---

## 사용법
1. `Select lines, arcs, or polylines to convert into parcels or [Xref]`: 객체를 선택하고 Enter 키를 누릅니다. **Xref**(외부 참조)를 사용하면 부착된 참조 안의 객체를 하나씩 선택합니다(`Select from XREF`).
2. **Create Parcels - From objects**(필지 만들기 - 객체에서) 창에서 다음을 설정합니다:
   - **Site**(사이트): 처음에는 도면의 마지막 사이트입니다(사이트가 없는 도면에서는 새 `Site 1`). 옆의 버튼으로 새 사이트를 만들거나(Site Properties(사이트 특성)가 열림) 지정한 객체의 사이트를 사용할 수 있습니다.
   - **Parcel style**(필지 스타일): 메뉴에서 스타일을 만들거나 복사하거나 편집하거나, 도면에서 선택할 수도 있습니다.
   - **Parcel layer**(필지 레이어)와 **Parcel segment layer**(필지 세그먼트 레이어): 없는 레이어는 새로 만듭니다.
   - **Area label style**(면적 레이블 스타일)과, 선 및 곡선 세그먼트 레이블 스타일을 지정하는 **Automatically add segment labels**(세그먼트 레이블 자동 추가)입니다.
   - **Erase existing entities**(기존 객체 지우기)(켜짐): 변환한 뒤 선택한 객체를 지웁니다.
3. **OK**(확인)을 누릅니다.

## 참고
- 필지 경계선이 둘러싸는 모든 영역이 필지가 됩니다. 한 사이트에 있는 선은 서로 영향을 주므로, 새 선이 기존 필지를 나눌 수 있습니다.
- 폴리라인의 호는 호로 유지되며, 닫힌 폴리라인은 닫힌 필지 경계선이 됩니다.
- **Xref**로 객체를 선택하면 그 전에 선택한 객체는 제외됩니다. 참조의 객체는 지워지지 않으며, 이 경우 지우기 스위치도 표시되지 않습니다.
- 세그먼트 레이블을 자동으로 추가하면, 필지 경계선에서 다른 새 선과의 교차점 사이에 있는 조각마다 가운데에 레이블을 붙입니다.
- 전체 변환은 실행 취소 한 단계로 처리됩니다.
