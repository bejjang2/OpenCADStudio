# 객체 그리기

그리기 도구는 **Draw**(그리기) 탭의 **Draw**(그리기) 패널에 있습니다. 모든 도구는 명령으로도 실행할 수 있으며, 괄호 안은 별칭입니다. 프롬프트에는 각 단계의 옵션이 대괄호 안에 표시됩니다. 옵션의 대문자를 입력하거나 명령행에서 옵션을 클릭합니다.

점을 정확하게 지정하려면 [객체 스냅과 좌표 입력](Precision-Drawing.md)을 사용합니다.

## 선과 폴리라인

| | 도구 | 명령 | 결과 |
|---|---|---|---|
| <img src="../../../../assets/icons/line.svg" width="24" alt=""> | Line(선) | `LINE` (`L`) | 두 점마다 하나씩 만들어지는 개별 직선 세그먼트입니다. `Undo`는 마지막 세그먼트를 취소하고, Enter 키를 누르면 끝납니다. |
| <img src="../../../../assets/icons/polyline.svg" width="24" alt=""> | Polyline(폴리라인) | `PLINE` (`PL`) | 직선이나 곡선 세그먼트가 이어진 하나의 객체입니다. 원하면 폭을 지정할 수 있습니다. |
| <img src="../../../../assets/icons/line.svg" width="24" alt=""> | 3D Polyline(3D 폴리라인) | `3DPOLY` | 점마다 높이가 다를 수 있는, 서로 이어진 직선 세그먼트입니다. |
| <img src="../../../../assets/icons/xline.svg" width="24" alt=""> | Construction Line(구성선) | `XLINE` (`XL`) | 배치를 잡을 때 사용하는, 끝이 없는 선입니다. 옵션: **Hor**(수평), **Ver**(수직), **Ang**(각도), **Bisect**(이등분), **Offset**(간격띄우기). |
| <img src="../../../../assets/icons/ray.svg" width="24" alt=""> | Ray(광선) | `RAY` | 시작점에서 한쪽으로 끝없이 이어지는 선입니다. |
| | Multiline(여러 줄) | `MLINE` (`ML`) | 벽과 도로를 그릴 때 사용하는, 한 번에 그려지는 여러 평행선입니다. 스타일은 `MLSTYLE`에서 정합니다. |

**폴리라인 옵션.** 선 모드에서는 **Arc**(호)(호 그리기로 전환), **Close**(닫기), **Halfwidth**(반폭), **Length**(길이), **Undo**(실행 취소), **Width**(폭)을 사용할 수 있습니다. 호 모드에서는 **Angle**(각도), **CEnter**(중심), **Direction**(방향), **Radius**(반지름) 또는 **Second pt**(두 번째 점)으로 호를 지정할 수 있고, **Line**(선)을 선택하면 직선 세그먼트로 돌아갑니다. 시작 폭과 끝 폭을 다르게 지정하면 폭이 점차 변합니다.

## 원과 호

`CIRCLE` (`C`). 리본의 **Circle**(원) 목록에는 원을 정의하는 모든 방법이 있습니다:

| | 방법 |
|---|---|
| <img src="../../../../assets/icons/circle/circle_cr.svg" width="20" alt=""> | 중심과 반지름 |
| <img src="../../../../assets/icons/circle/circle_cd.svg" width="20" alt=""> | 중심과 지름 |
| <img src="../../../../assets/icons/circle/circle_2p.svg" width="20" alt=""> | 두 점: 지름의 양 끝 |
| <img src="../../../../assets/icons/circle/circle_3p.svg" width="20" alt=""> | 원 위의 세 점 |
| <img src="../../../../assets/icons/circle/circle_ttr.svg" width="20" alt=""> | 두 객체에 접하고 반지름을 지정 |
| <img src="../../../../assets/icons/circle/circle_ttt.svg" width="20" alt=""> | 세 객체에 접함 |

`ARC` (`A`). **Arc**(호) 목록에는 시작점(S), 중심(C), 끝점(E), 각도(A), 현 길이(L), 반지름(R), 방향(D)으로 호를 만드는 열한 가지 방법이 있습니다:

