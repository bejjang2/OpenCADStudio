# 파라메트릭 구속조건

구속조건은 형상을 편집해도 지켜지는 규칙입니다. **기하학적** 구속조건은 관계를 고정하고(이 두 선은 계속 평행하다), **치수** 구속조건은 값을 고정합니다(이 선의 길이는 50이다). 값 하나를 변경하면 모든 규칙을 지키면서 형상이 따라 바뀝니다.

도구는 **Parametric**(파라메트릭) 탭에 있습니다.

## 기하학적 구속조건

| | 구속조건 | 명령 | 유지하는 관계 |
|---|---|---|---|
| <img src="../../../../assets/icons/constrain/coincident.svg" width="20" alt=""> | Coincident(일치) | `GCCOINCIDENT` | 두 점을 같은 위치에, 또는 점을 곡선 위에 유지합니다. |
| <img src="../../../../assets/icons/constrain/colinear.svg" width="20" alt=""> | Collinear(동일선상) | `GCCOLLINEAR` | 두 선을 하나의 무한한 직선 위에 유지합니다. |
| <img src="../../../../assets/icons/constrain/concentric.svg" width="20" alt=""> | Concentric(동심) | `GCCONCENTRIC` | 원, 호, 타원의 중심을 같게 유지합니다. |
| <img src="../../../../assets/icons/constrain/fixed.svg" width="20" alt=""> | Fix(고정) | `GCFIX` | 점이나 객체를 제자리에 유지합니다. |
| <img src="../../../../assets/icons/constrain/parallel.svg" width="20" alt=""> | Parallel(평행) | `GCPARALLEL` | 두 선을 평행하게 유지합니다. |
| <img src="../../../../assets/icons/constrain/perpendicular.svg" width="20" alt=""> | Perpendicular(직교) | `GCPERPENDICULAR` | 두 선을 90°로 유지합니다. |
| <img src="../../../../assets/icons/constrain/horizontal.svg" width="20" alt=""> | Horizontal(수평) | `GCHORIZONTAL` | 선 하나 또는 두 점을 수평으로 유지합니다. |
| <img src="../../../../assets/icons/constrain/vertical.svg" width="20" alt=""> | Vertical(수직) | `GCVERTICAL` | 선 하나 또는 두 점을 수직으로 유지합니다. |
| <img src="../../../../assets/icons/constrain/tangent.svg" width="20" alt=""> | Tangent(접선) | `GCTANGENT` | 곡선이 다른 곡선에 접하도록 유지합니다. |
| <img src="../../../../assets/icons/constrain/smooth.svg" width="20" alt=""> | Smooth(부드럽게) | `GCSMOOTH` | 스플라인이 다른 곡선에 부드럽게 이어지도록 유지합니다. |
| <img src="../../../../assets/icons/constrain/symmetric.svg" width="20" alt=""> | Symmetric(대칭) | `GCSYMMETRIC` | 두 객체 또는 두 점을 한 선을 기준으로 대칭으로 유지합니다. |
| <img src="../../../../assets/icons/constrain/equal.svg" width="20" alt=""> | Equal(동일) | `GCEQUAL` | 두 선의 길이 또는 두 호의 반지름을 같게 유지합니다. |
| <img src="../../../../assets/icons/constrain/midpoint.svg" width="20" alt=""> | Midpoint(중간점) | `MPCONSTRAINT` | 점을 선이나 호의 중간에 유지합니다. |
| <img src="../../../../assets/icons/constrain/center_point.svg" width="20" alt=""> | Center Point(중심점) | `CPCONSTRAINT` | 점을 원이나 호의 중심에 유지합니다. |
| <img src="../../../../assets/icons/constrain/point_on_curve.svg" width="20" alt=""> | Point on Curve(곡선 위의 점) | `OCCONSTRAINT` | 점을 곡선 위에 유지합니다. |
| <img src="../../../../assets/icons/constrain/normal.svg" width="20" alt=""> | Normal(법선) | `NRCONSTRAINT` | 선을 곡선의 법선 방향으로 유지합니다. |
| <img src="../../../../assets/icons/constrain/equal_distance.svg" width="20" alt=""> | Equal Distance(동일 거리) | `EDCONSTRAINT` | 두 점씩 이루어진 쌍 사이의 거리를 서로 같게 유지합니다. |

