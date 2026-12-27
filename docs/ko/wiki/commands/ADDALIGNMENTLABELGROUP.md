---
summary: 선형을 따라 측점 레이블 또는 형상 점 레이블 그룹을 추가합니다.
related: CREATEALIGNMENT, ADDPROFILELABELGROUP, ADDSTATIONEQUATIONS
---

## 사용법
1. `Select an alignment to label`.
2. `Press Enter to add the label group or [Kind/Increment]`: Enter 키를 누르거나, 먼저 옵션을 설정합니다:

| 옵션 | 설정 내용 |
|---|---|
| **Kind**(종류) | Major stations(주 측점, 기본값), Minor stations(보조 측점), Geometry points(형상 점) 중 하나입니다(이름의 일부를 입력하거나, `?`를 입력해 목록을 표시합니다). |
| **Increment**(증분) | 레이블 사이의 거리입니다(지정하지 않으면 25). 양수여야 합니다. |

## 참고
- **Major stations**(주 측점): 선형의 시작점, 선형을 따라 매 증분 위치, 끝점에 레이블을 하나씩 넣습니다.
- **Minor stations**(보조 측점): 시작점부터 매 증분 위치에 레이블을 넣습니다.
- **Geometry points**(형상 점): 각 형상 점(시작점, 끝점, 그 사이의 점)에 레이블을 하나씩 넣습니다. 증분은 사용하지 않습니다.
- 그룹은 도면의 첫 번째 레이블 그룹 스타일을 사용합니다. 스타일이 없는 도면에는 "Label Group"이라는 스타일을 만듭니다. 그룹은 현재 레이어에 놓입니다.
