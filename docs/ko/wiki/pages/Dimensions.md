# 치수

치수는 도면을 측정하고 그 값을 표시합니다. 치수는 치수보조선, 화살표가 있는 치수선, 문자로 이루어집니다. 치수는 기본적으로 **연관** 치수입니다. 측정한 객체의 점에 연결되어 있어서 객체가 이동하거나 변경되면 치수도 업데이트됩니다.

치수 도구는 **Annotate**(주석) 탭의 **Dimensions**(치수) 패널에 있습니다.

## 치수의 종류

| | 종류 | 명령 | 측정 내용 |
|---|---|---|---|
| <img src="../../../../assets/icons/dim_linear.svg" width="24" alt=""> | Linear(선형) | `DIMLINEAR` (`DLI`) | 수평 또는 수직 거리입니다. |
| <img src="../../../../assets/icons/dim_aligned.svg" width="24" alt=""> | Aligned(정렬) | `DIMALIGNED` (`DAL`) | 두 점을 잇는 방향과 평행하게 잰 실제 거리입니다. |
| <img src="../../../../assets/icons/dim_angular.svg" width="24" alt=""> | Angular(각도) | `DIMANGULAR` (`DAN`) | 두 선 사이의 각도, 호의 각도 또는 세 점이 이루는 각도입니다. |
| <img src="../../../../assets/icons/dim_radius.svg" width="24" alt=""> | Radius(반지름) | `DIMRADIUS` (`DRA`) | 원이나 호의 반지름입니다. |
| <img src="../../../../assets/icons/dim_diameter.svg" width="24" alt=""> | Diameter(지름) | `DIMDIAMETER` (`DDI`) | 원이나 호의 지름입니다. |
| <img src="../../../../assets/icons/dim_jog.svg" width="24" alt=""> | Jogged(꺾기) | `DIMJOGGED` (`DJO`) | 중심이 멀리 있는 큰 호의 반지름입니다. |
| | Arc Length(호 길이) | `DIMARC` | 호를 따라 잰 길이입니다. |
| <img src="../../../../assets/icons/dim_ordinate.svg" width="24" alt=""> | Ordinate(세로좌표) | `DIMORDINATE` (`DOR`) | UCS 원점에서 점까지의 X 또는 Y 거리입니다. |
| <img src="../../../../assets/icons/dim_baseline.svg" width="24" alt=""> | Baseline(기준선) | `DIMBASELINE` (`DBA`) | 마지막 치수와 같은 첫 번째 점에서 시작하는 치수를 더 작성합니다. |
| <img src="../../../../assets/icons/dim_continue.svg" width="24" alt=""> | Continue(연속) | `DIMCONTINUE` (`DCO`) | 앞 치수가 끝난 곳에서 다음 치수가 시작하는 연속된 치수입니다. |
| <img src="../../../../assets/icons/qdim.svg" width="24" alt=""> | Quick Dimension(신속 치수) | `QDIM` | 여러 객체의 치수를 한 번에 작성합니다. |

`DIM`은 명령 하나로 이 치수를 모두 작성합니다. 객체 위에 커서를 놓으면 그 객체에 맞는 치수(선에는 선형, 호에는 반지름, 두 선 사이에는 각도)를 제안하며, 클릭하면 배치됩니다.

## 치수 배치

1. 명령을 시작합니다.
2. 두 점을 지정하거나(객체 스냅 사용), Enter 키를 누르고 객체를 선택합니다.
3. 커서를 움직여 치수선의 위치를 정하고 클릭합니다.

마지막으로 클릭하기 전에 **Mtext**(여러 줄 문자)나 **Text**(문자)를 입력하여 문자를 변경하거나, **Angle**(각도)를 입력하여 문자를 회전할 수 있습니다. 문자에서 `<>`는 측정값을 나타냅니다. `<> TYP`라고 입력하면 "25 TYP"로 표시됩니다.

## 치수 편집

