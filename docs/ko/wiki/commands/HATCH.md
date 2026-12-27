---
summary: 둘러싸인 영역이나 선택한 닫힌 객체를 해치 패턴, 솔리드 채우기 또는 그라데이션으로 채웁니다.
related: GRADIENT, HATCHEDIT, BOUNDARY, HATCHTOBACK, HPNAME, HPSCALE, HPANG
ribbon: 그리기(Draw) 탭 › 그리기(Draw) 패널
---

## 사용법
1. Pick internal point or [Select objects/Draw/Undo/seTtings]: 채울 각 영역의 안쪽을 클릭합니다. 점 주변의 객체에서 경계를 찾습니다.
2. 영역을 더 지정하거나 옵션을 입력합니다.
3. Enter 키를 눌러 승인하고 해치를 만듭니다.

명령이 실행되는 동안 도면 영역의 왼쪽 위에 해치 설정 패널이 열립니다. 이 패널에서 패턴, 각도, 축척, 색상 및 아래의 다른 설정을 선택합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Select objects**(객체 선택) (`S`) | 영역 안쪽을 클릭하는 대신 채울 닫힌 객체를 선택합니다. |
| **picK internal point**(내부 점 선택) (`K`) | 영역 안쪽을 클릭하는 방식으로 돌아갑니다. |
| **Draw**(그리기) (`D`) | 점을 하나씩 지정하여 경계를 직접 그립니다(아래 참조). |
| **remove Boundaries**(경계 제거) (`B`) | 영역을 지정한 뒤 사용합니다. 경계 가까이를 클릭하면 그 경계가 제거됩니다. 고립영역은 그것만 제거되므로 그 아래 영역이 채워지고, 외부 경계는 자신의 영역 전체와 함께 제거됩니다. Enter 키를 누르면 영역 지정으로 돌아갑니다. |
| **Undo**(실행 취소) (`U`) | 마지막으로 추가한 영역을 제거합니다. |
| **seTtings**(설정) (`T`) | 해치 설정 패널을 표시합니다. |
| **Accept**(승인) (Enter 키) | 지금까지 지정한 영역으로 해치를 만듭니다. |

### 경계 그리기
**Draw**를 선택하면 프롬프트는 "Specify start point or [picK internal point/Select objects/Rectangle/Circle/Mode/seTtings]"가 됩니다.

| 옵션 | 기능 |
|---|---|
| **Rectangle**(직사각형) (`R`) | 일반 직사각형 프롬프트로 직사각형 경계를 그립니다. |
| **Circle**(원) (`C`) | 일반 원 프롬프트로 원형 경계를 그립니다. |
| **Mode**(모드) (`M`) | **Area**(영역)(닫힌 윤곽선을 채움) 또는 **Path**(경로)(그린 경로를 따라 띠를 채움)를 선택합니다. |
| **ALignment**(정렬) (`AL`) | 경로 모드 전용입니다. 띠를 경로의 **Center**(중심), **Inside**(안쪽) 또는 **Outside**(바깥쪽)에 배치합니다. |
| **Width**(폭) (`W`) | 경로 모드 전용입니다. 띠의 폭을 설정합니다. |
| **Arc**(호) (`A`) | 호 세그먼트로 전환합니다. 호 모드에서 **Line**(선) (`L`)을 사용하면 직선 세그먼트로 돌아갑니다. |
| **Length**(길이) (`L`) | 직선 세그먼트 전용입니다. 입력한 길이의 세그먼트를 추가합니다. |
| **Close**(닫기) (`C`) | 점이 세 개 이상 있으면 윤곽선을 닫습니다. |
| **Undo**(실행 취소) (`U`) | 마지막 점을 제거합니다. |
| **Exit**(종료) (Enter 키) | 경계 그리기를 마칩니다. |

