# 해치와 채우기

해치는 닫힌 영역을 패턴, 단색 또는 그라데이션으로 채웁니다. 단면의 절단면, 재료, 지반, 평면도의 구역은 모두 해치로 표시합니다.

`HATCH` (`H`)와 <img src="../../../../assets/icons/hatch/hatch_gradient.svg" width="24" alt=""> `GRADIENT` (`GD`)는 해치 패널을 엽니다.

## 영역 선택

| | 방법 | 사용법 |
|---|---|---|
| | **Pick internal points**(내부 점 지정) | 객체로 둘러싸인 영역의 안쪽을 클릭합니다. 안쪽의 구멍까지 포함하여 경계를 자동으로 찾습니다. |
| <img src="../../../../assets/icons/blocks/select_objects.svg" width="20" alt=""> | **Select objects**(객체 선택) | 경계로 사용할 닫힌 객체(폴리라인, 원, 영역)를 선택합니다. |
| <img src="../../../../assets/icons/hatch/hatch_boundary.svg" width="20" alt=""> | **Draw boundary**(경계 그리기) | 아직 없는 경계의 구석을 차례로 클릭합니다. |

**Gap tolerance**(간격 공차)를 사용하면 내부 점을 지정할 때 경계의 작은 틈을 닫습니다(`HPGAPTOL`). 영역을 찾지 못하면 틈을 확대해서 확인하거나 공차를 늘립니다.

**Islands**(고립영역)은 경계 안에 있는 닫힌 영역입니다:

| 스타일 | 결과 |
|---|---|
| Normal(일반) | 바깥쪽에서 안쪽으로 번갈아 채웁니다. 첫 번째 고립영역은 비워 두고, 그 안의 고립영역은 다시 채우는 식으로 이어집니다. |
| Outer(외부) | 가장 바깥쪽 영역만 채우고, 고립영역은 모두 비워 둡니다. |
| Ignore(무시) | 외부 경계 안을 모두 채웁니다. |

## 채우기 유형

| | 유형 | 설정 |
|---|---|---|
| <img src="../../../../assets/icons/hatch/hatch_lines.svg" width="20" alt=""> | **Pattern**(패턴) | 패턴 목록에서 고른 명명된 패턴이며, 각도와 축척을 설정합니다. |
| | **User defined**(사용자 정의) | 지정한 간격과 각도의 평행선입니다. **Double**(이중)을 켜면 90°로 교차하는 선을 추가합니다. |
| <img src="../../../../assets/icons/hatch/hatch_solid.svg" width="20" alt=""> | **Solid**(솔리드) | 단색입니다. |
| <img src="../../../../assets/icons/hatch/hatch_gradient.svg" width="20" alt=""> | **Gradient**(그라데이션) | 한 가지 또는 두 가지 색상의 혼합입니다. |

그라데이션 모양은 다음과 같습니다:

<img src="../../../../assets/icons/gradient/gradient_linear.svg" width="24" alt=""> 선형 · <img src="../../../../assets/icons/gradient/gradient_cylindrical.svg" width="24" alt=""> 원통형 · <img src="../../../../assets/icons/gradient/gradient_curved.svg" width="24" alt=""> 곡선형 · <img src="../../../../assets/icons/gradient/gradient_spherical.svg" width="24" alt=""> 구형 · <img src="../../../../assets/icons/gradient/gradient_hemispherical.svg" width="24" alt=""> 반구형. 각 모양에는 반전된 형태도 있습니다.

모든 해치에는 고유한 색상, 배경색, 레이어, 투명도도 지정할 수 있습니다.

## 옵션

| 옵션 | 효과 |
|---|---|
| **Associative**(연관) | 해치가 경계를 따릅니다. 경계를 신축하거나 이동하면 해치가 갱신됩니다. |
| **Create separate hatches**(개별 해치 만들기) | 지정한 영역이 여러 영역을 가진 하나의 해치가 되지 않고, 영역마다 별도의 해치가 됩니다. |
| **Keep boundaries**(경계 유지) | 찾은 경계를 폴리라인으로 저장합니다. |
| **Annotative**(주석) | 모든 주석 축척에서 패턴의 인쇄 크기를 유지합니다. [주석 축척](Annotation-Scaling.md)을 참고하십시오. |
| **Origin**(원점) | 패턴이 시작되는 위치입니다. 벽돌이나 타일을 모서리에 맞출 때 사용합니다. |
| **Draw order**(그리기 순서) | 해치를 경계 또는 다른 모든 객체의 뒤나 앞에 놓습니다. |

## 해치 편집

해치의 패턴, 축척, 각도, 원점 및 그 밖의 설정을 변경하려면 해치를 두 번 클릭하거나 <img src="../../../../assets/icons/modify_hatchedit.svg" width="24" alt=""> `HATCHEDIT` (`HE`)를 사용합니다. 해치의 그립은 경계점과 원점을 이동합니다. 연관되지 않은 해치에는 직선 변과 곡선 변의 가운데에도 그립이 있습니다. 이 그립을 끌면 변이 이동하고, 그립 위에 커서를 올리면 **Convert to Arc**(호로 변환) 또는 **Convert to Line**(선으로 변환)을 선택할 수 있습니다. `HATCHGENERATEBOUNDARY`(마우스 오른쪽 버튼 메뉴에도 있음)는 해치의 경계를 폴리라인으로 그립니다. `TRIM`은 해치에도 사용할 수 있으며, 선으로 해치를 자르면 영역의 일부가 잘려 나갑니다.

`HATCHTOBACK` (`HB`)은 도면의 모든 해치를 다른 객체 뒤로 보냅니다.

## 사용자 패턴

표준 `.pat` 형식으로 나만의 해치 패턴을 추가할 수 있습니다. `.pat` 파일을 다음 폴더 중 하나에 넣고 프로그램을 다시 시작합니다:

- 설정 폴더 안의 `patterns` 폴더. 예를 들어 Windows에서는 `%APPDATA%\OpenCADStudio\patterns`입니다(다른 운영체제는 [설치](Installation.md#설정이-저장되는-위치)를 참고하십시오. 폴더가 없으면 만듭니다).
- **Options › Files › Support files**(옵션 › 파일 › 지원 파일)에 설정된 폴더.

그러면 이 파일에 있는 모든 패턴이 패턴 목록에 내장 패턴과 나란히 나타납니다. 파일 하나에 패턴을 몇 개든 넣을 수 있습니다. 각 패턴은 머리글 줄로 시작하고, 이어서 선 계열마다 한 줄씩 씁니다:

```
*MYGRID, 10 x 10 grid with dashes
0,   0,0,   0,10,   6,-4
90,  0,0,   0,10,   6,-4
```

선 계열 줄은 `angle, x-origin, y-origin, x-offset, y-offset` 뒤에 대시 길이를 쓴 형식입니다. 양수는 대시, 음수는 간격이며, 대시 목록이 없으면 실선입니다.

같은 지원 폴더에 사용자 선종류(`linetypes` 폴더의 `.lin` 파일)도 넣을 수 있습니다. [레이어와 객체 특성](Layers-and-Properties.md#선종류)을 참고하십시오.
