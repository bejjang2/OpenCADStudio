# 측정과 조회

측정 도구는 도면에 아무것도 추가하지 않고 도면의 정보를 알려 줍니다. 결과는 측정하는 동안 커서 옆에 나타나고 명령행에도 기록됩니다.

## 측정

그리기 탭의 **Measure**(측정) 목록에는 자주 쓰는 네 가지 측정이 있습니다. `MEASUREGEOM` (`MEA`)에서는 이 네 가지에 빠른 측정까지 모두 사용할 수 있습니다.

| | 도구 | 명령 | 측정 내용 |
|---|---|---|---|
| | Distance(거리) | `DIST` (`DI`) | 두 점 사이의 거리와 각도, X, Y, Z 차이입니다. |
| <img src="../../../../assets/icons/measure-radius.svg" width="24" alt=""> | Radius(반지름) | `MEASURERADIUS` | 원이나 호의 반지름과 지름입니다. |
| <img src="../../../../assets/icons/measure-angle.svg" width="24" alt=""> | Angle(각도) | `MEASUREANGLE` | 세 점으로 정한 각도 또는 두 선 사이의 각도입니다. |
| <img src="../../../../assets/icons/area.svg" width="24" alt=""> | Area(면적) | `AREA` | 지정한 점들이 이루는 영역이나 닫힌 객체의 면적과 둘레입니다. **Add**(추가)와 **Subtract**(빼기)는 누계를 유지하므로 바닥 면적에서 개구부를 뺄 수 있습니다. |
| <img src="../../../../assets/icons/measure.svg" width="24" alt=""> | Quick(빠른 측정) | `MEASUREGEOM` › `Q` | 실시간으로 측정합니다. 커서를 움직이면 가장 가까운 형상까지의 가로 거리와 세로 거리, 찾은 형상의 길이와 반지름을 각각 해당하는 선 옆에 표시하고, 직선 모서리 사이의 각도도 표시합니다. 클릭하면 값이 명령행에 기록되고, 닫힌 영역 안을 클릭하면 그 면적과 둘레가 기록됩니다. Shift 키를 누른 채 클릭하면 여러 영역을 더합니다. |

마지막으로 측정한 면적과 둘레는 시스템 변수 `AREA`와 `PERIMETER`에 보관되므로 필드와 스크립트에서 사용할 수 있습니다.

## 조회

| 명령 | 보고 내용 |
|---|---|
| `LIST` (`LI`) | 선택한 객체의 모든 정보입니다. 유형, 레이어, 핸들, 좌표, 길이, 면적 등을 표시합니다. |
| `ID` | 점의 좌표입니다. |
| `MASSPROP` | 영역(REGION)의 면적과 둘레, 솔리드의 체적, 질량, 도심, 관성 모멘트입니다. |
| `DBLIST` | 도면의 모든 객체를 `LIST`와 같은 방식으로 표시합니다. |
| `DWGPROPS` | 도면의 특성과 통계입니다. |

## 빠른 계산기(QuickCalc)

<img src="../../../../assets/icons/quickcalc/quickcalc.svg" width="24" alt=""> `QUICKCALC` (`QC`)는 계산기 팔레트를 엽니다. 다음 기능이 있습니다.

- 산술, 공학용, 삼각 함수
- 도면에서 점, <img src="../../../../assets/icons/quickcalc/distance.svg" width="20" alt=""> 거리 또는 <img src="../../../../assets/icons/quickcalc/angle.svg" width="20" alt=""> 각도를 지정하여 표현식에 넣기
- 단위 변환
- <img src="../../../../assets/icons/quickcalc/var_new.svg" width="20" alt=""> 이름을 붙여 다시 쓰는 변수
- 결과 기록

<img src="../../../../assets/icons/quickcalc/send.svg" width="20" alt=""> **Send**(보내기)는 결과를 명령행으로 보냅니다. 예를 들어 거리 프롬프트의 답으로 쓸 수 있습니다.

`CAL`은 점과 벡터 표현식을 포함한 표현식을 명령행에서 계산합니다.

## 개수 세기

`COUNT`와 **Count**(개수) 팔레트(`COUNTLIST`)는 도면 전체 또는 한 영역에서 블록별 참조 개수를 셉니다. `COUNTTABLE`은 그 개수를 표로 만듭니다.