<img src="../../../../assets/icons/constrain/auto.svg" width="20" alt=""> `AUTOCONSTRAIN`은 선택한 형상이 이미 만족하는 구속조건을 추가합니다. 평행한 선에는 평행, 맞닿은 끝에는 일치 구속조건을 추가하는 식입니다. `CONSTRAINTINFER`가 켜져 있으면 그리는 동안 구속조건이 추가됩니다.

형상 옆의 구속조건 막대에는 그 형상의 구속조건이 표시됩니다. 모두 표시와 모두 숨기기로 모든 막대를 켜고 끕니다.

## 치수 구속조건

| | 구속조건 | 명령 | 고정하는 값 |
|---|---|---|---|
| <img src="../../../../assets/icons/constrain/distance.svg" width="20" alt=""> | Aligned(정렬) | `DCALIGNED` | 두 점 사이의 거리입니다. |
| <img src="../../../../assets/icons/constrain/distance_x.svg" width="20" alt=""> | Horizontal(수평) | `DCHORIZONTAL` | 수평 거리입니다. |
| <img src="../../../../assets/icons/constrain/distance_y.svg" width="20" alt=""> | Vertical(수직) | `DCVERTICAL` | 수직 거리입니다. |
| <img src="../../../../assets/icons/constrain/angle.svg" width="20" alt=""> | Angular(각도) | `DCANGULAR` | 두 선 사이의 각도입니다. |
| | Radius(반지름) | `DCRADIUS` | 원이나 호의 반지름입니다. |
| | Diameter(지름) | `DCDIAMETER` | 원이나 호의 지름입니다. |
| <img src="../../../../assets/icons/constrain/convert.svg" width="20" alt=""> | Convert(변환) | `DCCONVERT` | 기존 치수를 구속조건으로 바꿉니다. |

치수 구속조건을 두 번 클릭하면 값을 변경할 수 있습니다. 값에는 단위가 있거나 없는 숫자(`2m`), 이름(`width = 120`) 또는 다른 이름을 사용하는 표현식(`height = width / 2`)을 쓸 수 있습니다.

**동적 구속조건과 주석 구속조건.** 동적 구속조건은 편집용입니다. 화면에서 일정한 크기를 유지하며 플롯되지 않습니다. 주석 구속조건은 치수처럼 보이고 치수처럼 플롯됩니다. `DCFORM`이나 특성 팔레트에서 전환합니다.

## 매개변수 관리자

<img src="../../../../assets/icons/constrain/parameters.svg" width="20" alt=""> `PARAMETERS`는 도면의 모든 치수 구속조건과 사용자 매개변수를 표현식 및 값과 함께 나열합니다. 여기에서 표현식을 편집하고, 매개변수를 직접 추가하고, 이름을 바꾼 다음 **Save**(저장)을 클릭합니다. **Cancel**(취소)는 편집한 내용을 버립니다. 표현식에는 단위를 쓸 수 있으며(`width = 2m`), 길이와 각도 값은 도면 단위로 표시됩니다.

## 구속조건 제거

<img src="../../../../assets/icons/constrain/delete.svg" width="20" alt=""> `DELCONSTRAINT`는 선택한 객체에서 모든 구속조건을 제거합니다. 구속된 객체를 이동하거나 신축해도 구속조건은 지켜집니다. 블록 편집기에서는 형상이 구속되지 않음, 부분 구속, 완전 구속, 과잉 구속에 따라 다른 색상으로 표시되므로 블록에 규칙이 너무 많거나 적은지 알 수 있습니다.

## 설정

`CONSTRAINTSETTINGS`는 `AUTOCONSTRAIN`이 적용할 구속조건 유형을 선택하는 설정을 엽니다. 치수 구속조건의 이름과 값을 표시하는 방식은 `CONSTRAINTNAMEFORMAT`으로, 그리는 동안 구속조건을 추정할지는 `CONSTRAINTINFER`로 설정합니다.