- 그립을 끕니다. 문자 그립은 문자를, 선 그립은 치수선을, 치수보조선 그립은 측정한 점을 이동합니다.
- 문자를 두 번 클릭하면 그 자리에서 편집할 수 있습니다.
- `DIMTEDIT`는 문자를 이동하거나 회전합니다. `DIMEDIT` (`DED`)는 여러 치수의 문자, 기울기 각도 또는 위치를 변경합니다.
- <img src="../../../../assets/icons/dim_space.svg" width="24" alt=""> `DIMSPACE`는 평행한 치수 사이의 간격을 같게 만듭니다.
- <img src="../../../../assets/icons/dim_break.svg" width="24" alt=""> `DIMBREAK`는 치수선과 치수보조선이 다른 객체와 교차하는 곳을 끊습니다.
- `DIMJOGLINE`은 선형 치수의 치수선에 꺾기를 추가합니다.
- `DIMINSPECT`는 검사 프레임을 추가합니다.
- `DIMREASSOCIATE`는 치수를 다시 객체에 연결하고, `DIMDISASSOCIATE`는 연결을 끊습니다.
- `DIMOVERRIDE`는 스타일을 변경하지 않고 치수의 설정 하나를 변경합니다.

## 중심 표식과 중심선

| | 도구 | 명령 | 그리는 내용 |
|---|---|---|---|
| | Center Mark(중심 표식) | `CENTERMARK` | 원이나 호의 중심을 지나는 연관 십자와 선입니다. |
| | Centerline(중심선) | `CENTERLINE` | 두 선 사이의 연관 중심선입니다. |
| | Simple centre cross(단순 중심 십자) | `DIMCENTER` (`DCE`) | 중심에 선 두 개로 그린 단순한 십자입니다. 나중에 원을 변경해도 따라 바뀌지 않습니다. |

연관 중심 표식과 연관 중심선은 원이나 선이 변경되면 따라 바뀝니다.

## 치수 스타일

<img src="../../../../assets/icons/dim_style.svg" width="24" alt=""> `DIMSTYLE` (`D`)은 치수 스타일 관리자를 엽니다.

![치수 스타일 관리자](../../../wiki/images/screens/dimension-style.png)
 스타일은 치수의 모든 부분을 그룹별로 제어합니다:

| 그룹 | 설정 |
|---|---|
| Lines(선) | 치수선과 치수보조선의 색상, 선종류, 선가중치. 치수선을 넘어 연장되는 길이. 측정한 점에서의 간격띄우기. 고정 길이 치수보조선. 각 선의 억제. |
| Symbols and Arrows(기호 및 화살표) | 첫 번째, 두 번째, 지시선 화살촉(또는 사용자 블록), 화살표 크기, 중심 표식, 호 길이 기호, 반지름 꺾기 각도. |
| Text(문자) | 문자 스타일, 높이, 색상, 배경, 간격. 수직 및 수평 배치. 정렬. |
| Fit(맞춤) | 문자와 화살표가 치수보조선 사이에 들어가지 않을 때 밖으로 옮길 항목. 옮긴 문자의 배치. 전체 축척. |
| Primary Units(1차 단위) | 단위 형식, 정밀도, 소수 구분 기호, 반올림, 머리말과 꼬리말, 측정 축척, 0 억제. |
| Alternate Units(대체 단위) | 다른 단위로 표시하는 두 번째 값. 예를 들어 밀리미터 뒤에 인치를 대괄호로 표시합니다. |
| Tolerances(공차) | 대칭, 편차, 한계 또는 기본 공차. 정밀도와 0 억제 포함. |

스타일을 변경하면 그 스타일을 사용하는 모든 치수가 업데이트됩니다. **Compare**(비교)는 두 스타일의 차이를 나열합니다.

전체 축척(`DIMSCALE`)은 화살표 크기와 문자 높이 같은 크기에 곱해집니다. 여러 축척으로 인쇄하는 도면에는 전체 축척 대신 주석 축척이 적용되는 치수 스타일을 사용하십시오. [주석 축척](Annotation-Scaling.md)을 참고하십시오.

## 연관성

`DIMASSOC`는 새 치수를 형상에 연결하는 방식을 제어합니다. 2(기본값)는 치수를 객체에 연결하고, 1은 객체에 연결되지 않은 하나의 객체로 만들고, 0은 치수를 선과 문자로 분해합니다.

시트 배치에 있는 치수는 뷰포트를 통해 모델 객체를 측정하면서도 연관을 유지할 수 있습니다. 모델이 변경되면 시트의 치수가 업데이트됩니다.
