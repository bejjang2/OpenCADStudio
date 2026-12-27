---
summary: 선형을 따라 만든 횡단면을 용지에 그립니다. 시트마다 배치 하나를 만들고, 각 횡단면 아래에 표고 표를 넣으며, 다시 작성할 때마다 시트 번호를 "SHEET 3 OF 26" 형식으로 다시 매깁니다.
related: SECTIONVOLUMES, CREATESAMPLELINES, CREATESECTIONVIEWS, PUBLISH, PRINTALL, LAYOUT
---

## 사용법
`SECTIONSHEETS`(Civil 도구의 **Section Sheets**(횡단 시트))를 실행하면 패널이 열립니다.

| 설정 | 설정 내용 |
|---|---|
| **Sets in this drawing**(이 도면의 세트) | 이전에 만든 세트입니다. **Load**(로드)는 세트의 설정을 패널로 가져오고, **Rebuild**(다시 작성)은 그 설정으로 세트를 다시 만듭니다. |
| **Alignment**(선형) | 횡단면이 직각을 이루는 도로입니다. |
| **Stations from a sample line group**(단면 검토선 그룹의 측점), **Interval**(간격), **Start chainage**(시작 측점), **End chainage**(끝 측점), **Also at the alignment's key points**(선형의 주요점에도), **Extra chainages**(추가 측점), **Smallest gap**(최소 간격), **Left width**(왼쪽 폭), **Right width**(오른쪽 폭) | 횡단면의 위치이며, [`SECTIONVOLUMES`](SECTIONVOLUMES.md)와 같습니다. |
| **Surfaces**(서피스) | 서피스마다 색상 번호(1~255)를 지정합니다. **Drawn**(그리기): 횡단면에 서피스의 선을 그립니다. **Table row**(표의 행): 표에 표고 행을 만듭니다. **Corners**(꺾이는 점): 서피스의 꺾이는 점마다 표에 열을 만듭니다(보통 설계 서피스에 사용합니다). 행의 순서는 서피스의 순서를 따릅니다. |
| **Descriptions**(설명)(접혀 있음) | 서피스마다 표의 행과 범례에 사용할 **row name**(행 이름)입니다(비워 두면 서피스의 이름을 사용합니다). 표제 아래에 쓰는 **note on every sheet**(모든 시트의 메모)도 있습니다. **Notes at chainages**(측점별 메모)는 각 횡단면의 측점 아래에 씁니다. 횡단면이 없는 측점의 메모는 명령행에 알립니다. |
| **Strings**(스트링)(접혀 있음) | 각 횡단면을 지나는 선이며, 위치 위에 세로로 씁니다. **Its breaklines**(자체 브레이크라인): 도면에서 선으로 만든 서피스는 정의가 참조하는 선(아직 도면에 있는 경우)을 사용합니다. **Lines on layers**(레이어의 선): 삼각형만 있는 서피스에는 이 레이어의 선을 사용합니다. **Written by**(표시할 값): 선의 이름 또는 설명입니다(이름이 없는 선은 레이어 이름을, 설명이 없는 선은 레이어의 설명을 사용하며, 둘 다 알려 줍니다). **Written**(표시 위치): 횡단면 위 또는 표의 행입니다. **Table column at each**(각각 표 열): 만들지 않음, 다른 열과 함께, 또는 스트링에만 만들기 중에서 고릅니다(마지막 경우 간격과 꺾이는 점은 열을 만들지 않습니다). **Say when off its surface by**(서피스와의 차이 알림): 표고는 선 자체에서 가져오며, 그 위치에서 서피스와의 차이가 이 값보다 크면 알려 줍니다. 표고가 없는 선(모두 0)은 표고 없이 이름만 표시합니다. |
| **Crossings**(교차)(접혀 있음) | 처음에는 모두 꺼져 있습니다. **Pipes of the pipe networks**(관망의 관): 횡단면이 지나는 각 관을 평면이 자른 위치에 그립니다(직각이면 원, 비스듬하면 더 넓게, 수직 과장에 따라 더 높게). 이름, 간격띄우기(offset), 안지름을 알면 관저고(`IL`), 모르면 중심 표고(`CL`)를 표시합니다. 크기를 알 수 없는 관은 표식이 있는 점으로 그리고 이를 알려 줍니다. **IFC objects and 3D bodies**(IFC 객체와 3D 형체): 부착된 IFC 객체와 도면의 3D 솔리드를 평면으로 자르고, 이름, 간격띄우기(offset), 윗면 표고를 표시합니다. 이 작업은 **Cancel**(취소) 버튼과 함께 백그라운드에서 실행됩니다. **Services from lines on layers**(레이어의 선으로 만든 매설물): 이 레이어의 선을 입력한 **Diameter**(지름)의 관으로 그립니다. 선의 표고가 매설물의 **Top**(윗면), **Centre**(중심), **Invert**(관저) 중 무엇인지 지정합니다(임의로 가정하지 않습니다). 횡단면의 폭 안을 지나는 것만 그립니다. |
| **Cut and fill row**(절토·성토 행) | 표고 아래에 **To (design)**(설계 서피스)에서 **From (base)**(기준 서피스)를 뺀 행을 만듭니다. 양수는 성토입니다. |
| **Write crossfalls**(횡단경사 표시) | 한 서피스의 각 세그먼트를 따라 횡단경사를 씁니다. 중심선에서 바깥쪽으로 읽습니다(바깥쪽으로 내려가면 음수입니다). **As 1:x past (%)**(이 값을 넘으면 1:x)보다 완만하면 퍼센트로, 급하면 1:x로 표시합니다. |
| **Horizontal scale 1:**(수평 축척 1:) | 간격띄우기(offset)의 미터를 용지의 밀리미터로 바꾸는 축척입니다. 피트 도면에서는 먼저 피트를 미터로 변환합니다. |
| **Vertical exaggeration**(수직 과장) | 표고를 이 배율만큼 크게 그립니다. |
| **Columns on a sheet**(시트의 열 수), **Centre line from column (mm)**(열에서 중심선까지, mm) | 시트를 같은 폭의 열로 나누며, 모든 횡단면의 중심선은 열의 왼쪽에서 이만큼 떨어집니다. |
| **Table every (offset)**(표 간격, offset) | 이 간격의 배수마다 표 열을 만듭니다. 서피스의 **Corners**(꺾이는 점)과 함께, 또는 그 대신 사용합니다. |
| **Merge columns closer than**(이보다 가까운 열 병합) | 가로 거리(미터)가 이보다 가까운 표 열은 하나로 합칩니다. 간격으로 만든 열은 남고, 꺾이는 점의 열은 없어집니다. 비워 두면 같은 위치의 열만 합칩니다. |
| **Decimals**(소수 자릿수), **Text height (mm)**(문자 높이, mm) | 표고·간격띄우기(offset)·차이의 소수 자릿수와, 모든 문자의 높이입니다. |
| **Datum rounded to**(기준면 끝수 처리) | 횡단면의 기준면 선은 가장 낮은 표고를 이 값의 배수로 내림한 값입니다. |
| **Paper width (mm)**(용지 폭, mm), **Paper height (mm)**(용지 높이, mm), **Margin (mm)**(여백, mm) | 시트의 크기와 테두리 둘레의 여백입니다. |
| **Title block height (mm)**(표제란 높이, mm) | 표제란을 위해 아래쪽에 남겨 두는 띠의 높이입니다. |
| **Plan title**(도면 제목) | 표제란에 쓰는 제목입니다. |
| **My own title block**(사용자 표제란) | 기본 표제란 대신 테두리의 왼쪽 아래 모서리에 놓을 도면의 블록입니다. 속성은 태그에 따라 채워집니다: `TITLE`, `SCALE`, `SHEET`, `SHEETS`, `CHAINAGE`, `DATE`, `NOTE`(모든 시트의 메모. 메모가 있는데 블록에 `NOTE`가 없으면 알려 줍니다). 다른 태그는 기본값을 유지합니다. |
| **First sheet number**(첫 시트 번호), **Total sheets**(전체 시트 수) | 세트가 더 큰 도면 세트의 일부일 때 사용합니다. 전체 수를 비워 두면 이 세트의 마지막 번호를 사용합니다. |
| **Name of the set**(세트 이름) | 배치 이름에 사용합니다: `<set> 01`, `<set> 02` …. 비워 두면 `<alignment> sheets`를 사용합니다. |