| | 방법 | | 방법 |
|---|---|---|---|
| <img src="../../../../assets/icons/arc/arc_3p.svg" width="20" alt=""> | 세 점 | <img src="../../../../assets/icons/arc/arc_csa.svg" width="20" alt=""> | 중심, 시작, 각도 |
| <img src="../../../../assets/icons/arc/arc_sce.svg" width="20" alt=""> | 시작, 중심, 끝 | <img src="../../../../assets/icons/arc/arc_csl.svg" width="20" alt=""> | 중심, 시작, 길이 |
| <img src="../../../../assets/icons/arc/arc_sca.svg" width="20" alt=""> | 시작, 중심, 각도 | <img src="../../../../assets/icons/arc/arc_sea.svg" width="20" alt=""> | 시작, 끝, 각도 |
| <img src="../../../../assets/icons/arc/arc_scl.svg" width="20" alt=""> | 시작, 중심, 길이 | <img src="../../../../assets/icons/arc/arc_sed.svg" width="20" alt=""> | 시작, 끝, 방향 |
| <img src="../../../../assets/icons/arc/arc_cse.svg" width="20" alt=""> | 중심, 시작, 끝 | <img src="../../../../assets/icons/arc/arc_ser.svg" width="20" alt=""> | 시작, 끝, 반지름 |
| <img src="../../../../assets/icons/arc/arc_cont.svg" width="20" alt=""> | 마지막 선이나 호에 접하여 계속 | | |

호는 시작점에서 반시계 방향으로 그려집니다. 끄는 동안 **Ctrl** 키를 누르고 있으면, 방향을 바꿀 수 있는 방법에서는 방향이 반대로 바뀝니다.

<img src="../../../../assets/icons/donut.svg" width="24" alt=""> `DONUT` (`DO`)은 채워진 고리를 그립니다. 안쪽 지름이 0이면 채워진 점이 됩니다.

## 타원

`ELLIPSE` (`EL`):

| | 방법 |
|---|---|
| <img src="../../../../assets/icons/ellipse/ellipse_ctr.svg" width="20" alt=""> | 중심을 지정한 다음 각 축의 끝을 지정 |
| <img src="../../../../assets/icons/ellipse/ellipse_axis.svg" width="20" alt=""> | 한 축의 양 끝을 지정한 다음 다른 축의 절반을 지정 |
| <img src="../../../../assets/icons/ellipse/ellipse_arc.svg" width="20" alt=""> | 타원형 호: 타원을 그린 다음 시작 각도와 끝 각도를 지정 |

## 직사각형과 다각형

<img src="../../../../assets/icons/shapes/rect.svg" width="24" alt=""> `RECTANG` (`REC`)은 닫힌 폴리라인 직사각형을 그립니다.

| | 방법 |
|---|---|
| <img src="../../../../assets/icons/shapes/rect.svg" width="20" alt=""> | 마주 보는 두 구석 |
| <img src="../../../../assets/icons/shapes/rect_rot.svg" width="20" alt=""> | 회전: 첫 번째 모서리를 임의의 각도로 지정한 다음 폭을 지정 |
| <img src="../../../../assets/icons/shapes/rect_cen.svg" width="20" alt=""> | 중심에서 그리기 |

첫 번째 구석을 지정하기 전에 **Chamfer**(모따기) 또는 **Fillet**(모깎기) 구석, **Elevation**(고도), **Thickness**(두께), 선의 **Width**(폭)을 설정할 수 있습니다. 첫 번째 구석을 지정한 뒤에는 두 번째 구석 대신 **Area**(면적), **Dimensions**(치수) 또는 **Rotation**(회전)으로 직사각형을 지정할 수 있습니다.

<img src="../../../../assets/icons/shapes/poly_i.svg" width="24" alt=""> `POLYGON` (`POL`)은 변이 3~1024개인 정다각형을 그립니다:

| | 방법 |
|---|---|
| <img src="../../../../assets/icons/shapes/poly_i.svg" width="20" alt=""> | 내접: 지정한 원 위에 꼭짓점이 놓임 |
| <img src="../../../../assets/icons/shapes/poly_c.svg" width="20" alt=""> | 외접: 지정한 원에 변이 접함 |
| <img src="../../../../assets/icons/shapes/poly_e.svg" width="20" alt=""> | 한 변의 양 끝으로 지정 |