## 해치 설정 패널
- **Type**(유형): 패턴, 솔리드, 그라데이션 또는 사용자 정의입니다. 해당하는 경우 **Pattern**(패턴), **Angle**(각도), **Scale**(축척), **Spacing**(간격), **Double**(이중)이 함께 표시됩니다.
- **Colors**(색상): **Color**(색상)과 **Background**(배경), 그라데이션이면 **Color 1**(색상 1)과 **Color 2**(색상 2)이며, 각각 옆에 색상 사각형이 있습니다. 다른 색상을 선택하기 전까지 **Color**에는 ByLayer 같은 도면의 현재 색상이 표시됩니다. **Transparency**(투명도)는 슬라이더와 숫자로 설정합니다.
- **Layer**(레이어). **Use current**(현재 사용)을 선택하면 해치가 [`HATCHLAYER`](../sysvars/HATCHLAYER.md) 또는 [`HPLAYER`](../sysvars/HPLAYER.md)의 레이어에 놓이며, 둘 다 레이어를 지정하지 않으면 현재 레이어에 놓입니다.
- **Origin X**(원점 X)와 **Origin Y**(원점 Y)는 패턴 원점을 설정합니다.
- **Boundaries**(경계): 내부 점 지정, 객체 선택, 경계 그리기, **Remove boundaries**(경계 제거)(위의 옵션과 같음), **Keep boundaries**(경계 유지)가 있습니다.
- **Islands**(고립영역): Normal(일반), Outer(외부) 또는 Ignore(무시).
- **Associative**(연관), **Annotative**(주석), **Create separate hatches**(개별 해치 만들기), **Gap tolerance**(간격 공차), **Draw order**(그리기 순서).

### 입력 값
- **Spacing**, **Origin X**, **Origin Y**, **Gap tolerance**는 도면 단위입니다. 단위 이름을 붙이면 변환되고(`2cm`), 산술식도 사용할 수 있습니다(`=5/2`).
- **Scale**에는 산술식(`=3/2`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. **Transparency**는 0~90의 정수입니다.
- **Angle**은 도면의 각도 단위와 관계없이 도(degree) 단위입니다. 단위 이름을 붙이면 변환됩니다(`50g`).
- 상자의 문자열을 읽을 수 없으면 상자 테두리가 빨간색으로 표시되고 해치는 마지막으로 유효했던 값을 유지합니다. 상자에 포인터를 올리면 이유를 볼 수 있습니다.

## 참고
- 시작할 때 객체가 선택되어 있으면 명령이 객체 선택 모드로 시작합니다. 그중에 해치가 있으면 새 해치가 그 해치의 설정을 따릅니다.
- 마지막으로 사용한 경계 방법과 그리기 모드를 기억합니다.
- 화면에 보이는 객체만 경계를 찾는 데 사용합니다.
- [`HPDLGMODE`](../sysvars/HPDLGMODE.md)는 설정 패널이 자동으로 열리는지를 제어합니다. [`HPASSOC`](../sysvars/HPASSOC.md)은 새 해치의 연관 여부를 설정하고, [`HPGAPTOL`](../sysvars/HPGAPTOL.md)은 경계가 메울 수 있는 최대 간격을 설정합니다. [`HPNAME`](../sysvars/HPNAME.md)에는 기본 패턴이, [`HPSCALE`](../sysvars/HPSCALE.md)과 [`HPANG`](../sysvars/HPANG.md)에는 그 기본 축척과 각도가 저장됩니다.
- 패턴 파일은 미터법입니다. MEASUREMENT가 0(영국식)인 도면에서는 패턴을 인치 크기, 즉 미터법 크기의 1/25.4로 사용합니다. ANSI31 선은 축척 1에서 간격이 1/8"입니다. ISO 패턴(ISO02W100~ISO15W100)은 밀리미터 크기를 유지합니다. 사용자의 `.pat` 파일에 있는 패턴은 모든 도면에서 크기를 유지합니다. 새 도면은 미터법입니다(MEASUREMENT 1).
- 꺾쇠괄호 안의 기본 경로 폭과 설정 줄의 폭은 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다.
