---
summary: 종단 뷰의 종단에 측점 레이블 또는 종단곡선 레이블 그룹을 추가합니다.
related: CREATEPROFILE, CREATEPROFILEVIEW, ADDALIGNMENTLABELGROUP
---

## 사용법
1. `Select a profile to label`.
2. `Select the profile view to label it in`.
3. `Press Enter to add the label group or [Kind]`: Enter 키를 누르거나, 먼저 `K`를 입력하고 종류를 선택합니다(이름의 일부를 입력하거나, `?`를 입력해 목록을 표시합니다):
   - **Stations**(측점, 기본값) 또는 **Minor stations**(보조 측점): 종단의 측점에 레이블을 넣습니다.
   - **Horizontal geometry points**(평면 형상 점): 선형의 형상이 바뀌는 곳에 레이블을 넣습니다.
   - **Sag curves**(오목 곡선) 또는 **Crest curves**(볼록 곡선): 해당 종류의 종단곡선에 레이블을 넣습니다.

## 참고
- 그룹은 도면의 첫 번째 레이블 그룹 스타일을 사용합니다. 스타일이 없는 도면에는 "Label Group"이라는 스타일을 만듭니다. 그룹은 현재 레이어에 놓입니다.