## 스플라인과 곡선

<img src="../../../../assets/icons/spline.svg" width="24" alt=""> `SPLINE` (`SPL`)은 부드러운 곡선을 그립니다. 먼저 방법을 선택합니다. **Fit**(맞춤)은 클릭한 점을 곡선이 지나고, **Control vertices**(조정 정점)은 점이 곡선을 자기 쪽으로 끌어당깁니다(<img src="../../../../assets/icons/spline_cv.svg" width="20" alt=""> `SPLINECV`와 같음). 그린 뒤에는 `SPLINEDIT`나 그립으로 스플라인을 편집합니다.

<img src="../../../../assets/icons/helix.svg" width="24" alt=""> `HELIX`는 밑면 반지름, 윗면 반지름, 높이로 2D 나선이나 3D 나선을 그립니다. 스프링, 나사산, 스윕 경로에 사용합니다.

`SKETCH`는 마우스를 움직이는 대로 자유형 선을 기록합니다.

## 점

<img src="../../../../assets/icons/point.svg" width="24" alt=""> `POINT` (`PO`)는 점 객체를 배치합니다. <img src="../../../../assets/icons/multipoint.svg" width="24" alt=""> **Multiple Points**(여러 점)은 Esc 키를 누를 때까지 점을 계속 배치합니다. 점의 모양은 `PTYPE`(또는 `PDMODE`와 `PDSIZE`)으로 설정합니다.

<img src="../../../../assets/icons/divide.svg" width="24" alt=""> `DIVIDE` (`DIV`)는 객체를 같은 길이로 나누는 위치에 점이나 블록을 배치하고, `MEASURE` (`ME`)는 일정한 거리마다 배치합니다.

## 영역, 경계, 마스크

| | 도구 | 명령 | 결과 |
|---|---|---|---|
| <img src="../../../../assets/icons/boundary.svg" width="24" alt=""> | Boundary(경계) | `BOUNDARY` (`BO`) | 안쪽을 클릭한 영역을 둘러싸는 닫힌 폴리라인 또는 영역(REGION)입니다. |
| <img src="../../../../assets/icons/region.svg" width="24" alt=""> | Region(영역) | `REGION` | 닫힌 도형으로 만든 평평한 면적 객체입니다. Union(합집합), Subtract(차집합), Intersect(교집합)로 결합할 수 있습니다. |
| <img src="../../../../assets/icons/wipeout.svg" width="24" alt=""> | Wipeout(가리기) | `WIPEOUT` (`WO`) | 뒤에 있는 것을 가리는 다각형입니다. 문자 아래를 깨끗하게 비울 때 사용합니다. |
| <img src="../../../../assets/icons/revcloud.svg" width="24" alt=""> | Revision Cloud(구름형 수정 기호) | `REVCLOUD` | 변경된 곳을 표시하는 구름 모양 외곽선입니다. 직사각형, 다각형 또는 프리핸드로 그리며, 호 길이를 설정할 수 있습니다. |
| <img src="../../../../assets/icons/reviewnote.svg" width="24" alt=""> | Review Note(검토 노트) | `REVIEWNOTE` | 한 점에 남기는 검토자의 의견입니다. 작은 노트로 표시되며 플롯되지 않습니다. |
| | 2D Solid(2D 솔리드) | `SOLID` | 채워진 삼각형 또는 사각형입니다. |

## 해치

해치, 솔리드 채우기, 그라데이션은 별도의 페이지에서 설명합니다: [해치와 채우기](Hatches-and-Fills.md).

## 그리는 동안의 객체 특성

새 객체에는 Draw(그리기) 탭의 **Properties**(특성) 패널에 표시된 현재 레이어, 색상, 선종류, 선가중치, 투명도가 적용됩니다. 그리기 전에 설정하거나, 그린 뒤에 객체를 변경합니다. [레이어와 객체 특성](Layers-and-Properties.md)을 참고하십시오.
