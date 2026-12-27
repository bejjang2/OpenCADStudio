---
summary: 현재 뷰에 그린 직사각형, 다각형 또는 원으로 포인트 클라우드를 자르고, 그 안쪽 또는 바깥쪽의 점을 유지합니다.
related: POINTCLOUDUNCROP, POINTCLOUDMANAGER, POINTCLOUDATTACH
---

## 사용법
1. `Select point cloud:`에서 포인트 클라우드를 선택합니다.
2. `Specify first corner point or [Polygon/Circular]:`에서 직사각형의 첫 번째 구석을 지정하거나 옵션을 입력합니다.
3. `Specify other corner point:`에서 반대 구석을 지정합니다.
4. `Keep points inside or outside? [Inside/Outside] <Inside>:`에서 `I` 또는 `O`를 입력하거나, Enter 키를 눌러 기본값을 사용합니다.

다각형은 첫 번째 점을 지정한 후 다음 점들을 지정하고, Enter 키를 눌러 닫습니다(점이 세 개 이상 필요). 원은 중심을 지정한 다음 점을 지정하거나 반지름을 입력합니다. 반지름은 길이입니다. 단위 이름을 붙이면 변환되고(`1cm`), 산술식도 사용할 수 있습니다(`=5*2`).

## 옵션
| 옵션 | 기능 |
|---|---|
| **Polygon**(다각형) (`P`) | 다각형 자르기 경계를 그립니다. |
| **Circular**(원형) (`C`) | 원형 자르기 경계를 그립니다. |
| **Undo**(실행 취소) (`U`) | 다각형을 그리는 동안 마지막 점을 제거합니다. |
| **Invert**(반전) (`I`) | 기존 자르기를 모두 반전하여 숨겨져 있던 부분을 표시합니다. 클라우드에 자르기가 있을 때만 표시됩니다. |
| **Remove last**(마지막 항목 제거) (`R`) | 가장 최근의 자르기를 제거합니다. 클라우드에 자르기가 있을 때만 표시됩니다. |
| **ON** / **OFF** | 자르기를 제거하지 않고 그 효과를 표시하거나 숨깁니다. 클라우드에 자르기가 있을 때만 표시됩니다. |
| **Inside**(안쪽) (`I`) / **Outside**(바깥쪽) (`O`) | 새 경계 안쪽 또는 바깥쪽의 점을 유지합니다. 마지막 선택이 다음 기본값이 됩니다. |

## 참고
- 경계는 뷰 평면에 그려지고 뷰 방향을 따라 이어지므로, 측면 뷰에서 만든 자르기는 그 측면에서 클라우드를 관통하여 자릅니다.
- 자르기는 누적됩니다. 새 자르기는 이전 자르기 위에 적용되며, 자르기를 추가하면 자르기가 다시 표시됩니다.
- 포인트 클라우드만 선택하면 도면 영역 오른쪽 가장자리의 도구막대에 직사각형, 다각형, 원형 자르기(Rectangular, Polygonal, Circular Crop), 자르기 표시(Show Cropping), 자르기 반전(Invert Cropping), 모든 자르기 제거(Remove All Cropping)가 나타납니다.
- 모든 자르기를 한 번에 제거하려면 [`POINTCLOUDUNCROP`](POINTCLOUDUNCROP.md)을 사용합니다.
