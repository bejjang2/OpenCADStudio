---
summary: 선택한 필지의 면적표(열: Parcel, Area, Perimeter, Points)를 배치합니다.
related: ADDPOINTTABLE, CREATEPARCELBYLAYOUT, ADDPARCELSEGMENTLABEL
---

## 사용법
1. 필지를 선택하고 Enter 키를 누릅니다. 아무것도 선택하지 않고 Enter 키를 누르면 모델 공간의 모든 필지를 나열합니다.
2. 표의 삽입점을 지정합니다.

## 참고
- **Parcel**(필지)는 필지의 면적 레이블에 표시되는 필지 이름입니다.
- **Area**(면적)과 **Perimeter**(둘레)는 필지의 윤곽선에서 도면 단위로 측정하며, 도면의 길이 정밀도(LUPREC)를 따릅니다. 호로 된 변은 현을 따라 측정합니다.
- **Points**(점)은 필지의 모서리에 있는 COGO 점의 번호를 필지 둘레 순서대로 나열합니다. 연속된 번호는 범위로 줄여 씁니다(`1,2,3-12,31`).
- 표는 ADDPOINTTABLE과 마찬가지로 현재 표 스타일을 사용합니다. 일반 표이므로 필지가 바뀌어도 갱신되지 않습니다.
- 이 명령은 Civil 탭의 **Parcel**(필지) 목록에도 있습니다.
