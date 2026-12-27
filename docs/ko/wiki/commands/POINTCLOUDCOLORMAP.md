---
summary: 강도 또는 고도에 따라 포인트 클라우드에 색상을 입히는 데 사용하는 색상 구성표와 범위를 편집하는 포인트 클라우드 색상 맵 대화상자를 엽니다.
related: POINTCLOUDSTYLIZE, POINTCLOUDMANAGER, POINTCLOUDATTACH
---

## 사용법
1. `Select point cloud or [None] <None>:`에서 포인트 클라우드를 선택하거나, Enter 키를 눌러(또는 `N`을 입력하여) 도면의 기본 구성표를 편집합니다.
2. 포인트 클라우드 색상 맵 대화상자가 열립니다. 원하는 대로 변경합니다.
3. **OK**(확인)을 클릭하거나, 대화상자를 열어 두려면 **Apply**(적용)을 클릭합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **None**(없음) (`N`) | 포인트 클라우드 없이 도면의 색상 구성표만 편집하도록 대화상자를 엽니다. |

## 대화상자
| 영역 | 기능 |
|---|---|
| **Intensity**(강도) / **Elevation**(고도) 탭 | 편집할 색상 표시 방식을 선택합니다. 분류(Classification) 탭은 표시되지만 사용할 수 없습니다. |
| **Color scheme**(색상 구성표) | 구성표를 선택합니다. **New**(새로 만들기), **Rename**(이름 바꾸기), **Delete**(삭제)로 구성표를 관리합니다. **Number of colors**(색상 수)를 설정하고, **Display as gradient**(그라데이션으로 표시)로 그라데이션 표시 여부를 설정합니다. |
| **Range of colorized points**(색상을 입힐 점의 범위) | 강도: **Maximum intensity**(최대 강도)와 **Minimum intensity**(최소 강도). 고도: **Apply to extents of point cloud**(포인트 클라우드 범위에 적용), 또는 **Maximum elevation**(최대 고도), **Minimum elevation**(최소 고도), **Interval height**(간격 높이). **Out of range points**(범위를 벗어난 점)은 범위 밖의 점을 표시하는 방법을 설정합니다. |
| **Make stylization current**(스타일화를 현재로 설정) | 클라우드를 열려 있는 탭의 색상 표시 방식으로 전환합니다. |

## 참고
- 고도 입력란과 간격 높이에는 단위 이름과 산술식이 있는 길이를 도면 단위로 입력할 수 있고, 강도 입력란에는 0부터 100까지의 정수를 입력합니다. 내용을 해석할 수 없는 입력란은 테두리가 빨간색으로 표시됩니다.
- 범위 필드는 포인트 클라우드를 선택했을 때만 편집할 수 있습니다.
- 구성표는 도면에 속하므로, 구성표를 변경하면 그 구성표를 사용하는 모든 포인트 클라우드가 다시 그려집니다.
- 확인과 적용은 각각 한 번에 실행 취소할 수 있습니다.
