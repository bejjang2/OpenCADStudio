---
summary: 도면의 모든 블록을 개수와 함께 나열하는 Count(개수) 팔레트를 엽니다.
related: COUNT, COUNTLISTCLOSE, COUNTAREA, COUNTTABLE, COUNTFIELD
ribbon: 보기(View) 탭 › 팔레트(Palettes) 패널
---

## 사용법
1. `COUNTLIST`를 실행합니다. Count(개수) 팔레트가 열립니다.
2. 목록에서 블록을 클릭하여 개수를 셉니다. 도면이 개수 세기 모드로 전환됩니다.

## 팔레트
| 컨트롤 | 기능 |
|---|---|
| **Search**(검색) | 이름으로 목록을 필터링합니다. |
| **Name**(이름) / **Count**(개수) 머리글 | 목록을 이름 또는 개수로 정렬합니다. |
| 행 메뉴 | **Review Count Details**(개수 세부 정보 검토), **Insert Count Field**(개수 필드 삽입)을 선택하거나, 행을 **Layer**(레이어), **Scale**(축척) 또는 **Mirror State**(대칭 상태)별로 펼칩니다. |
| **Count in a specified area**(지정한 영역에서 개수 세기) | [`COUNTAREA`](COUNTAREA.md)를 실행합니다. |
| **Create Table**(표 만들기) | 포함할 블록을 체크한 다음 **Insert**(삽입)을 클릭하고 점을 지정하여 개수 표를 배치합니다. |

블록의 개수를 세는 동안 팔레트에는 해당 개수와 **Match Layer**(레이어 일치), **Match Scale**(축척 일치), **Match Mirror State**(대칭 상태 일치) 확인란, 그리고 겹친 객체를 나열하는 **Count Error Report**(개수 오류 보고서)가 표시됩니다. 객체를 클릭하면 도면에서 표시됩니다. **Back to List**(목록으로 돌아가기)는 목록으로 되돌아갑니다.

## 참고
- 웹 앱에서는 팔레트가 별도의 창으로 열리지 않고 화면 가운데에 떠 있습니다.
