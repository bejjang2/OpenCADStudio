---
summary: 필지 경계선의 세그먼트 하나에 레이블을 추가합니다.
related: CREATEPARCELBYLAYOUT, CREATEPARCELFROMOBJECTS, ADDPARCELTABLE
---

## 사용법
1. `Select a lot line to label`.
2. `Specify the label position`: 레이블 문자를 놓을 위치입니다.
3. `Press Enter to add the label or [Segment/Fraction]`: Enter 키를 누르거나, 먼저 옵션을 설정합니다.

| 옵션 | 설정 내용 |
|---|---|
| **Segment**(세그먼트) | 레이블이 속할 필지 경계선의 세그먼트이며, 0(기본값)부터 셉니다. 0 이상의 정수입니다. |
| **Fraction**(비율) | 세그먼트를 따라 레이블이 고정되는 위치이며, 0 이상 1 미만입니다. 지정하지 않으면 중간인 0.5입니다. |

## 참고
- 레이블은 도면의 처음 두 레이블 스타일을 사용합니다. 레이블 스타일이 없는 도면에는 "Label Style 1"과 "Label Style 2"가 만들어집니다. 레이블은 현재 레이어에 놓입니다.
- 필지 창에서도 새 필지 경계선마다 세그먼트 레이블을 추가할 수 있습니다(**Automatically add segment labels**(세그먼트 레이블 자동 추가)).