**Make sheets**(시트 만들기)는 배치를 바로 만듭니다(IFC 객체와 형체가 있으면 백그라운드에서 만들며, 패널에 진행 상황이 표시되고 **Cancel**(취소)를 누르면 중지되어 아무것도 기록하지 않습니다). 축척, 크기, 간격에는 내장된 값이 없습니다. 아직 필요한 값은 패널이 알려 줍니다.

스크립트에서는 한 줄로 쓸 수 있습니다:
`SECTIONSHEETS ALIGNMENT "<name>" SURFACE "<name>" COLOUR <n> [LABEL "<row name>"] [DRAWN YES|NO] [ROW YES|NO] [CORNERS YES|NO] [STRINGS YES|NO] [STRINGLAYERS "<layer,layer>"] [SURFACE ..] [STRINGTEXT NAME|DESCRIPTION STRINGPLACE SECTION|TABLE STRINGCOLUMNS NO|YES|ONLY [STRINGCHECK <d>]] [PIPES YES] [BODIES YES] [SERVICE "<layer,layer>" DIAMETER <d> LEVEL TOP|CENTRE|INVERT ..] [FROM "<surface>" TO "<surface>"] [CROSSFALL "<surface>" STEEP <%> SLOPEDECIMALS <n>] (INTERVAL <d> [START <ch>] [END <ch>] | GROUP "<sample line group>") [KEYPOINTS YES|NO] [EXTRA <ch,ch,..>] [GAP <d>] [LEFT <d>] [RIGHT <d>] SCALE <n> EXAGGERATION <n> COLUMNS <n> CENTRE <mm> [TABLE <d>] [MERGE <d>] DECIMALS <n> TEXT <mm> DATUM <d> PAPER <w>,<h> MARGIN <mm> TITLEHEIGHT <mm> [TITLE "<text>"] [NOTE "<text>"] [NOTEAT <ch> "<text>" ..] [BLOCK "<block>"] [FIRST <n>] [TOTAL <n>] [NAME "<set>"]`

`SECTIONSHEETS REBUILD "<set>"`는 서피스가 바뀐 뒤와 같은 경우에 세트를 만들 때 사용한 설정으로 다시 만듭니다. `SECTIONSHEETS CANCEL`은 백그라운드에서 계산 중인 세트를 중지합니다. 입력하는 텍스트에는 큰따옴표를 쓸 수 없습니다.

## 시트 구성
- 테두리, 왼쪽 위에 그려진 서피스의 범례, 아래쪽에 시트의 측점 범위, 축척, 날짜, **SHEET n OF t**가 있는 표제란이 놓입니다.
- 각 횡단면: 색상별 서피스(서피스의 틈은 틈으로 남습니다), 왼쪽에 표고가 있는 기준면 선, 횡단경사, 횡단면 위에 문자가 있는 스트링과 교차, 표까지 내려오는 가는 선, 표 아래의 측점과 그 아래 해당 측점의 메모가 표시됩니다.
- 표: 서피스마다 서피스의 색상으로 세로로 쓴 표고 행, 절토·성토 행, 간격띄우기(offset) 행이 있고, 왼쪽에 행 이름이 표시됩니다. 서로 닿을 문자는 떨어뜨려 놓고 짧은 지시선으로 제 위치에 연결하며, 생략하는 문자는 없습니다.

## 시트와 시트 번호
- 각 시트는 횡단면을 용지에 직접 그린 배치이며(모델을 보여 주는 뷰포트가 없습니다), 페이지는 용지 크기에 1:1로 설정됩니다. [`PUBLISH`](PUBLISH.md)나 [`PRINTALL`](PRINTALL.md)로 모두 하나의 PDF에 인쇄합니다.
- 같은 이름으로 세트를 다시 만들거나(**Rebuild**(다시 작성)) 하면 세트가 그린 모든 것을 새 결과로 바꾸고, 모든 시트 번호를 다시 매기고, 필요한 배치를 추가합니다. 더 이상 필요하지 않은 세트의 배치는 다른 것이 없을 때 제거합니다. 사용자가 추가한 것이 있는 배치는 유지하고 명령행에 이름을 표시합니다. 시트에 직접 추가한 것은 건드리지 않습니다. 사용자의 배치가 이미 시트 이름을 사용하고 있으면 아무것도 변경하지 않고 실행을 중지합니다.
- UNDO 한 번으로 전체 실행을 되돌립니다.

## 참고
- 설정은 도면에 있는 세트의 객체에 저장됩니다. 이 객체를 모두 지우면 세트 정보도 사라집니다.
- 원하는 대로 그릴 수 없었던 것은 명령행에 알립니다: 열보다 너무 넓거나 높은 횡단면, 들어갈 자리보다 열이 많은 표, 횡단경사를 쓰기에 너무 짧은 세그먼트.
- 레이어: `SECTION-SHEET-FRAME`(테두리, 표제란), `SECTION-SHEET-LINES`(서피스, 기준면), `SECTION-SHEET-CROSSINGS`(관, 매설물, IFC 객체와 형체), `SECTION-SHEET-TABLE`(표와 내림선), `SECTION-SHEET-TEXT`(문자). 선가중치와 플롯 스타일은 직접 설정합니다.
- 코리더의 서피스도 다른 서피스처럼 그릴 수 있습니다. [`SECTIONVOLUMES`](SECTIONVOLUMES.md)를 참고하십시오.
- 한 번에 최대 2,000개 시트를 만듭니다.
