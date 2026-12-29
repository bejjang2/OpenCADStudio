# CAD 명령어 레퍼런스 (한국어)

Open CAD Studio 명령어 **820개**의 한국어 매뉴얼 색인입니다. 영문 원본은 [docs/wiki/commands/](../../../wiki/commands/)에 있습니다.

## 읽는 방법

- `related`는 관련 명령, `ribbon`은 리본 위치, `web`은 웹 앱에서의 차이점입니다.
- 명령행 프롬프트와 입력값은 `백틱` 안에 영문 그대로 적었습니다. 옵션과 버튼 이름은 **Close**(닫기)처럼 영문 뒤에 한국어를 붙였습니다.
- 시스템 변수는 [시스템 변수 레퍼런스](../sysvars/README.md), 주제별 안내는 [도움말 홈](../pages/Home.md)을 참고하십시오.

## 색인

[0-9](#0-9) · [A](#a) · [B](#b) · [C](#c) · [D](#d) · [E](#e) · [F](#f) · [G](#g) · [H](#h) · [I](#i) · [J](#j) · [K](#k) · [L](#l) · [M](#m) · [N](#n) · [O](#o) · [P](#p) · [Q](#q) · [R](#r) · [S](#s) · [T](#t) · [U](#u) · [V](#v) · [W](#w) · [X](#x) · [Z](#z)

### 0-9

| 명령어 | 설명 |
|---|---|
| [`3DALIGN`](3DALIGN.md) | 숫자 18개로 입력한 원본 점 세 개가 대상 점 세 개에 놓이도록 선택한 3D 솔리드 하나를 이동하고 회전합니다. |
| [`3DARRAY`](3DARRAY.md) | 선택한 객체를 행, 열, 레벨로 이루어진 3D 격자로 복사합니다. |
| [`3DEDITBAR`](3DEDITBAR.md) | NURBS 서피스의 한 점을 끌어당겨 서피스의 모양을 바꿉니다. |
| [`3DFACE`](3DFACE.md) | 공간의 임의 점으로 변이 세 개 또는 네 개인 3D 면을 그립니다. 모서리를 보이지 않게 할 수도 있습니다. |
| [`3DMESH`](3DMESH.md) | 정점을 하나씩 배치하여 M × N 격자의 다각형 메시를 만듭니다. |
| [`3DMIRROR`](3DMIRROR.md) | 선택한 3D 솔리드 하나를 그 중심을 지나는 X, Y 또는 Z 평면에 대해 대칭 복사합니다. |
| [`3DMOVE`](3DMOVE.md) | 이미 객체를 3D로 이동하는 `MOVE`와 같습니다. |
| [`3DORBIT`](3DORBIT.md) | 도면 영역에서 끌면 3D 뷰가 회전하는 궤도 모드를 켭니다. |
| [`3DPOLY`](3DPOLY.md) | 정점마다 자신의 Z 값을 가질 수 있는 직선 세그먼트로 3D 폴리라인을 그립니다. |
| [`3DROTATE`](3DROTATE.md) | 기준점을 지나는 축을 중심으로 객체를 회전합니다. 축은 X, Y, Z 또는 두 번째 점으로 정합니다. |
| [`3O`](3O.md) | `3DORBIT`과 같습니다. |

### A

| 명령어 | 설명 |
|---|---|
| [`ABOUT`](ABOUT.md) | 프로그램의 버전, 빌드, 시스템 정보가 있는 정보 대화상자를 엽니다. |
| [`ACISIN`](ACISIN.md) | ACIS 텍스트 파일(.sat)의 솔리드를 현재 도면으로 가져옵니다. |
| [`ACONSTRAINT`](ACONSTRAINT.md) | 두 선 사이, 호 또는 세 점에 각도 치수 구속조건을 추가합니다. |
| [`ADC`](ADC.md) | `ADCENTER`와 같습니다. |
| [`ADCENTER`](ADCENTER.md) | 열려 있거나 저장된 도면의 블록, 레이어, 배치, 선종류, 스타일을 찾아보고 선택한 항목을 현재 도면에 추가합니다. |
| [`ADDALIGNMENTLABELGROUP`](ADDALIGNMENTLABELGROUP.md) | 선형을 따라 측점 레이블 또는 형상 점 레이블 그룹을 추가합니다. |
| [`ADDDESIGNSPEEDS`](ADDDESIGNSPEEDS.md) | 선형에 설계 속도를 추가합니다. |
| [`ADDLEGEND`](ADDLEGEND.md) | 모델 공간에서 사용하는 선종류와 블록의 범례를 배치합니다. 항목마다 견본과 이름을 표시합니다. |
| [`ADDNETWORKPARTPLANLABEL`](ADDNETWORKPARTPLANLABEL.md) | 평면도에서 관망의 관과 구조물에 레이블을 붙입니다. |
| [`ADDNETWORKPARTPROFLABEL`](ADDNETWORKPARTPROFLABEL.md) | 종단 뷰에 그려진 관과 구조물에 레이블을 붙입니다. |
| [`ADDPARCELSEGMENTLABEL`](ADDPARCELSEGMENTLABEL.md) | 필지 경계선의 세그먼트 하나에 레이블을 추가합니다. |
| [`ADDPARCELTABLE`](ADDPARCELTABLE.md) | 선택한 필지의 면적표(열: Parcel, Area, Perimeter, Points)를 배치합니다. |
| [`ADDPOINTTABLE`](ADDPOINTTABLE.md) | 선택한 COGO 점, 점, 폴리라인 정점의 좌표표(열: Point Number, Easting, Northing, Elevation, Description)를 배치합니다. |
| [`ADDPRESSUREPART`](ADDPRESSUREPART.md) | 압력 관망의 한 점에 이음관 또는 부속 시설을 추가합니다. |
| [`ADDPROFILELABELGROUP`](ADDPROFILELABELGROUP.md) | 종단 뷰의 종단에 측점 레이블 또는 종단곡선 레이블 그룹을 추가합니다. |
| [`ADDSECTIONBAND`](ADDSECTIONBAND.md) | 횡단 뷰 아래에 데이터 밴드를 추가합니다. |
| [`ADDSEGMENTLABEL`](ADDSEGMENTLABEL.md) | 피처 라인의 지정한 측점에 세그먼트 레이블을 추가합니다. |
| [`ADDSELECTED`](ADDSELECTED.md) | 선택한 객체의 레이어, 색상, 선종류 및 기타 일반 특성을 사용하여 그 객체 유형의 그리기 명령을 시작합니다. |
| [`ADDSPANNINGPIPEPLANLABEL`](ADDSPANNINGPIPEPLANLABEL.md) | 관망의 여러 관에 걸치는 평면 레이블 하나를 추가합니다. |
| [`ADDSTATIONEQUATIONS`](ADDSTATIONEQUATIONS.md) | 선형에 측점 방정식을 추가합니다. |
| [`ADDSUPERELEVATION`](ADDSUPERELEVATION.md) | 선형의 곡선에 편경사를 추가합니다. |
| [`ADDSURFACEBOUNDARIES`](ADDSURFACEBOUNDARIES.md) | 닫힌 폴리라인을 외부, 표시, 숨기기 또는 데이터 자르기 경계로 TIN 서피스에 추가합니다. |
| [`ADDSURFACEBREAKLINES`](ADDSURFACEBREAKLINES.md) | 선, 폴리라인, 3D 폴리라인, 피처 라인을 TIN 서피스에 브레이크라인으로 추가합니다. 빈 서피스에도 추가할 수 있습니다. |
| [`ADDVERTEX`](ADDVERTEX.md) | 세그먼트를 선택하고 새 정점을 배치하여 폴리라인에 정점을 추가합니다. |
| [`ADJUST`](ADJUST.md) | 래스터 이미지의 밝기, 대비, 페이드 정도를 변경하거나 PDF, DWF, DGN 언더레이의 페이드, 대비, 단색 표시를 변경합니다. |
| [`AIMLEADEREDITADD`](AIMLEADEREDITADD.md) | 기존 다중지시선에 지시선을 추가합니다. |
| [`AIMLEADEREDITREMOVE`](AIMLEADEREDITREMOVE.md) | 기존 다중지시선에서 지시선을 제거합니다. |
| [`ALIASEDIT`](ALIASEDIT.md) | 명령 별칭을 보고, 추가하고, 편집하고, 삭제하고, 가져오고, 내보내는 Command Aliases(명령 별칭) 대화상자를 엽니다. |
| [`ALIGN`](ALIGN.md) | 원본 점과 대상 점을 한 쌍, 두 쌍 또는 세 쌍 맞추어 객체를 이동하고 회전하며, 필요하면 축척도 조정합니다. |
| [`ALIGN3D`](ALIGN3D.md) | `3DALIGN`과 같습니다. |
| [`ALIGNBOTTOM`](ALIGNBOTTOM.md) | 선택한 객체를 위나 아래로 이동하여 아래쪽 가장자리를 선택 항목의 가장 낮은 가장자리에 맞춥니다. |
| [`ALIGNHCENTER`](ALIGNHCENTER.md) | 선택한 객체를 왼쪽이나 오른쪽으로 이동하여 중심을 선택 항목의 중심을 지나는 하나의 수직선에 맞춥니다. |
| [`ALIGNLEFT`](ALIGNLEFT.md) | 선택한 객체를 왼쪽이나 오른쪽으로 이동하여 왼쪽 가장자리를 선택 항목의 가장 왼쪽 가장자리에 맞춥니다. |
| [`ALIGNMENTREPORT`](ALIGNMENTREPORT.md) | 선형의 형상 보고서(각 직선, 곡선, 완화곡선의 측점, 좌표, 방위각, 반지름, 접점, 교점과 계획 종단의 경사 및 종단곡선)와, 입력한 간격 및 입력한 간격띄우기(offset)에 따른 측설표를 만듭니다. 패널에 표시하고 텍스트와 CSV로 저장하며, 요청하면 도면에 측설점도 만듭니다. |
| [`ALIGNRIGHT`](ALIGNRIGHT.md) | 선택한 객체를 왼쪽이나 오른쪽으로 이동하여 오른쪽 가장자리를 선택 항목의 가장 오른쪽 가장자리에 맞춥니다. |
| [`ALIGNSPACE`](ALIGNSPACE.md) | 모델의 점이 시트의 점과 일치하도록 배치 뷰포트의 뷰를 초점 이동, 줌, 회전합니다. |
| [`ALIGNTOP`](ALIGNTOP.md) | 선택한 객체를 위나 아래로 이동하여 위쪽 가장자리를 선택 항목의 가장 높은 가장자리에 맞춥니다. |
| [`ALIGNVCENTER`](ALIGNVCENTER.md) | 선택한 객체를 위나 아래로 이동하여 중심을 선택 항목의 중심을 지나는 하나의 수평선에 맞춥니다. |
| [`ANALYSISCURVATURE`](ANALYSISCURVATURE.md) | 서피스와 솔리드를 곡률에 따라 색으로 표시합니다. |
| [`ANALYSISDRAFT`](ANALYSISDRAFT.md) | 서피스와 솔리드를 구배 각도에 따라 색으로 표시합니다. |
| [`ANALYSISOPTIONS`](ANALYSISOPTIONS.md) | 서피스 분석의 옵션을 설정합니다. |
| [`ANALYSISZEBRA`](ANALYSISZEBRA.md) | 서피스와 솔리드에 얼룩말 줄무늬를 표시하여 매끄러운 정도를 판단할 수 있게 합니다. |
| [`ANNORESET`](ANNORESET.md) | 주석 객체의 다른 축척 표현을 현재 주석 축척에서의 위치로 되돌립니다. |
| [`ANNOSCALE`](ANNOSCALE.md) | 현재 주석 축척을 설정합니다. 주석 축척은 모델 공간에서 주석 객체의 크기를 결정합니다. |
| [`ANNOUPDATE`](ANNOUPDATE.md) | 주석 객체를 해당 문자, 치수 또는 다중지시선 스타일의 현재 특성에 맞게 업데이트합니다. |
| [`APPLOAD`](APPLOAD.md) | `PLUGINMANAGER`와 같습니다. |
| [`ARC`](ARC.md) | 세 점을 지정하거나 시작점, 중심점, 끝점, 각도, 현 길이, 방향, 반지름을 조합하여 호를 그립니다. |
| [`ARCHIVE`](ARCHIVE.md) | 도면과 외부 종속 파일을 도면 이름을 딴 폴더에 복사합니다. |
| [`ARCTEXT`](ARCTEXT.md) | 선택한 호를 따라 문자를 배치합니다. 글자마다 단일 행 문자 객체를 하나씩 만들고 호를 따라가도록 각각 회전합니다. |
| [`AREA`](AREA.md) | 점을 하나씩 지정한 영역이나 선택한 객체의 면적과 둘레를 측정하고, 더한 면적과 뺀 면적의 누계를 표시합니다. |
| [`ARRAY`](ARRAY.md) | `ARRAYRECT`와 같습니다. |
| [`ARRAY3D`](ARRAY3D.md) | `3DARRAY`와 같습니다. |
| [`ARRAYCLASSIC`](ARRAYCLASSIC.md) | 선택한 객체의 직사각형 배열이나 원형 배열을 설정하고, 미리 보고, 확정하기 전에 변경할 수 있는 Array(배열) 창을 엽니다. |
| [`ARRAYEDIT`](ARRAYEDIT.md) | 연관 배열을 편집합니다. 원본 객체나 개별 항목을 편집하거나 모든 항목을 제자리로 되돌립니다. |
| [`ARRAYPATH`](ARRAYPATH.md) | 선택한 객체를 경로 곡선을 따라 경로에 맞춰 정렬하여 복사합니다. 연관 배열이나 개별 사본으로 만듭니다. |
| [`ARRAYPOLAR`](ARRAYPOLAR.md) | 선택한 객체를 중심점 둘레에 복사합니다. 연관 배열이나 회전된 개별 사본으로 만듭니다. |
| [`ARRAYRECT`](ARRAYRECT.md) | 선택한 객체를 행과 열로 복사합니다. 연관 배열이나 개별 사본으로 만듭니다. |
| [`ATTACH`](ATTACH.md) | 파일을 선택하여 도면에 참조로 부착합니다. 도면, 래스터 이미지, PDF, DWF, DGN, 포인트 클라우드를 부착할 수 있습니다. |
| [`ATTDEF`](ATTDEF.md) | 속성 정의를 만듭니다. 속성 정의는 태그, 프롬프트, 기본값으로 이루어지며, 블록에 포함되면 값을 채워 넣는 문자 필드가 됩니다. |
| [`ATTEDIT`](ATTEDIT.md) | 블록 참조의 속성 값, 문자 옵션, 특성을 변경하는 속성 편집기를 엽니다. |
| [`ATTEXT`](ATTEXT.md) | `DATAEXTRACTION`과 같습니다. |
| [`ATTMAN`](ATTMAN.md) | 블록의 속성 정의를 편집하고, 순서를 바꾸고, 제거하고, 동기화하는 Block Attribute Manager(블록 속성 관리자)를 엽니다. |
| [`ATTREDEF`](ATTREDEF.md) | 블록 참조 하나의 속성을 기준으로 블록의 속성 정의를 다시 정의한 다음, 그 블록의 모든 참조를 업데이트합니다. |
| [`ATTSYNC`](ATTSYNC.md) | 블록 참조의 속성이 블록의 현재 속성 정의와 일치하도록 그 블록의 블록 참조를 업데이트합니다. |
| [`AUDIT`](AUDIT.md) | 도면의 내부 구조에 오류가 있는지 검사하고, 요청하면 복구합니다. |
| [`AUTOCONSTRAIN`](AUTOCONSTRAIN.md) | 객체들이 이미 만나고 정렬된 상태를 바탕으로, 선택한 객체에 기하학적 구속조건을 자동으로 추가합니다. |

### B

| 명령어 | 설명 |
|---|---|
| [`BACKGROUND`](BACKGROUND.md) | 모델 공간 또는 현재 배치의 도면 영역 배경색을 설정합니다. |
| [`BACTION`](BACTION.md) | 블록 편집기에서 동적 블록의 매개변수에 동작을 추가하고, 그 동작이 변경할 객체를 선택합니다. |
| [`BACTIONBAR`](BACTIONBAR.md) | 블록 편집기에서 동적 블록 매개변수의 동작 막대를 표시하거나 숨기거나 재설정합니다. |
| [`BACTIONSET`](BACTIONSET.md) | 블록 편집기에서 동적 블록의 기존 동작이 적용되는 객체를 변경합니다. |
| [`BACTIONTOOL`](BACTIONTOOL.md) | `BACTION`과 같습니다. |
| [`BARRAY`](BARRAY.md) | 블록 편집기에서 동적 블록의 매개변수에 배열 동작을 추가합니다. |
| [`BASE`](BASE.md) | 현재 도면의 삽입 기준점을 설정합니다. |
| [`BASSOCIATE`](BASSOCIATE.md) | 블록 편집기에서 매개변수를 잃은 동작을 호환되는 매개변수에 연결합니다. |
| [`BATTMAN`](BATTMAN.md) | `ATTMAN`과 같습니다. |
| [`BAUTHORPALETTE`](BAUTHORPALETTE.md) | 블록 편집기의 작성 팔레트 패널을 열거나 닫습니다. |
| [`BAUTHORPALETTECLOSE`](BAUTHORPALETTECLOSE.md) | 블록 편집기의 Authoring Palettes(작성 팔레트) 패널을 닫습니다. |
| [`BCLOSE`](BCLOSE.md) | 블록 편집기를 닫습니다. 먼저 변경을 저장할지 묻습니다. |
| [`BCLOSETESTBLOCK`](BCLOSETESTBLOCK.md) | Test Block(테스트 블록) 창을 닫고 블록 편집기로 돌아갑니다. |
| [`BCONSTRUCTION`](BCONSTRUCTION.md) | 블록 편집기에서 형상을 구성 형상으로 바꾸거나 되돌리고, 모든 구성 형상을 표시하거나 숨깁니다. |
| [`BCYCLEORDER`](BCYCLEORDER.md) | 블록 편집기에서 블록 참조의 삽입점으로 순환할 매개변수 그립과 그 순서를 설정합니다. |
| [`BEDIT`](BEDIT.md) | 블록 정의를 블록 편집기에서 열어 형상을 변경하고 동적 매개변수와 동작을 추가할 수 있게 합니다. |
| [`BESETTINGS`](BESETTINGS.md) | 매개변수, 동작, 그립의 색상, 크기, 표시 옵션을 설정하는 블록 편집기 설정 대화상자를 엽니다. |
| [`BGRIPSET`](BGRIPSET.md) | 블록 편집기에서 매개변수가 표시하는 그립의 수를 설정하거나, 그립을 기본 위치로 되돌립니다. |
| [`BLE`](BLE.md) | `BLEND`와 같습니다. |
| [`BLEND`](BLEND.md) | 열린 곡선 두 개의 끝점을 매끄럽게 잇는 스플라인을 만듭니다. |
| [`BLOCK`](BLOCK.md) | 현재 도면에서 선택한 객체로 블록 정의를 만듭니다. |
| [`BLOCKPALETTE`](BLOCKPALETTE.md) | 블록을 찾아보고 도면에 삽입하는 Blocks(블록) 팔레트를 엽니다. |
| [`BLOCKSPALETTE`](BLOCKSPALETTE.md) | `BLOCKPALETTE`와 같습니다. |
| [`BLOCKSPALETTECLOSE`](BLOCKSPALETTECLOSE.md) | Blocks(블록) 팔레트를 닫습니다. |
| [`BLOOKUPTABLE`](BLOOKUPTABLE.md) | 블록 편집기에서 조회(Lookup) 매개변수의 특성 조회 테이블을 편집할 수 있도록 엽니다. |
| [`BMAKE`](BMAKE.md) | `BLOCK`과 같습니다. |
| [`BOUNDARY`](BOUNDARY.md) | 안쪽에 지정한 점 주변의 영역으로 닫힌 폴리라인이나 영역(REGION)을 만듭니다. |
| [`BOX`](BOX.md) | 3D 솔리드 상자 또는 정육면체를 만듭니다. |
| [`BPARAMETER`](BPARAMETER.md) | 블록 편집기에서 블록에 매개변수를 추가하여 동적 블록으로 만듭니다. |
| [`BPARAMETERS`](BPARAMETERS.md) | 블록 편집기에 열려 있는 블록의 매개변수를 나열하는 Parameters Manager(매개변수 관리자) 패널을 열거나 닫습니다. |
| [`BPARAMETERSCLOSE`](BPARAMETERSCLOSE.md) | Parameters Manager(매개변수 관리자) 패널을 닫습니다. |
| [`BREAK`](BREAK.md) | 객체에서 두 점 사이의 부분을 제거하거나 한 점에서 객체를 나눕니다. |
| [`BREAKATPOINT`](BREAKATPOINT.md) | 지정한 점에서 어느 부분도 제거하지 않고 객체를 둘로 나눕니다. |
| [`BROWSER`](BROWSER.md) | 원점 평면, 열린 스케치, 도면의 솔리드 본체를 개요로 보여 주는 브라우저 패널을 열거나 닫습니다. |
| [`BSAVE`](BSAVE.md) | 블록 편집기에 열려 있는 블록의 변경을 저장합니다. |
| [`BSAVEAS`](BSAVEAS.md) | 블록 편집기에 열려 있는 블록을 새 이름의 새 블록 정의로 저장합니다. |
| [`BSAVEFILE`](BSAVEFILE.md) | 블록 편집기에 열려 있는 블록을 별도의 도면 파일로 저장합니다. |
| [`BSCALE`](BSCALE.md) | 선택한 블록 참조의 X, Y, Z 축척을 각각의 삽입점을 기준으로 설정하거나 곱합니다. |
| [`BTABLE`](BTABLE.md) | 블록 편집기에 열려 있는 동적 블록의 Block Properties Table(블록 특성 테이블)을 엽니다. |
| [`BTESTBLOCK`](BTESTBLOCK.md) | 블록 편집기에 열려 있는 블록을 시험해 볼 수 있는 임시 블록 테스트 창을 엽니다. |
| [`BURST`](BURST.md) | 선택한 객체를 분해하고 블록 참조의 속성 값을 일반 문자로 바꿉니다. |
| [`BVHIDE`](BVHIDE.md) | 블록 편집기에서 선택한 객체를 현재 가시성 상태에서 보이지 않게 합니다. |
| [`BVSHOW`](BVSHOW.md) | 블록 편집기에서 선택한 객체를 현재 가시성 상태에서 보이게 합니다. |
| [`BVSTATE`](BVSTATE.md) | 블록 편집기에서 동적 블록의 가시성 상태를 만들거나, 현재로 설정하거나, 이름을 바꾸거나, 삭제합니다. |
| [`BYLAYER`](BYLAYER.md) | 새 객체의 현재 색상을 ByLayer로 설정합니다. |

### C

| 명령어 | 설명 |
|---|---|
| [`CAL`](CAL.md) | 명령행에서 산술식 또는 기하 표현식을 계산하고 결과를 표시합니다. |
| [`CASCADE`](CASCADE.md) | 뷰를 2 × 2 격자의 같은 크기 뷰포트 네 개로 나눕니다. |
| [`CCONSTRAINT`](CCONSTRAINT.md) | 두 점을 함께 있게 하거나 점을 곡선 위에 있게 하는 일치 구속조건을 추가합니다. |
| [`CENTERDISASSOCIATE`](CENTERDISASSOCIATE.md) | 중심 표식과 중심선을 만들 때 사용한 객체에서 분리하여 더 이상 그 객체를 따라가지 않게 합니다. |
| [`CENTERLINE`](CENTERLINE.md) | 두 선 또는 직선 폴리라인 세그먼트 사이에 연관 중심선을 작성합니다. |
| [`CENTERMARK`](CENTERMARK.md) | 원과 호에 연관 중심 표식을 추가합니다. |
| [`CENTERREASSOCIATE`](CENTERREASSOCIATE.md) | 중심 표식이나 중심선을 원, 호 또는 선 한 쌍에 연결하여 따라가게 합니다. |
| [`CENTERRESET`](CENTERRESET.md) | 중심 표식과 중심선을 현재 중심 설정으로 재설정하고 그립으로 변경한 길이를 원래대로 되돌립니다. |
| [`CHAMFER`](CHAMFER.md) | 두 선 사이 또는 폴리라인의 인접한 두 세그먼트 사이의 구석을 두 거리로 모따기합니다. |
| [`CHAMFEREDGE`](CHAMFEREDGE.md) | 3D 솔리드의 선택한 모서리를 두 거리로 모따기합니다. |
| [`CHANGEELEVATION`](CHANGEELEVATION.md) | 블록, COGO 점, 점, 문자, 선, 폴리라인, 피처 라인의 표고를 바꿉니다. 서피스에 맞추거나(선이 삼각형을 가로지르는 곳에 정점 추가), 입력한 표고로 바꾸거나, 입력한 값만큼 올리거나 내립니다. 원본 대신 복사본을 만들거나 차이만 보고할 수도 있습니다. |
| [`CHANGELOG`](CHANGELOG.md) | 프로그램의 릴리스 정보 페이지를 웹 브라우저에서 엽니다. |
| [`CHPROP`](CHPROP.md) | 명령행에서 선택한 객체의 레이어, 색상, 선종류, 선종류 축척, 선가중치 또는 투명도를 변경합니다. |
| [`CHSPACE`](CHSPACE.md) | 선택한 객체를 배치 뷰포트를 통해 모델 공간과 도면 공간 사이에서 이동합니다. 시트에서의 크기와 위치는 유지됩니다. |
| [`CIRCLE`](CIRCLE.md) | 중심점과 반지름 또는 지름, 두 점 또는 세 점, 두 개 또는 세 개의 객체에 접하는 조건으로 원을 그립니다. |
| [`CLEANSCREEN`](CLEANSCREEN.md) | 리본과 고정된 패널을 숨겨 도면이 창을 가득 채우게 합니다. 다시 실행하면 원래대로 표시됩니다. |
| [`CLEAR`](CLEAR.md) | 현재 도면의 모든 내용을 제거하고 빈 새 도면으로 재설정합니다. |
| [`CLIP`](CLIP.md) | 블록 참조, 언더레이, 래스터 이미지 또는 배치 뷰포트를 경계에 맞게 자릅니다. |
| [`CLIPBOUNDARY`](CLIPBOUNDARY.md) | 평면에서 직사각형 또는 닫힌 객체를 기준으로 객체를 자르고, 안쪽 부분이나 바깥쪽 부분 또는 양쪽을 모두 남깁니다. |
| [`CLOSE`](CLOSE.md) | 현재 도면 탭을 닫습니다. |
| [`CLOSEALL`](CLOSEALL.md) | 열려 있는 모든 도면을 닫습니다. |
| [`CLR`](CLR.md) | `CLEAR`와 같습니다. |
| [`COLOR`](COLOR.md) | 새 객체에 지정할 색상을 설정합니다. |
| [`COLOUR`](COLOUR.md) | `COLOR`와 같습니다. |
| [`COMMANDHISTORY`](COMMANDHISTORY.md) | 명령행의 텍스트를 나열하는 Command History(명령 기록) 팔레트를 표시하거나 숨깁니다. |
| [`COMMANDLINE`](COMMANDLINE.md) | 명령행을 표시합니다. |
| [`COMMANDLINEHIDE`](COMMANDLINEHIDE.md) | 명령행을 숨깁니다. |
| [`COMMANDLINETOGGLE`](COMMANDLINETOGGLE.md) | 명령행이 숨겨져 있으면 표시하고, 표시되어 있으면 숨깁니다. |
| [`COMPARE`](COMPARE.md) | 현재 도면과 다른 DWG 또는 DXF 파일의 차이를 표시하고, 차이를 하나씩 차례로 살펴볼 수 있게 합니다. |
| [`CONE`](CONE.md) | 3D 솔리드 원추를 만들거나, 상단 반지름을 지정하면 잘린 원추를 만듭니다. |
| [`CONFORMDRAINAGE`](CONFORMDRAINAGE.md) | 실측한 관 측정점을 설계 관로와 평면 위치, 표고, 경사에서 비교하고, 실측 집수정 중심을 설계 집수정과 비교하여 적합성 보고서를 텍스트와 CSV로 저장합니다. |
| [`CONFORMPOINT`](CONFORMPOINT.md) | 실측 COGO 점을 설계 COGO 점(집수정, 말뚝, 볼트, 측설점)과 평면 위치 및 표고에서 비교하고, 적합성 보고서를 텍스트와 CSV로 저장합니다. |
| [`CONFORMSTRING`](CONFORMSTRING.md) | 실측 COGO 점을 설계 스트링(연석, 방호벽, 가장자리 선)과 평면 위치 및 표고에서 비교하고, 적합성 보고서를 텍스트와 CSV로 저장합니다. |
| [`CONFORMSURFACE`](CONFORMSURFACE.md) | 실측 COGO 점을 설계 서피스(또는 그 아래 일정 깊이의 층)와 비교하고, 적합성 보고서를 텍스트와 CSV로 저장합니다. |
| [`CONSTRAINTBAR`](CONSTRAINTBAR.md) | 선택한 객체의 기하학적 구속조건 막대를 표시하거나 숨기거나 재설정합니다. |
| [`CONSTRAINTSETTINGS`](CONSTRAINTSETTINGS.md) | AUTOCONSTRAIN이 적용할 구속조건 유형과 그 순서, 공차를 정하는 자동 구속 설정을 엽니다. |
| [`CONSTRUCTIONLINE`](CONSTRUCTIONLINE.md) | `XLINE`과 같습니다. |
| [`CONTENTBROWSER`](CONTENTBROWSER.md) | ADCENTER와 같은 창인 Design Center(디자인 센터)를 엽니다. |
| [`CONVERTCADPOINTS`](CONVERTCADPOINTS.md) | POINT 객체를 COGO 점으로 변환하며, 점마다 설명을 묻습니다. |
| [`CONVTONURBS`](CONVTONURBS.md) | 서피스와 솔리드를 NURBS 서피스로 변환합니다. |
| [`CONVTOSOLID`](CONVTOSOLID.md) | 닫힌 메시, 다각형 메시, 폴리면 메시를 3D 솔리드로 변환합니다. |
| [`CONVTOSURFACE`](CONVTOSURFACE.md) | 메시, 다각형 메시, 다면 메시, 3D 솔리드, 영역을 서피스 객체로 변환합니다. |
| [`COPY`](COPY.md) | 선택한 객체를 기준점에서 잰 위치에 하나 이상 복사합니다. |
| [`COPYBASE`](COPYBASE.md) | 선택한 객체를 지정한 기준점과 함께 클립보드에 복사합니다. |
| [`COPYCLIP`](COPYCLIP.md) | 선택 항목의 왼쪽 아래 구석을 기준점으로 하여 선택한 객체를 클립보드에 복사합니다. |
| [`COPYTOLAYER`](COPYTOLAYER.md) | 선택한 객체를 지정한 객체의 레이어로 복사한 다음 사본을 이동할 수 있게 합니다. |
| [`CORRIDOREXTRACTSURFACES`](CORRIDOREXTRACTSURFACES.md) | Create Corridor Surfaces(코리더 서피스 만들기) 창에서 코리더의 서피스로 정적 TIN 서피스를 만듭니다. |
| [`COUNT`](COUNT.md) | 블록 참조나 선택한 다른 객체의 개수를 세고, 도면에서 강조 표시하며, 겹친 중복 객체를 표시합니다. |
| [`COUNTAREA`](COUNTAREA.md) | 개수 세기 모드와 Count(개수) 팔레트에서 개수를 셀 영역을 설정합니다. |
| [`COUNTCLOSE`](COUNTCLOSE.md) | 개수 세기 모드를 끝내고 도면을 일반 표시 상태로 되돌립니다. |
| [`COUNTFIELD`](COUNTFIELD.md) | 현재 개수를 표시하고 도면과 함께 업데이트되는 여러 줄 문자 필드를 배치합니다. |
| [`COUNTLIST`](COUNTLIST.md) | 도면의 모든 블록을 개수와 함께 나열하는 Count(개수) 팔레트를 엽니다. |
| [`COUNTLISTCLOSE`](COUNTLISTCLOSE.md) | Count(개수) 팔레트를 닫습니다. |
| [`COUNTTABLE`](COUNTTABLE.md) | 블록과 개수를 나열하는 표를 삽입합니다. 각 개수는 필드로 최신 상태를 유지합니다. |
| [`CPCONSTRAINT`](CPCONSTRAINT.md) | 점이 원이나 호의 중심에 머물도록 구속합니다. |
| [`CREATEALIGNMENT`](CREATEALIGNMENT.md) | 선 또는 폴리라인으로 선형을 만듭니다. |
| [`CREATEASSEMBLY`](CREATEASSEMBLY.md) | 도로의 좌우 반단면으로 이루어진 어셈블리를 만듭니다. |
| [`CREATEBLOCKSFROMPOINTS`](CREATEBLOCKSFROMPOINTS.md) | COGO 점을 번호, 표고, 설명을 속성으로 가진 블록 참조로 바꿉니다. |
| [`CREATECOMPOSITESURFACE`](CREATECOMPOSITESURFACE.md) | 여러 서피스로 TIN 서피스 하나를 만듭니다. 순서대로 붙여넣거나(최신 데이터가 있는 곳에서는 최신 데이터가 우선), 모든 곳에서 가장 낮은 서피스 또는 가장 높은 서피스를 사용합니다. 원본이 바뀌면 따라서 바뀝니다. |
| [`CREATECORRIDOR`](CREATECORRIDOR.md) | 선형을 따라 어셈블리로 코리더를 만듭니다. |
| [`CREATECROPSURFACE`](CREATECROPSURFACE.md) | 다른 서피스에서 자르기 영역 안에 있는 부분으로 TIN 서피스를 만듭니다. 새 도면, 열린 도면 또는 기존 도면에 만들 수 있습니다. |
| [`CREATECURBRETURN`](CREATECURBRETURN.md) | 두 도로 사이의 모퉁이를 둥글게 만드는 가각(curb return) 선형을 만듭니다. |
| [`CREATEDETACHEDGRADINGSURF`](CREATEDETACHEDGRADINGSURF.md) | 정지 그룹의 서피스로 정적 TIN 서피스를 만듭니다(Select Grading Group 창에서 선택한 다음 Create Surface 창에서 설정). |
| [`CREATEFEATURELINE`](CREATEFEATURELINE.md) | 선과 폴리라인으로 피처 라인을 만듭니다. |
| [`CREATEFEATURELINEFROMALIGN`](CREATEFEATURELINEFROMALIGN.md) | 선형을 따라 피처 라인을 만들고, 표고는 선형의 종단 중 하나에서 가져옵니다. |
| [`CREATEFEATURELINES`](CREATEFEATURELINES.md) | 선, 호, 폴리라인을 피처 라인으로 변환합니다. 창에서 사이트, 이름, 스타일, 레이어, 표고, 솎아내기를 설정합니다. |
| [`CREATEGRADINGGROUP`](CREATEGRADINGGROUP.md) | 빈 정지 그룹을 만들거나, 선택한 정지(grading)를 담은 정지 그룹을 만듭니다. |
| [`CREATEINTERSECTION`](CREATEINTERSECTION.md) | 서로 교차하거나 만나는 두 선형의 교차로를 만듭니다. |
| [`CREATEMASSHAULLINE`](CREATEMASSHAULLINE.md) | 측점과 누가토량의 쌍으로 단면 검토선 그룹의 토적곡선(mass haul line)을 만듭니다. |
| [`CREATEOFFSETALIGNMENT`](CREATEOFFSETALIGNMENT.md) | 다른 선형을 일정한 거리로 따라가는 간격띄우기 선형을 만듭니다. |
| [`CREATEOFFSETPROFILE`](CREATEOFFSETPROFILE.md) | 상위 선형의 종단으로 간격띄우기 선형의 종단을 만듭니다. |
| [`CREATEPARCEL`](CREATEPARCEL.md) | 선과 폴리라인으로 필지 경계선과 그 경계선이 둘러싸는 필지를 만듭니다. |
| [`CREATEPARCELBYLAYOUT`](CREATEPARCELBYLAYOUT.md) | Parcel Layout Tools(필지 배치 도구) 도구막대를 열어 필지 경계선을 그리고 필지를 분할, 결합, 편집합니다. |
| [`CREATEPARCELFROMOBJECTS`](CREATEPARCELFROMOBJECTS.md) | 선, 호, 폴리라인을 필지 경계선과 그 경계선이 둘러싸는 필지로 변환합니다. 창에서 사이트, 스타일, 레이어, 레이블을 설정합니다. |
| [`CREATEPARCELROW`](CREATEPARCELROW.md) | 선택한 필지를 가로지르는 선형을 따라 도로 용지(right of way) 필지를 만듭니다. |
| [`CREATEPIPENETWORK`](CREATEPIPENETWORK.md) | 지정한 점마다 구조물을 두고 그 사이를 관으로 연결한 중력식 관망을 만듭니다. |
| [`CREATEPOINTGROUP`](CREATEPOINTGROUP.md) | 점 번호, 표고, 이름, 설명, 다른 그룹 또는 조회로 점 그룹을 만드는 Point Group Properties(점 그룹 특성) 창을 엽니다. |
| [`CREATEPOINTLABELSTYLE`](CREATEPOINTLABELSTYLE.md) | 점 레이블 스타일을 만들어 COGO 점에 적용합니다. |
| [`CREATEPOINTS`](CREATEPOINTS.md) | 지정한 위치에 COGO 점을 만듭니다. |
| [`CREATEPOINTSFROMCORRIDOR`](CREATEPOINTSFROMCORRIDOR.md) | 코리더의 측점에서 선택한 점 코드에 해당하는 COGO 점을 만들어 새 점 그룹에 넣습니다. |
| [`CREATEPRESSURENETWORK`](CREATEPRESSURENETWORK.md) | 지정한 점을 지나는 관으로 압력 관망을 만듭니다. |
| [`CREATEPROFILE`](CREATEPROFILE.md) | PVI를 지정하여 선형에 계획 종단을 만듭니다. |
| [`CREATEPROFILEVIEW`](CREATEPROFILEVIEW.md) | 선형과 그 종단의 종단 뷰를 만듭니다. |
| [`CREATESAMPLELINES`](CREATESAMPLELINES.md) | 선형을 따라 단면 검토선을 배치하고 단면 검토선 그룹을 만듭니다. |
| [`CREATESECTIONVIEWS`](CREATESECTIONVIEWS.md) | 단면 검토선 그룹에 있는 단면 검토선의 횡단 뷰를 만듭니다. |
| [`CREATESITE`](CREATESITE.md) | 필지, 필지 경계선, 피처 라인을 담는 컨테이너인 빈 사이트를 만듭니다. |
| [`CREATESKETCH`](CREATESKETCH.md) | 평면에서 스케치를 엽니다. 스케치를 마칠 때까지 그 평면을 UCS로 설정하고, 뷰를 평면의 정면으로 돌리고, 스냅을 켭니다. |
| [`CREATESURFACE`](CREATESURFACE.md) | Create Surface(서피스 만들기) 창에서 빈 서피스를 만듭니다. -CREATESURFACE는 명령행에서 점으로 TIN 서피스를 작성합니다. |
| [`CREATESURFACEFROMPOINTCLOUD`](CREATESURFACEFROMPOINTCLOUD.md) | SURFACEFROMPOINTCLOUD와 같습니다. |
| [`CREATESURFACEGRIDFROMDEM`](CREATESURFACEGRIDFROMDEM.md) | DEM 파일(ESRI ASCII 또는 이진 그리드, GeoTIFF 또는 USGS DEM)로 그리드 서피스를 만듭니다. |
| [`CREATESURFACEPROFILE`](CREATESURFACEPROFILE.md) | TIN 서피스에서 샘플링하여 선형의 종단을 만듭니다. |
| [`CREATESURVEYFIGURE`](CREATESURVEYFIGURE.md) | 닫힌 폴리라인으로 측량 피겨를 만듭니다. |
| [`CUI`](CUI.md) | 사용자 리본 패널을 만들고 키보드 단축키를 편집할 수 있는 Customize User Interface(사용자 인터페이스 사용자화) 대화상자를 엽니다. |
| [`CUIEXPORT`](CUIEXPORT.md) | 키보드 단축키를 텍스트 파일로 저장합니다. |
| [`CUIIMPORT`](CUIIMPORT.md) | 텍스트 파일의 키보드 단축키를 단축키 목록에 로드합니다. |
| [`CUILOAD`](CUILOAD.md) | `CUIIMPORT`와 같습니다. |
| [`CUTBASE`](CUTBASE.md) | 선택한 객체를 지정한 기준점과 함께 클립보드에 복사하고 도면에서 제거합니다. |
| [`CUTCLIP`](CUTCLIP.md) | 선택한 객체를 클립보드에 복사하고 도면에서 제거합니다. |
| [`CUTFILLMAP`](CUTFILLMAP.md) | 두 서피스의 절토/성토 맵입니다. 0을 가운데에 두고 색상을 입힌 차이 서피스, 영선(차이가 0인 선)과 그 밖의 등고선, 동/북 그리드 또는 선형을 따라 배치한 차이 레이블, 면적과 토량이 있는 범례, 표를 만듭니다. |
| [`CVADD`](CVADD.md) | NURBS 서피스에 조정 정점 행을 추가합니다. |
| [`CVHIDE`](CVHIDE.md) | CVSHOW로 표시한 모든 제어망(control net)을 숨깁니다. |
| [`CVREBUILD`](CVREBUILD.md) | 스플라인 또는 NURBS 서피스를 새로운 조정 정점 수와 차수로 재구성합니다. |
| [`CVREMOVE`](CVREMOVE.md) | NURBS 서피스에서 조정 정점 행 하나를 제거합니다. |
| [`CVSHOW`](CVSHOW.md) | NURBS 서피스의 조정 정점을 표시합니다. |
| [`CYLINDER`](CYLINDER.md) | 밑면이 원형 또는 타원형인 3D 솔리드 원통을 만듭니다. |

### D

| 명령어 | 설명 |
|---|---|
| [`DATAEXTRACTION`](DATAEXTRACTION.md) | 객체 특성과 블록 속성 값을 도면의 표나 외부 파일 또는 둘 다로 추출합니다. |
| [`DATALINK`](DATALINK.md) | 표와 외부 스프레드시트 또는 CSV 파일 사이의 링크를 관리하고 링크된 표를 삽입합니다. |
| [`DATALINKUPDATE`](DATALINKUPDATE.md) | 링크된 표를 원본 파일에서 업데이트하거나 링크된 표를 원본 파일에 다시 씁니다. |
| [`DBLIST`](DBLIST.md) | 도면에 있는 모든 객체의 기본 데이터를 명령행에 표시합니다. |
| [`DCALIGNED`](DCALIGNED.md) | 두 점 사이, 점과 선 사이 또는 두 선 사이의 실제 거리에 치수 구속조건을 추가합니다. |
| [`DCANGULAR`](DCANGULAR.md) | 두 선 사이의 각도, 호의 각도 또는 세 점 사이의 각도에 치수 구속조건을 추가합니다. |
| [`DCCONVERT`](DCCONVERT.md) | 연관 치수를 치수 구속조건으로 변환합니다. |
| [`DCDIAMETER`](DCDIAMETER.md) | 원 또는 호의 지름에 치수 구속조건을 추가합니다. |
| [`DCDISPLAY`](DCDISPLAY.md) | 선택한 객체의 동적 치수 구속조건을 표시하거나 숨깁니다. |
| [`DCE`](DCE.md) | `DIMCENTER`와 같습니다. |
| [`DCFORM`](DCFORM.md) | 치수 구속조건을 동적 형식과 주석 형식 사이에서 전환하거나, 새 구속조건의 형식을 설정합니다. |
| [`DCHIDE`](DCHIDE.md) | 선택한 객체의 치수 구속조건을 숨깁니다. |
| [`DCHIDEALL`](DCHIDEALL.md) | 도면의 모든 치수 구속조건을 숨깁니다. |
| [`DCHORIZONTAL`](DCHORIZONTAL.md) | 두 점 사이의 수평(X) 거리에 치수 구속조건을 추가합니다. |
| [`DCLINEAR`](DCLINEAR.md) | 두 점 사이의 수평 거리 또는 수직 거리에 치수 구속조건을 추가합니다. |
| [`DCONSTRAINT`](DCONSTRAINT.md) | 선택한 선의 길이 또는 선택한 원이나 호의 크기를 입력한 값으로 구속합니다. |
| [`DCRADIUS`](DCRADIUS.md) | 원 또는 호의 반지름에 치수 구속조건을 추가합니다. |
| [`DCSHOW`](DCSHOW.md) | 선택한 객체의 치수 구속조건을 표시합니다. |
| [`DCSHOWALL`](DCSHOWALL.md) | 도면의 모든 치수 구속조건을 표시합니다. |
| [`DCVERTICAL`](DCVERTICAL.md) | 두 점 사이의 수직(Y) 거리에 치수 구속조건을 추가합니다. |
| [`DDCOLOR`](DDCOLOR.md) | `COLOR`와 같습니다. |
| [`DDEDIT`](DDEDIT.md) | 단일 행 문자, 여러 줄 문자, 속성, 치수 또는 지시선의 문자를 그 자리에서 편집합니다. |
| [`DDIM`](DDIM.md) | `DIMSTYLE`과 같습니다. |
| [`DDPTYPE`](DDPTYPE.md) | `PTYPE`과 같습니다. |
| [`DDUNITS`](DDUNITS.md) | `UNITS`와 같습니다. |
| [`DE`](DE.md) | `DESELECT`와 같습니다. |
| [`DELCONSTRAINT`](DELCONSTRAINT.md) | 선택한 객체에서 모든 기하학적 구속조건과 치수 구속조건을 제거합니다. |
| [`DELVERTEX`](DELVERTEX.md) | 폴리라인 정점 근처를 지정하여 정점을 제거합니다. |
| [`DESELALL`](DESELALL.md) | `DESELECT`와 같습니다. |
| [`DESELECT`](DESELECT.md) | 현재 선택을 해제합니다. |
| [`DGNADJUST`](DGNADJUST.md) | DGN 언더레이의 페이드, 대비, 단색 표시를 변경합니다. |
| [`DGNATTACH`](DGNATTACH.md) | DGN 파일을 도면에 언더레이로 부착합니다. |
| [`DGNCLIP`](DGNCLIP.md) | DGN 언더레이의 자르기 경계를 설정하거나, 켜거나 끄거나, 삭제합니다. |
| [`DGNIMPORT`](DGNIMPORT.md) | DGN 파일의 요소를 도면 객체로 가져옵니다. |
| [`DIM`](DIM.md) | 한 명령으로 여러 종류의 치수를 작성합니다. 치수의 종류는 선택한 객체나 점에 따라 정해집니다. |
| [`DIMALIGNED`](DIMALIGNED.md) | 두 치수보조선 원점을 잇는 선과 평행한 선형 치수를 작성합니다. |
| [`DIMANGULAR`](DIMANGULAR.md) | 두 선 사이의 각도, 호의 각도, 원 위의 각도 또는 세 점으로 지정한 각도를 측정합니다. |
| [`DIMARC`](DIMARC.md) | 호 또는 폴리라인 호 세그먼트를 따라 길이를 측정합니다. |
| [`DIMBASELINE`](DIMBASELINE.md) | 모두 기준 치수와 같은 첫 번째 치수보조선에서 시작하는 일련의 치수를 작성합니다. |
| [`DIMBREAK`](DIMBREAK.md) | 다른 객체가 치수선과 치수보조선을 교차하는 곳에 끊기를 추가하거나 제거합니다. |
| [`DIMCENTER`](DIMCENTER.md) | 원이나 호의 중심에 두 선으로 이루어진 간단한 십자를 그립니다. |
| [`DIMCONSTRAINT`](DIMCONSTRAINT.md) | 치수 구속조건의 유형을 묻고 그에 맞는 구속조건 명령을 실행합니다. |
| [`DIMCONTINUE`](DIMCONTINUE.md) | 앞 치수의 두 번째 치수보조선에서 시작하는 치수를 연속해서 작성합니다. |
| [`DIMDIAMETER`](DIMDIAMETER.md) | 원이나 호의 지름 치수를 작성합니다. |
| [`DIMDISASSOCIATE`](DIMDISASSOCIATE.md) | 치수와 측정 대상 객체 사이의 연관을 제거합니다. |
| [`DIMEDIT`](DIMEDIT.md) | 치수 문자를 재설정, 대치 또는 회전하거나, 치수의 치수보조선을 기울입니다. |
| [`DIMINSPECT`](DIMINSPECT.md) | 레이블과 검사 비율이 있는 검사 프레임을 치수에 추가하거나 제거합니다. |
| [`DIMJOG`](DIMJOG.md) | `DIMJOGGED`와 같습니다. |
| [`DIMJOGGED`](DIMJOGGED.md) | 중심이 멀리 있거나 시트를 벗어난 호와 원에 꺾기 반지름 치수를 작성합니다. |
| [`DIMJOGLINE`](DIMJOGLINE.md) | 선형 또는 정렬 치수에 꺾기 선을 추가하거나 제거합니다. |
| [`DIMLINEAR`](DIMLINEAR.md) | 수평, 수직 또는 회전된 선형 치수를 작성합니다. |
| [`DIMORDINATE`](DIMORDINATE.md) | 현재 UCS의 원점에서 점까지의 X 또는 Y 거리를 표시하는 세로좌표 치수를 작성합니다. |
| [`DIMOVERRIDE`](DIMOVERRIDE.md) | 치수 스타일은 바꾸지 않고 선택한 치수에서만 스타일 설정을 재지정하거나, 그 재지정을 지웁니다. |
| [`DIMRADIUS`](DIMRADIUS.md) | 원이나 호의 반지름 치수를 작성합니다. |
| [`DIMREASSOCIATE`](DIMREASSOCIATE.md) | 선택한 치수를 도면의 점이나 객체에 연결하여 해당 형상이 변경될 때 업데이트되게 합니다. |
| [`DIMSPACE`](DIMSPACE.md) | 선형 및 정렬 치수를 기준 치수에서부터 균등한 간격으로 배치하거나 나란히 맞춥니다. |
| [`DIMSTYLE`](DIMSTYLE.md) | 치수 스타일을 만들고, 편집하고, 비교하고, 현재 스타일로 설정하는 치수 스타일 관리자를 엽니다. |
| [`DIMTED`](DIMTED.md) | `DIMTEDIT`와 같습니다. |
| [`DIMTEDIT`](DIMTEDIT.md) | 치수 문자를 이동, 자리맞추기, 재설정 또는 회전합니다. |
| [`DIST`](DIST.md) | 두 점 사이의 거리와 각도, X, Y, Z 간격을 측정합니다. |
| [`DIVIDE`](DIVIDE.md) | 객체를 지정한 수의 세그먼트로 나누어, 객체를 따라 같은 간격으로 점 객체나 블록을 배치합니다. |
| [`DJO`](DJO.md) | `DIMJOGGED`와 같습니다. |
| [`DOCXIMPORT`](DOCXIMPORT.md) | Word 문서를 변환하여 한 페이지를 현재 도면으로 가져옵니다. |
| [`DONATE`](DONATE.md) | 웹 브라우저에서 프로젝트의 기부 페이지를 엽니다. |
| [`DONUT`](DONUT.md) | 안쪽 지름과 바깥쪽 지름을 지정하여 채워진 고리 또는 채워진 원을 그립니다. |
| [`DRAPEIMAGE`](DRAPEIMAGE.md) | 지형 위의 항공사진처럼, 위에서 내려다본 모습대로 메시 위에 이미지를 덮어씌웁니다. |
| [`DRAWFEATURELINE`](DRAWFEATURELINE.md) | 피처 라인을 점별로 그리며, 각 점의 표고를 경사(%), 비탈 비율, 표고, 표고 차이 또는 서피스로 지정합니다. |
| [`DRAWINGRECOVERY`](DRAWINGRECOVERY.md) | 세션이 끝날 때 저장되지 않은 도면의 복구 사본과 그 세션에서 열려 있던 도면을 나열하여 다시 열 수 있게 합니다. |
| [`DRAWORDER`](DRAWORDER.md) | 겹치는 객체 중 어느 것을 위에 그릴지 변경합니다. 객체를 맨 앞으로 가져오거나, 맨 뒤로 보내거나, 다른 객체의 위나 아래에 놓습니다. |
| [`DSETTINGS`](DSETTINGS.md) | 스냅과 그리드, 극좌표 추적, 객체 스냅, 동적 입력, 빠른 특성, 선택 순환을 설정하는 제도 설정 대화상자를 엽니다. |
| [`DSPACE`](DSPACE.md) | `DIMSPACE`와 같습니다. |
| [`DVIEW`](DVIEW.md) | 비틀기 각도만큼 뷰를 시선 축을 중심으로 회전합니다. |
| [`DWFADJUST`](DWFADJUST.md) | DWF 언더레이의 페이드, 대비, 단색 표시를 변경합니다. |
| [`DWFATTACH`](DWFATTACH.md) | DWF 또는 DWFx 파일의 시트를 도면에 언더레이로 부착합니다. |
| [`DWFCLIP`](DWFCLIP.md) | DWF 언더레이를 직사각형 또는 다각형 경계로 자르거나, 자르기를 켜거나 끄거나 제거합니다. |
| [`DWGPROP`](DWGPROP.md) | `DWGPROPS`와 같습니다. |
| [`DWGPROPS`](DWGPROPS.md) | 현재 도면의 파일 정보를 표시하고 제목, 주제, 작성자, 키워드, 주석, 하이퍼링크 기준, 사용자 정의 특성을 편집합니다. |
| [`DWGUNITS`](DWGUNITS.md) | 도면의 측정 단위를 변경하고, 모든 객체가 실제 크기를 유지하도록 모델 공간의 축척을 조정합니다. |

### E

| 명령어 | 설명 |
|---|---|
| [`EATTEXT`](EATTEXT.md) | `DATAEXTRACTION`과 같습니다. |
| [`ECONSTRAINT`](ECONSTRAINT.md) | 동일 구속조건을 적용합니다. 선과 폴리라인의 직선 세그먼트는 길이가 같아지고, 원과 호는 반지름이 같아집니다. |
| [`EDCONSTRAINT`](EDCONSTRAINT.md) | 동일 거리 구속조건을 적용하여 두 점 사이의 거리를 다른 두 점 사이의 거리와 같게 유지합니다. |
| [`EDGE`](EDGE.md) | 3D 면의 개별 모서리를 표시하거나 숨깁니다. |
| [`EDGESURF`](EDGESURF.md) | 끝과 끝이 만나는 네 모서리 사이에 다각형 메시를 작성합니다. |
| [`EDITALIGNMENTGEOMETRY`](EDITALIGNMENTGEOMETRY.md) | 선형의 PI를 이동합니다. |
| [`EDITCORRIDORPROPERTIES`](EDITCORRIDORPROPERTIES.md) | 코리더의 구간, 구간마다 어셈블리를 적용하는 간격, 폭 대상과 표고 대상 및 서피스 대상을 변경합니다. |
| [`EDITFEATURELINE`](EDITFEATURELINE.md) | 피처 라인의 점과 표고를 편집합니다. |
| [`EDITPROFILEGEOMETRY`](EDITPROFILEGEOMETRY.md) | 종단 뷰에서 종단의 PVI를 이동합니다. |
| [`ELLIPSE`](ELLIPSE.md) | 중심, 축 끝점, 단축을 지정하여 타원 또는 타원형 호를 그립니다. |
| [`ERASE`](ERASE.md) | 선택한 객체를 도면에서 제거합니다. |
| [`ETRANSMIT`](ETRANSMIT.md) | 도면과 외부 종속 파일을 하나의 ZIP 파일로 묶습니다. |
| [`EXIT`](EXIT.md) | 저장하지 않은 변경이 있는 도면을 먼저 확인한 뒤 프로그램을 닫습니다. |
| [`EXPLODE`](EXPLODE.md) | 폴리라인, 블록, 치수, 해치 같은 복합 객체를 단순한 객체로 분해합니다. |
| [`EXPORT`](EXPORT.md) | 현재 플롯 설정을 사용하여 현재 배치 또는 모델 공간을 PDF, SVG 또는 DWF 파일로 바로 내보냅니다. |
| [`EXPORTDWF`](EXPORTDWF.md) | 현재 플롯 설정을 사용하여 현재 배치 또는 모델 공간을 DWF 파일로 바로 내보냅니다. |
| [`EXPORTPDF`](EXPORTPDF.md) | 현재 플롯 설정을 사용하여 현재 배치 또는 모델 공간을 PDF 파일로 바로 내보냅니다. |
| [`EXPORTSTEP`](EXPORTSTEP.md) | 도면의 3D 객체를 STEP 파일로 내보냅니다. 솔리드는 정확한 B-rep으로 내보냅니다. |
| [`EXPORTSTL`](EXPORTSTL.md) | 도면의 3D 객체를 이진 STL 파일로 내보냅니다. |
| [`EXPORTSVG`](EXPORTSVG.md) | 현재 플롯 설정을 사용하여 현재 배치 또는 모델 공간을 SVG 파일로 바로 내보냅니다. |
| [`EXTEND`](EXTEND.md) | 선, 호, 열린 폴리라인, 그 밖의 열린 곡선을 경계 모서리에 닿도록 연장합니다. |
| [`EXTENDGRADE`](EXTENDGRADE.md) | 설계의 가장자리를 그 경사 그대로 연장해 새로운 이름의 3D 스트링을 만듭니다. 지정한 거리까지, 스트링까지, 스트링이나 두 스트링이 이루는 면을 지나서, 또는 서피스까지 연장할 수 있습니다. 선형은 있어도 되고 없어도 되며, 서피스 스트립, 서피스까지의 비탈면, 표를 선택적으로 만들 수 있습니다. |
| [`EXTERNALREFERENCES`](EXTERNALREFERENCES.md) | 도면에 부착된 도면, 이미지, 언더레이를 나열하고 관리하는 외부 참조 패널을 엽니다. |
| [`EXTERNALREFERENCESCLOSE`](EXTERNALREFERENCESCLOSE.md) | 외부 참조 패널을 닫습니다. |
| [`EXTRACTINTERSECTIONS`](EXTRACTINTERSECTIONS.md) | 서피스와 솔리드가 서로 만나는 곳에 곡선을 그립니다. |
| [`EXTRIM`](EXTRIM.md) | 절단 경계의 한쪽에 있는 모든 객체를 한 번에 자릅니다. |
| [`EXTRUDE`](EXTRUDE.md) | 닫히거나 열린 2D 프로파일을 돌출하여 3D 솔리드 또는 서피스를 만듭니다. |

### F

| 명령어 | 설명 |
|---|---|
| [`FBXEXPORT`](FBXEXPORT.md) | 시각화 도구에서 사용할 수 있도록 도면의 3D 객체를 이진 FBX 파일로 내보냅니다. |
| [`FEATURELINESFROMCORRIDOR`](FEATURELINESFROMCORRIDOR.md) | 코리더의 피처 라인을 직접 선택하거나, 코리더별로, 또는 다각형 안에서 골라 피처 라인으로 추출합니다. |
| [`FI`](FI.md) | `FILTER`와 같습니다. |
| [`FIELD`](FIELD.md) | 필드 대화상자를 열고, 선택한 필드를 스스로 갱신되는 여러 줄 문자로 배치합니다. |
| [`FILESPALETTE`](FILESPALETTE.md) | 폴더의 하위 폴더와 도면을 나열하는 파일 팔레트를 엽니다. 도면을 두 번 클릭하여 열거나 도면 영역으로 끌어 블록으로 삽입할 수 있습니다. |
| [`FILESPALETTECLOSE`](FILESPALETTECLOSE.md) | 파일 팔레트를 닫습니다. |
| [`FILLET`](FILLET.md) | 두 객체 사이의 구석을 설정한 반지름의 호로 둥글게 하거나, 폴리라인의 모든 구석을 둥글게 합니다. |
| [`FILLETEDGE`](FILLETEDGE.md) | 3D 솔리드의 모서리를 설정한 반지름으로 둥글게 모깎기합니다. |
| [`FILTER`](FILTER.md) | 모두/하나 이상 논리와 그룹으로 조합한 조건에 맞는 객체를 선택하는 필터 대화상자를 엽니다. |
| [`FIND`](FIND.md) | 도면에서 문자를 검색하고 바꾸는 찾기 및 바꾸기 대화상자를 엽니다. |
| [`FINDNONPURGEABLE`](FINDNONPURGEABLE.md) | PURGE가 소거하지 않고 남기는 명명된 항목을 종류별로 명령행에 나열합니다. |
| [`FINISHSKETCH`](FINISHSKETCH.md) | CREATESKETCH로 시작한 스케치를 끝내고, 변경되었던 UCS와 스냅 설정을 복원합니다. |
| [`FITSPLINE`](FITSPLINE.md) | `SPLINEFIT`과 같습니다. |
| [`FLATSHOT`](FLATSHOT.md) | 3D 솔리드, 서피스, 영역의 보이는 모서리와 실루엣을 Z=0인 XY 평면에 투영합니다. |
| [`FLATTEN`](FLATTEN.md) | 선택한 객체를 Z=0인 XY 평면으로 이동합니다. |
| [`FROM`](FROM.md) | 다른 명령이 점을 묻는 동안 기준점에서 일정한 간격만큼 떨어진 점을 지정합니다. |
| [`FXCONSTRAINT`](FXCONSTRAINT.md) | 점 또는 객체 전체를 현재 위치에 고정하는 고정 구속조건을 적용합니다. |

### G

| 명령어 | 설명 |
|---|---|
| [`GAPCHECK`](GAPCHECK.md) | 선택한 곡선의 연결되지 않은 끝 사이에 있는 작은 틈을 찾아 차례로 살펴봅니다. 도면은 변경하지 않습니다. |
| [`GCCOINCIDENT`](GCCOINCIDENT.md) | 두 점을 함께 있게 하거나 점을 곡선 위에 있게 하는 일치 구속조건을 적용합니다. |
| [`GCCOLLINEAR`](GCCOLLINEAR.md) | 두 선을 같은 무한 직선 위에 놓이게 하는 동일선상 구속조건을 적용합니다. |
| [`GCCONCENTRIC`](GCCONCENTRIC.md) | 두 원, 호, 타원 또는 폴리라인 호 세그먼트가 같은 중심을 공유하게 합니다. |
| [`GCEQUAL`](GCEQUAL.md) | 선이나 폴리라인 세그먼트의 길이를 같게 하거나, 원과 호의 반지름을 같게 합니다. |
| [`GCFIX`](GCFIX.md) | 점이나 객체 전체를 제자리에 고정하여 다른 구속조건이 이동시킬 수 없게 합니다. |
| [`GCHIDE`](GCHIDE.md) | 선택한 객체의 기하학적 구속조건 막대를 숨깁니다. |
| [`GCHIDEALL`](GCHIDEALL.md) | 현재 공간에 있는 모든 객체의 기하학적 구속조건 막대를 숨깁니다. |
| [`GCHORIZONTAL`](GCHORIZONTAL.md) | 선, 폴리라인 세그먼트, 문자 또는 타원 축, 또는 두 점을 지나는 선을 현재 좌표계의 X축과 평행하게 합니다. |
| [`GCPARALLEL`](GCPARALLEL.md) | 두 객체 중 두 번째 객체를 첫 번째 객체와 평행하게 합니다. |
| [`GCPERPENDICULAR`](GCPERPENDICULAR.md) | 두 객체 중 두 번째 객체를 첫 번째 객체와 직교하게 합니다. |
| [`GCRESET`](GCRESET.md) | 선택한 객체의 기하학적 구속조건 막대를 다시 표시합니다. |
| [`GCSHOW`](GCSHOW.md) | 선택한 객체의 기하학적 구속조건 막대를 표시합니다. |
| [`GCSHOWALL`](GCSHOWALL.md) | 현재 공간에 있는 모든 객체의 기하학적 구속조건 막대를 표시합니다. |
| [`GCSMOOTH`](GCSMOOTH.md) | 열린 스플라인의 끝을 다른 곡선의 끝에 곡률 연속으로 연결합니다. |
| [`GCSYMMETRIC`](GCSYMMETRIC.md) | 두 객체나 두 점을 선을 기준으로 대칭이 되게 합니다. |
| [`GCTANGENT`](GCTANGENT.md) | 두 곡선을 서로 접하게 합니다. |
| [`GCVERTICAL`](GCVERTICAL.md) | 선, 폴리라인 세그먼트, 문자 또는 타원 축, 또는 두 점을 지나는 선을 현재 좌표계의 Y축과 평행하게 합니다. |
| [`GEOGRAPHICLOCATION`](GEOGRAPHICLOCATION.md) | GEODATA에 저장되는 루트 도면의 좌표 참조계(CRS)를 설정합니다. |
| [`GEOMAP`](GEOMAP.md) | 현재 뷰포트에서 도면 뒤에 항공사진이나 도로 지도를 표시합니다. |
| [`GEOMCONSTRAINT`](GEOMCONSTRAINT.md) | 적용할 기하학적 구속조건을 물은 다음 해당 구속조건 명령을 실행합니다. |
| [`GEOMETRYCLEANUPCLOSE`](GEOMETRYCLEANUPCLOSE.md) | 형상 정리 팔레트를 닫습니다. |
| [`GEOMETRYCLEANUPOPEN`](GEOMETRYCLEANUPOPEN.md) | 다른 형상에 거의 닿은 선, 호, 타원형 호, 폴리라인의 끝을 찾아 하나씩 수정하는 형상 정리 팔레트를 엽니다. |
| [`GEOMETRYERRORREVIEWCLOSE`](GEOMETRYERRORREVIEWCLOSE.md) | 형상 정리의 검토 모드를 끝냅니다. |
| [`GRADIENT`](GRADIENT.md) | 둘러싸인 영역이나 선택한 닫힌 객체를 한 가지 색상 또는 두 가지 색상의 그라데이션으로 채웁니다. |
| [`GRAPHICATTRIBUTES`](GRAPHICATTRIBUTES.md) | 선택한 객체의 선 속성과 채우기를 설정하는 그래픽 속성 팔레트를 표시하거나 숨깁니다. |
| [`GRID`](GRID.md) | 도면 영역의 참조 그리드를 켜거나 끕니다. |
| [`GROUP`](GROUP.md) | 선택한 객체로 명명된 그룹을 작성하거나, 그룹을 나열하고 이름을 바꾸고 편집합니다. |

### H

| 명령어 | 설명 |
|---|---|
| [`HATCH`](HATCH.md) | 둘러싸인 영역이나 선택한 닫힌 객체를 해치 패턴, 솔리드 채우기 또는 그라데이션으로 채웁니다. |
| [`HATCHEDIT`](HATCHEDIT.md) | 기존 해치의 패턴, 축척, 각도, 원점, 스타일, 특성 또는 경계를 변경합니다. |
| [`HATCHGENERATEBOUNDARY`](HATCHGENERATEBOUNDARY.md) | 선택한 해치의 모든 루프 둘레에 해치와 연관되지 않은 폴리라인을 그립니다. |
| [`HATCHTOBACK`](HATCHTOBACK.md) | 현재 공간의 모든 해치를 다른 모든 객체 뒤로 보냅니다. |
| [`HB`](HB.md) | `HATCHTOBACK`과 같습니다. |
| [`HELIX`](HELIX.md) | 3D 나선을 작성합니다. 높이가 0이면 평평한 나선을 작성합니다. |
| [`HELP`](HELP.md) | 웹 브라우저에서 위키 도움말을 열고, 실행 중인 명령이나 입력한 이름의 페이지를 표시합니다. |
| [`HI`](HI.md) | `HIDE`와 같습니다. |
| [`HIDE`](HIDE.md) | 활성 뷰포트를 숨은선이 제거된 상태로 표시합니다. |
| [`HIDEOBJECTS`](HIDEOBJECTS.md) | `UNISOLATEOBJECTS`를 실행할 때까지 현재 세션에서 선택한 객체를 숨깁니다. |
| [`HORIZONTAL`](HORIZONTAL.md) | 도면 영역을 두 개의 뷰포트로 나눕니다. |
| [`HYPERLINK`](HYPERLINK.md) | 선택한 객체에 파일, 웹 페이지 또는 이 도면의 뷰로 연결되는 링크를 부착하거나, 객체에 있는 링크를 편집합니다. |
| [`HYPERLINKOPTIONS`](HYPERLINKOPTIONS.md) | 하이퍼링크 커서, 툴팁, 바로가기 메뉴를 켜거나 끕니다. |

### I

| 명령어 | 설명 |
|---|---|
| [`ID`](ID.md) | 지정한 점의 X, Y, Z 좌표를 표시합니다. |
| [`IM`](IM.md) | `IMAGEATTACH`와 같습니다. |
| [`IMAGE`](IMAGE.md) | `IMAGEATTACH`와 같습니다. |
| [`IMAGEADJUST`](IMAGEADJUST.md) | 미리보기가 있는 창에서 선택한 래스터 이미지의 밝기, 대비, 페이드를 설정합니다. |
| [`IMAGEATTACH`](IMAGEATTACH.md) | 래스터 이미지를 이미지 파일에 대한 참조로 도면에 배치합니다. |
| [`IMAGECLIP`](IMAGECLIP.md) | 래스터 이미지를 직사각형 또는 다각형 경계로 자르거나, 자르기를 켜거나 끄거나 제거합니다. |
| [`IMAGEEMBED`](IMAGEEMBED.md) | 래스터 이미지를 도면 안에 배치하여, 이미지 파일 없이도 도면에 그림이 포함되도록 합니다. |
| [`IMPORT`](IMPORT.md) | 다른 형식의 파일(PDF, DGN, WMF, SVG, 3DS, SAT, IGES, STEP 또는 IFC)을 형식에 맞는 가져오기 기능을 선택하여 도면으로 가져옵니다. |
| [`IMPORTOBJ`](IMPORTOBJ.md) | Wavefront OBJ 또는 glTF(.gltf, .glb) 파일을 MESH 객체로 도면에 가져옵니다. 파일의 객체마다 MESH가 하나씩 작성됩니다. |
| [`IMPORTPOINTS`](IMPORTPOINTS.md) | 점 파일(CSV 또는 텍스트)에서 COGO 점을 번호 또는 이름, 표고, 설명과 함께 가져옵니다. |
| [`INF`](INF.md) | `INTERFERE`와 같습니다. |
| [`INSERT`](INSERT.md) | 블록 팔레트에서 도면에 블록을 삽입합니다. |
| [`INSERTOBJ`](INSERTOBJ.md) | 파일의 그림이나 문서를 OLE 객체로 도면에 포함합니다. |
| [`INTERFERE`](INTERFERE.md) | 선택한 두 솔리드가 겹치는 부분으로 새 솔리드를 만들고 원본 둘은 모두 유지합니다. |
| [`INTERSECT`](INTERSECT.md) | 겹치는 둘 이상의 솔리드, 영역 또는 동일 평면 서피스를 공통된 형상으로 바꿉니다. |
| [`ISODRAFT`](ISODRAFT.md) | 등각투영 제도를 켜거나 끕니다. |
| [`ISOLATEOBJECTS`](ISOLATEOBJECTS.md) | `UNISOLATEOBJECTS`를 실행할 때까지 현재 세션에서 선택한 객체를 제외한 모든 객체를 숨깁니다. |
| [`ISOPLANE`](ISOPLANE.md) | 등각투영 제도 평면을 왼쪽, 위, 오른쪽 사이에서 전환합니다. |

### J

| 명령어 | 설명 |
|---|---|
| [`JOIN`](JOIN.md) | 끝과 끝이 만나는 선, 호, 열린 폴리라인, 열린 스플라인을 하나의 객체로 결합합니다. |
| [`JUSTIFYTEXT`](JUSTIFYTEXT.md) | 문자와 여러 줄 문자를 이동하지 않고 자리맞추기 점을 변경합니다. |

### K

| 명령어 | 설명 |
|---|---|
| [`KEYNOTE`](KEYNOTE.md) | 키노트 팔레트를 엽니다. 키노트는 도면에 보관되는 번호가 매겨진 노트 목록이며, 노트의 키를 표시하는 태그와 시트의 노트를 나열하는 범례가 함께 있습니다. |

### L

| 명령어 | 설명 |
|---|---|
| [`LA`](LA.md) | `LAYER`와 같습니다. |
| [`LANDXMLIMPORT`](LANDXMLIMPORT.md) | LandXML 파일의 측량점을 점 객체로, TIN 서피스를 서피스로 가져옵니다. |
| [`LAS`](LAS.md) | `LAYERSTATE`와 같습니다. |
| [`LAYCUR`](LAYCUR.md) | 선택한 객체를 현재 레이어로 옮깁니다. |
| [`LAYDEL`](LAYDEL.md) | 레이어를 삭제하고 그 레이어에 있는 모든 객체를 지웁니다. |
| [`LAYER`](LAYER.md) | 도면의 레이어를 명령행에 나열하거나, `LAYER NEW <name>`처럼 하위 명령을 입력하여 레이어를 변경합니다. |
| [`LAYERS`](LAYERS.md) | 레이어를 만들고, 이름을 바꾸고, 삭제하고, 변경하는 레이어 관리자 팔레트를 엽니다. |
| [`LAYERSTATE`](LAYERSTATE.md) | 명명된 레이어 설정 세트를 저장, 복원, 편집, 삭제하는 레이어 상태 관리자를 엽니다. |
| [`LAYFRZ`](LAYFRZ.md) | 선택한 객체의 레이어를 동결합니다. |
| [`LAYISO`](LAYISO.md) | 다른 모든 레이어를 끄거나 잠가 선택한 객체의 레이어를 분리 표시합니다. |
| [`LAYLCK`](LAYLCK.md) | 선택한 객체의 레이어를 잠급니다. |
| [`LAYMATCH`](LAYMATCH.md) | 선택한 객체를 지정한 객체의 레이어로 옮깁니다. |
| [`LAYMCH`](LAYMCH.md) | `LAYMATCH`와 같습니다. |
| [`LAYMCUR`](LAYMCUR.md) | 선택한 객체의 레이어를 현재 레이어로 설정합니다. |
| [`LAYMRG`](LAYMRG.md) | 선택한 레이어의 모든 객체를 대상 레이어로 옮긴 다음, 비워진 레이어를 삭제합니다. |
| [`LAYOFF`](LAYOFF.md) | 선택하는 각 객체의 레이어를 끕니다. |
| [`LAYON`](LAYON.md) | 도면의 모든 레이어를 켭니다. |
| [`LAYOUT`](LAYOUT.md) | 명령행에서 배치를 만들고, 복사하고, 이름을 바꾸고, 삭제하고, 나열하고, 전환하며, 다른 도면의 배치를 삽입합니다. |
| [`LAYOUTMANAGER`](LAYOUTMANAGER.md) | 배치를 만들고, 이름을 바꾸고, 삭제하고, 순서를 바꾸고, 전환하는 배치 관리자 대화상자를 엽니다. |
| [`LAYOUTPANEL`](LAYOUTPANEL.md) | `LAYOUTMANAGER`와 같습니다. |
| [`LAYTHW`](LAYTHW.md) | 도면의 동결된 모든 레이어를 동결 해제합니다. |
| [`LAYTRANS`](LAYTRANS.md) | 도면의 레이어를 다른 도면이나 표준 파일의 레이어로 변환하고 모든 객체를 옮깁니다. |
| [`LAYULK`](LAYULK.md) | 선택한 객체의 레이어를 잠금 해제합니다. |
| [`LAYUNISO`](LAYUNISO.md) | 마지막 `LAYISO`에서 끄거나 잠근 레이어를 복원합니다. |
| [`LAYWALK`](LAYWALK.md) | 목록에서 레이어를 선택하여 그 레이어의 객체만 볼 수 있는 레이어 워크 팔레트를 엽니다. |
| [`LCONSTRAINT`](LCONSTRAINT.md) | 두 번째 객체를 첫 번째 객체와 같은 선 위에 놓이게 하는 동일선상 구속조건을 추가합니다. |
| [`LEADER`](LEADER.md) | 화살촉이 있는 지시선을 그리고, 끝에 선택적으로 문자 주석을 넣습니다. |
| [`LENGTHEN`](LENGTHEN.md) | 선, 호, 타원형 호, 스플라인, 폴리라인의 길이 또는 호의 사이각을 변경합니다. |
| [`LI`](LI.md) | `LIST`와 같습니다. |
| [`LIMITS`](LIMITS.md) | 현재 공간의 도면 한계 직사각형을 설정하고, 한계 검사를 켜거나 끕니다. |
| [`LINE`](LINE.md) | 서로 이어진 직선 세그먼트를 연속해서 그립니다. 각 세그먼트는 별도의 선 객체입니다. |
| [`LINETYPE`](LINETYPE.md) | 도면의 선종류를 만들고, 편집하고, 로드하고, 설정하는 선종류 관리자를 엽니다. |
| [`LINETYPE3DPLINEOFF`](LINETYPE3DPLINEOFF.md) | 선종류와 관계없이 3D 폴리라인을 실선으로 그립니다. |
| [`LINETYPE3DPLINEON`](LINETYPE3DPLINEON.md) | 3D 폴리라인의 선종류를 그립니다. |
| [`LIST`](LIST.md) | 선택한 객체의 유형, 핸들, 레이어, 색상, 선종류 및 주요 형상을 명령행에 표시합니다. |
| [`LMAN`](LMAN.md) | `LAYERSTATE`와 같습니다. |
| [`LOFT`](LOFT.md) | 일련의 단면 곡선을 지나는 3D 솔리드 또는 서피스를 만듭니다. 안내 곡선이나 경로로 형상을 유도할 수도 있습니다. |
| [`LOGFILEOFF`](LOGFILEOFF.md) | 명령행을 로그 파일에 쓰는 것을 중지하고 파일의 위치를 표시합니다. |
| [`LOGFILEON`](LOGFILEON.md) | 명령행에 표시되는 모든 내용을 로그 파일에 쓰기 시작합니다. |

### M

| 명령어 | 설명 |
|---|---|
| [`M2P`](M2P.md) | `MTP`와 같습니다. |
| [`MASSPROP`](MASSPROP.md) | 선택한 3D 솔리드의 체적, 도심, 관성 값과 선택한 2D 곡선의 면적, 둘레, 도심을 나열합니다. |
| [`MATCHPROP`](MATCHPROP.md) | 하나의 원본 객체에서 레이어, 색상, 선종류, 문자, 치수, 해치 설정 같은 특성을 다른 객체로 복사합니다. |
| [`MCEXPORT`](MCEXPORT.md) | 머신 컨트롤용 설계(TIN 서피스와 이름이 있는 3D 선)를 LandXML 파일과 이에 맞는 DXF로 기록합니다. 업로드 페이지에서 받아들이도록 먼저 검사합니다. |
| [`MEA`](MEA.md) | `MEASUREGEOM`과 같습니다. |
| [`MEASURE`](MEASURE.md) | 객체를 따라 일정한 간격으로 점이나 블록을 배치합니다. |
| [`MEASUREANGLE`](MEASUREANGLE.md) | 정점에서 두 점 사이의 각도 또는 두 선 사이의 더 작은 각도를 측정합니다. |
| [`MEASUREGEOM`](MEASUREGEOM.md) | 거리, 반지름, 각도, 면적 또는 체적을 측정하거나, 형상 위로 커서를 움직일 때 실시간 측정값을 표시합니다. |
| [`MEASURERADIUS`](MEASURERADIUS.md) | 호, 원 또는 원형 영역 모서리의 반지름과 지름을 표시합니다. |
| [`MESH`](MESH.md) | 메시 상자, 원추, 원통, 피라미드, 구, 쐐기 또는 토러스를 만듭니다. |
| [`MESHCAP`](MESHCAP.md) | 메시의 구멍을 새 면으로 닫습니다. |
| [`MESHCOLLAPSE`](MESHCOLLAPSE.md) | 메시 면이나 모서리의 꼭짓점을 한 점으로 병합합니다. |
| [`MESHCREASE`](MESHCREASE.md) | 부드럽게 해도 유지되도록 메시 모서리를 각지게 합니다. |
| [`MESHEXTRUDE`](MESHEXTRUDE.md) | 메시 면을 돌출합니다. |
| [`MESHMERGE`](MESHMERGE.md) | 인접한 메시 면을 하나의 면으로 병합합니다. |
| [`MESHOPTIONS`](MESHOPTIONS.md) | 솔리드, 서피스, 영역을 메시로 변환할 때의 분할 방식을 설정합니다. |
| [`MESHPRIMITIVEOPTIONS`](MESHPRIMITIVEOPTIONS.md) | 새 메시 기본체의 분할 수를 설정합니다. |
| [`MESHREFINE`](MESHREFINE.md) | 메시의 부드러워진 형상을 새 기준 면으로 만들어 면의 수를 늘립니다. |
| [`MESHSMOOTH`](MESHSMOOTH.md) | 솔리드, 서피스, 영역, 3D 면, 다각형 메시, 다면 메시를 메시 객체로 변환합니다. |
| [`MESHSMOOTHLESS`](MESHSMOOTHLESS.md) | 메시 객체의 부드럽기 수준을 한 단계 낮춥니다. |
| [`MESHSMOOTHMORE`](MESHSMOOTHMORE.md) | 메시 객체의 부드럽기 수준을 한 단계 높입니다. |
| [`MESHSPIN`](MESHSPIN.md) | 두 삼각형 메시 면이 공유하는 모서리를 돌립니다. |
| [`MESHSPLIT`](MESHSPLIT.md) | 메시 면을 둘로 분할합니다. |
| [`MESHUNCREASE`](MESHUNCREASE.md) | 메시 모서리에서 각짐을 제거합니다. |
| [`MINSERT`](MINSERT.md) | 블록을 행과 열의 직사각형 배열로 삽입하며, 배열 전체가 하나의 블록 참조에 들어 있습니다. |
| [`MIRROR`](MIRROR.md) | 두 점으로 정의한 선을 기준으로 선택한 객체의 대칭 사본을 만들며, 원본을 지울 수도 있습니다. |
| [`MIRROR3D`](MIRROR3D.md) | `3DMIRROR`와 같습니다. |
| [`MLEADER`](MLEADER.md) | 다중지시선을 작성합니다. 다중지시선은 문자나 블록을 가리키는 화살촉, 지시선, 연결선으로 구성됩니다. |
| [`MLEADERALIGN`](MLEADERALIGN.md) | 선택한 다중지시선을 선을 따라 정렬하거나, 균등하게 분산하거나, 지시선을 평행하게 만듭니다. |
| [`MLEADERCOLLECT`](MLEADERCOLLECT.md) | 여러 블록 다중지시선을 지시선이 하나인 그룹으로 모아 행, 열 또는 줄바꿈된 여러 행으로 배치합니다. |
| [`MLEADEREDIT`](MLEADEREDIT.md) | 기존 다중지시선에 지시선을 추가하거나 지시선을 제거합니다. |
| [`MLEADERSTYLE`](MLEADERSTYLE.md) | 다중지시선 스타일을 만들고, 편집하고, 현재 스타일로 설정하는 다중지시선 스타일 관리자를 엽니다. |
| [`MLEDIT`](MLEDIT.md) | 여러 줄(MLINE)을 편집합니다. 교차부, T자형 교차부, 모서리를 정리하고, 정점을 추가하거나 삭제하며, 선을 절단하거나 다시 결합합니다. |
| [`MLINE`](MLINE.md) | 여러 줄 스타일을 따르는 평행선 묶음인 여러 줄(MLINE)을 그립니다. |
| [`MLSTYLE`](MLSTYLE.md) | 여러 줄 스타일을 만들고, 편집하고, 현재 스타일로 설정하는 여러 줄 스타일 관리자를 엽니다. |
| [`MOCORO`](MOCORO.md) | 반복되는 하나의 프롬프트에서 하나의 기준점을 중심으로 선택한 객체를 이동, 복사, 회전하고 축척을 조정합니다. |
| [`MOVE`](MOVE.md) | 두 점 또는 변위로 지정한 거리와 방향만큼 선택한 객체를 이동합니다. |
| [`MPCONSTRAINT`](MPCONSTRAINT.md) | 점을 선이나 호의 중간점에 유지하는 기하학적 구속조건을 추가합니다. |
| [`MS`](MS.md) | `MSPACE`와 같습니다. |
| [`MSPACE`](MSPACE.md) | 배치 뷰포트를 통해 도면 공간에서 모델 공간으로 전환합니다. |
| [`MTEXT`](MTEXT.md) | 문자 상자 안에 단락, 열, 다양한 서식을 갖춘 여러 줄 문자 객체를 작성합니다. |
| [`MTP`](MTP.md) | 지정한 두 점의 중간에 있는 점을 찾는 점 입력 수정자입니다. |
| [`MULTIPLE`](MULTIPLE.md) | 다음에 시작하는 명령을 취소할 때까지 반복합니다. |
| [`MULTIPOINT`](MULTIPOINT.md) | Enter 키 또는 Esc 키를 누를 때까지 점 객체를 연속해서 배치합니다. |
| [`MVIEW`](MVIEW.md) | 도면 공간 시트에 배치 뷰포트를 만듭니다. 직사각형, 다각형, 객체 형태, 시트에 맞춤, 명명된 뷰, 모델 공간에서 지정한 영역으로 만들 수 있습니다. |
| [`MVSETUP`](MVSETUP.md) | 플롯할 수 있도록 도면을 설정합니다. 모델 공간에 시트 테두리를 그리거나, 배치에서 뷰포트를 만들고 삭제하고 축척을 조정합니다. |

### N

| 명령어 | 설명 |
|---|---|
| [`NAMEDSEL`](NAMEDSEL.md) | 선택 세트를 도면에 이름으로 저장하고, 불러오고, 변경하고, 이름을 바꾸고, 삭제하고, 나열합니다. |
| [`NAMEDSELCLOSE`](NAMEDSELCLOSE.md) | 선택 세트 팔레트를 닫습니다. |
| [`NAMEDSELOPEN`](NAMEDSELOPEN.md) | 도면에 저장된 선택 세트를 나열하고, 세트를 선택, 저장, 변경, 이름 바꾸기, 삭제, 숨기기, 분리 표시하는 선택 세트 팔레트를 엽니다. |
| [`NAVVCUBE`](NAVVCUBE.md) | 도면 영역에서 ViewCube를 표시하거나 숨깁니다. |
| [`NCOPY`](NCOPY.md) | 블록 참조나 외부 참조 안에 내포된 객체를 참조를 분해하지 않고 현재 도면으로 복사합니다. |
| [`NCOPYALL`](NCOPYALL.md) | `NCOPY`와 같습니다. |
| [`NEW`](NEW.md) | 선택한 템플릿 파일로 새 도면을 시작합니다. |
| [`NEWSHEETSET`](NEWSHEETSET.md) | 새 시트 세트 데이터 파일(.dst)을 만드는 시트 세트 작성 마법사를 엽니다. |
| [`NRCONSTRAINT`](NRCONSTRAINT.md) | 선을 원이나 호와 직각으로 유지하는 법선 구속조건을 추가합니다. 따라서 선이 원이나 호의 중심을 지납니다. |

### O

| 명령어 | 설명 |
|---|---|
| [`OBJECTSCALE`](OBJECTSCALE.md) | 주석 객체 하나에 주석 축척을 추가하거나 제거하는 대화상자를 엽니다. |
| [`OBJIMPORT`](OBJIMPORT.md) | Wavefront OBJ 파일을 현재 도면에 MESH 객체로 가져오며, 파일의 객체마다 하나씩 만듭니다. |
| [`OCCONSTRAINT`](OCCONSTRAINT.md) | 한 객체의 점을 다른 객체 위에 유지하는 곡선 위의 점 구속조건을 추가합니다. |
| [`OFFSET`](OFFSET.md) | 선, 호, 원, 타원, 폴리라인, 스플라인, 광선 또는 구성선의 평행 사본을 지정한 거리에 만들거나 지정한 점을 통과하도록 만듭니다. |
| [`OFFSETEDGE`](OFFSETEDGE.md) | 평면형 면의 외부 모서리에서 간격을 띄운 닫힌 폴리라인을 그립니다. |
| [`OFFSETFEATURE`](OFFSETFEATURE.md) | 피처 라인, 폴리라인 또는 3D 폴리라인을 간격띄우기해 피처 라인을 만듭니다. 표고 차, 경사(%), 비탈 또는 지정한 표고로 높이거나 낮춥니다. |
| [`OLELINKS`](OLELINKS.md) | 도면의 링크된 OLE 객체와 그 원본 응용프로그램을 명령행에 나열합니다. |
| [`OOPS`](OOPS.md) | 가장 최근의 지우기로 제거된 객체를 복원하며, 그 이후의 작업은 실행 취소하지 않습니다. |
| [`OP`](OP.md) | `OPTIONS`와 같습니다. |
| [`OPEN`](OPEN.md) | 기존 DWG, DXF 또는 템플릿 도면을 새 탭에서 엽니다. |
| [`OPENSHEETSET`](OPENSHEETSET.md) | 시트 세트 데이터 파일(.dst)을 시트 세트 관리자에서 엽니다. |
| [`OPTIONS`](OPTIONS.md) | 프로그램 기본 설정을 지정하는 옵션 대화상자를 엽니다. |
| [`ORTHO`](ORTHO.md) | 커서가 수평 또는 수직으로만 움직이도록 직교 모드를 켜거나 끕니다. |
| [`OSNAP`](OSNAP.md) | 제도 설정 대화상자의 객체 스냅 탭을 열어 계속 적용할 객체 스냅을 선택합니다. |
| [`OVERKILL`](OVERKILL.md) | 선택 항목에서 중복되거나 겹치는 객체를 제거하고, 겹치거나 끝과 끝이 이어진 동일선상의 선과 호를 병합합니다. |

### P

| 명령어 | 설명 |
|---|---|
| [`P`](P.md) | `PAN`과 같습니다. |
| [`PAGESETUP`](PAGESETUP.md) | 현재 배치의 프린터, 용지 크기, 방향, 플롯 영역, 축척, 플롯 스타일 테이블을 설정하는 플롯 대화상자를 엽니다. |
| [`PAN`](PAN.md) | 줌을 변경하지 않고 끌어서 도면의 뷰를 이동합니다. |
| [`PARAMETERS`](PARAMETERS.md) | 명명된 매개변수와 수식을 만들고 편집하는 매개변수 관리자를 엽니다. |
| [`PARAMETERSCLOSE`](PARAMETERSCLOSE.md) | 매개변수 관리자를 닫습니다. |
| [`PASTE`](PASTE.md) | `PASTECLIP`과 같습니다. |
| [`PASTEBLOCK`](PASTEBLOCK.md) | 복사한 객체를 새 블록 하나로 붙여넣고, 지정한 점에 그 블록 참조를 배치합니다. |
| [`PASTECLIP`](PASTECLIP.md) | 복사한 객체를 현재 공간의 지정한 점에 붙여넣습니다. |
| [`PASTEORIG`](PASTEORIG.md) | 복사한 객체를 복사할 때와 같은 좌표에 붙여넣습니다. |
| [`PASTESPEC`](PASTESPEC.md) | 클립보드 내용을 선택한 형식으로 붙여넣습니다. 객체, 블록, 여러 줄 문자, 표, 스프레드시트 파일에 링크된 표, 또는 파일에 링크되거나 도면에 저장되는 이미지로 붙여넣을 수 있습니다. |
| [`PCEXTRACTCENTERLINE`](PCEXTRACTCENTERLINE.md) | 파이프처럼 포인트 클라우드에서 원통형인 부분의 축을 따라 선을 그립니다. |
| [`PCEXTRACTCORNER`](PCEXTRACTCORNER.md) | 포인트 클라우드의 세 평면 표면이 만나는 곳에 점을 배치합니다. |
| [`PCEXTRACTEDGE`](PCEXTRACTEDGE.md) | 포인트 클라우드의 두 평면 표면이 만나는 곳에 선을 그립니다. |
| [`PCEXTRACTSECTION`](PCEXTRACTSECTION.md) | 라이브 단면 평면에 있는 포인트 클라우드의 점들을 추적하여 선이나 폴리라인으로 그립니다. |
| [`PCONSTRAINT`](PCONSTRAINT.md) | 한 객체를 다른 객체와 평행하게 유지하는 평행 구속조건을 추가합니다. |
| [`PDFADJUST`](PDFADJUST.md) | PDF 언더레이의 페이드, 대비, 단색 표시를 조정합니다. |
| [`PDFATTACH`](PDFATTACH.md) | PDF 파일의 한 페이지 이상을 도면에 언더레이로 부착합니다. |
| [`PDFCLIP`](PDFCLIP.md) | PDF 언더레이를 경계에 맞춰 자르거나, 자르기 경계를 켜고 끄거나 제거하거나 교체합니다. |
| [`PDFCSVEXPORT`](PDFCSVEXPORT.md) | 도면 객체(선택 영역 또는 전체 도면)를 수동 검수·보정용 UTF-8 BOM CSV 테이블로 내보냅니다. |
| [`PDFCSVIMPORT`](PDFCSVIMPORT.md) | CSV 검수/재정의 테이블을 읽어 CAD 객체를 유지·수정·삭제·추가하고 단일 Undo 단계로 원자적 반영합니다. |
| [`PDFIMPORT`](PDFIMPORT.md) | PDF 언더레이나 PDF 파일의 벡터 내용을 도면 객체로 변환합니다. |
| [`PDFSHXTEXT`](PDFSHXTEXT.md) | 가져온 PDF 형상에서 SHX 글꼴 획으로 그려진 문자를 인식하여 여러 줄 문자로 바꿉니다. |
| [`PEDIT`](PEDIT.md) | 2D 폴리라인과 다각형 메시를 편집하고, 선과 호를 폴리라인으로 바꿉니다. |
| [`PERF`](PERF.md) | 성능 패널을 켜거나 끕니다. |
| [`PERSP`](PERSP.md) | 현재 뷰를 투시 투영으로 전환합니다. |
| [`PERSPECTIVE`](PERSPECTIVE.md) | 현재 뷰에 투시 투영(1)을 사용할지 평행 투영(0)을 사용할지 설정합니다. |
| [`PLAN`](PLAN.md) | 현재 UCS, 명명된 UCS 또는 표준 좌표계의 평면(위에서 본) 뷰를 표시합니다. |
| [`PLANESURF`](PLANESURF.md) | 두 모서리 점이나 닫힌 평면 객체로 평평한 서피스를 만듭니다. |
| [`PLANSHEETS`](PLANSHEETS.md) | 한 시트에 담기에 너무 큰 평면도를 원하는 용지 크기와 축척으로 여러 배치에 나눕니다. 각 배치에는 잠긴 뷰포트 하나, 일치선, "다음 시트에 계속" 레이블, 키플랜이 들어갑니다. |
| [`PLINE`](PLINE.md) | 2D 폴리라인을 그립니다. 서로 이어진 직선 세그먼트와 호 세그먼트로 이루어진 하나의 객체이며, 폭은 일정하거나 점차 변할 수 있습니다. |
| [`PLOT`](PLOT.md) | 플롯 대화상자를 열어 현재 배치나 모델 뷰를 인쇄하거나 PDF 또는 SVG 파일로 저장합니다. |
| [`PLOTSTYLE`](PLOTSTYLE.md) | 플롯에 사용할 플롯 스타일 테이블(CTB)을 로드하거나 지우거나 현재 상태를 보고합니다. |
| [`PLOTSTYLEEDITOR`](PLOTSTYLEEDITOR.md) | CTB 테이블의 색상마다 플롯 색상, 선가중치, 스크리닝을 변경하는 플롯 스타일 편집기를 엽니다. |
| [`PLOTSTYLEPANEL`](PLOTSTYLEPANEL.md) | `PLOTSTYLEEDITOR`와 같습니다. |
| [`PLOTWINDOW`](PLOTWINDOW.md) | 플롯 영역을 도면에서 지정한 윈도우로 설정하고 플롯 대화상자를 엽니다. |
| [`PLUGINMANAGER`](PLUGINMANAGER.md) | 플러그인을 설치, 사용, 사용 안 함, 업데이트, 제거하는 플러그인 관리자를 엽니다. |
| [`PLUGINS`](PLUGINS.md) | `PLUGINMANAGER`와 같습니다. |
| [`POINT`](POINT.md) | 지정한 위치에 점 객체 하나를 배치하고 끝납니다. |
| [`POINTCLOUDATTACH`](POINTCLOUDATTACH.md) | 포인트 클라우드 스캔(.rcs), 스캔 프로젝트(.rcp) 또는 LAS 파일(.las)을 도면에 부착하고 삽입점, 축척, 회전으로 배치합니다. |
| [`POINTCLOUDCLASSIFY`](POINTCLOUDCLASSIFY.md) | 부착된 포인트 클라우드에서 지면과 클래스(식생, 건물, 노이즈)를 백그라운드에서 찾습니다. 진행 상황이 표시되며 취소할 수 있습니다. 완료되면 클래스별로 클라우드의 색상을 정하고, 지면 점만으로 서피스를 만들 수 있습니다. |
| [`POINTCLOUDCOLORMAP`](POINTCLOUDCOLORMAP.md) | 강도 또는 고도에 따라 포인트 클라우드에 색상을 입히는 데 사용하는 색상 구성표와 범위를 편집하는 포인트 클라우드 색상 맵 대화상자를 엽니다. |
| [`POINTCLOUDCROP`](POINTCLOUDCROP.md) | 현재 뷰에 그린 직사각형, 다각형 또는 원으로 포인트 클라우드를 자르고, 그 안쪽 또는 바깥쪽의 점을 유지합니다. |
| [`POINTCLOUDHIDE`](POINTCLOUDHIDE.md) | 도면을 변경하지 않고, 현재 뷰에서만 포인트 클라우드를 숨기거나 하나만 표시하거나 다시 모두 표시합니다. |
| [`POINTCLOUDMANAGER`](POINTCLOUDMANAGER.md) | 도면의 포인트 클라우드와 스캔을 고정 및 유동으로 나누어 나열하고, 도면 전체 또는 하나의 뷰에서 표시하거나 숨길 수 있는 포인트 클라우드 관리자 팔레트를 엽니다. |
| [`POINTCLOUDMANAGERCLOSE`](POINTCLOUDMANAGERCLOSE.md) | 포인트 클라우드 관리자 팔레트를 닫습니다. |
| [`POINTCLOUDSTYLIZE`](POINTCLOUDSTYLIZE.md) | 선택한 포인트 클라우드에 색상을 입히는 방식을 설정합니다. 스캔 색상, 객체 색상, 강도, 고도 또는 법선을 기준으로 할 수 있습니다. |
| [`POINTCLOUDUNCROP`](POINTCLOUDUNCROP.md) | 포인트 클라우드에서 모든 자르기를 제거합니다. |
| [`POLAR`](POLAR.md) | 극좌표 추적을 켜거나 끕니다. |
| [`POLY`](POLY.md) | `POLYGON`과 같습니다. |
| [`POLYGON`](POLYGON.md) | 길이가 같은 변이 3~1024개인 정다각형을 닫힌 폴리라인으로 그립니다. 크기는 원 또는 한 모서리로 지정합니다. |
| [`POLYSOLID`](POLYSOLID.md) | 직접 그린 경로나 기존 선, 호, 원, 타원, 폴리라인, 스플라인을 따라 설정한 높이와 폭의 벽 모양 3D 솔리드를 만듭니다. |
| [`POPMENU`](POPMENU.md) | 커서 위치에 사용자가 구성한 명령 메뉴를 엽니다. |
| [`POWERDIM`](POWERDIM.md) | 치수에 ISO 286 끼워맞춤을 지정합니다. 구멍 또는 축의 공차역을 지정하며, 치수허용차는 각 치수의 크기로 계산합니다. |
| [`PR`](PR.md) | `PROPERTIES`와 같습니다. |
| [`PRESSPULL`](PRESSPULL.md) | 경계로 둘러싸인 영역, 평면 곡선 또는 평면형 솔리드 면을 당기거나 밀어 3D 솔리드와 서피스를 만들거나 변경합니다. |
| [`PREVIEW`](PREVIEW.md) | 플롯 대화상자를 먼저 열지 않고, 현재 배치나 모델 뷰를 플롯될 모습 그대로 표시합니다. |
| [`PRINT`](PRINT.md) | `PLOT`과 같습니다. |
| [`PRINTALL`](PRINTALL.md) | 여러 도면 공간 배치를 한 번에 여러 페이지로 된 하나의 PDF 또는 프린터로 출력하는 모두 인쇄 대화상자를 엽니다. |
| [`PRINTERS`](PRINTERS.md) | 인쇄에 관해 시스템이 보고하는 내용을 명령행에 나열합니다. 기본 프린터, 찾은 모든 프린터, 플롯이 프린터로 전달되는 방법이 표시됩니다. |
| [`PROJECTGEOMETRY`](PROJECTGEOMETRY.md) | 곡선을 서피스나 솔리드 면에 투영합니다. |
| [`PROPERTIES`](PROPERTIES.md) | 선택한 객체의 특성을 보고 변경하는 특성 팔레트를 표시하거나 숨깁니다. |
| [`PROPERTYSET`](PROPERTYSET.md) | 재료, 무게, 주문 번호와 같은 사용자 특성을 모든 객체에 부여하고, 도면에 특성 세트로 저장합니다. |
| [`PROPS`](PROPS.md) | `PROPERTIES`와 같습니다. |
| [`PSELECT`](PSELECT.md) | `SELECT`와 같습니다. |
| [`PSETUPIN`](PSETUPIN.md) | 다른 도면이나 템플릿의 명명된 페이지 설정을 현재 도면으로 가져옵니다. |
| [`PSPACE`](PSPACE.md) | 활성 배치 뷰포트에서 나와 배치 시트의 도면 공간으로 돌아갑니다. |
| [`PTYPE`](PTYPE.md) | `DDPTYPE`과 같습니다. |
| [`PUBLISH`](PUBLISH.md) | `PRINTALL`과 같습니다. 여러 도면 공간 배치를 한 번에 여러 페이지로 된 하나의 PDF 또는 프린터로 출력합니다. 시트 목록(.dsd)을 사용하면 여러 도면의 시트를 시트마다 책갈피가 있는 하나의 PDF로 게시합니다. |
| [`PURGE`](PURGE.md) | 사용하지 않는 블록, 레이어, 선종류, 스타일, 빈 그룹, 길이가 0인 형상, 빈 문자를 도면에서 제거합니다. |
| [`PYR`](PYR.md) | `PYRAMID`와 같습니다. |
| [`PYRAMID`](PYRAMID.md) | 변이 3~32개이고 끝이 뾰족하거나 윗면이 평평한 3D 솔리드 피라미드를 만듭니다. |

### Q

| 명령어 | 설명 |
|---|---|
| [`QC`](QC.md) | `QUICKCALC`와 같습니다. |
| [`QCONSTRAINT`](QCONSTRAINT.md) | `GCPERPENDICULAR`와 같습니다. |
| [`QDIM`](QDIM.md) | 선택한 객체에 연속, 계단식, 기준선, 세로좌표, 반지름 또는 지름 치수를 한 번에 여러 개 작성합니다. |
| [`QLAYER`](QLAYER.md) | 이름의 일부를 입력하여 레이어를 찾은 다음, 현재 레이어로 설정하거나 선택한 객체를 그 레이어로 이동합니다. |
| [`QLEADER`](QLEADER.md) | `LEADER`와 같습니다. |
| [`QNEW`](QNEW.md) | 템플릿을 묻지 않고 기본 템플릿으로 새 도면 탭을 엽니다. |
| [`QP`](QP.md) | `QUICKPRINT`와 같습니다. |
| [`QS`](QS.md) | `QSELECT`와 같습니다. |
| [`QSAVE`](QSAVE.md) | 이름을 묻지 않고 현재 도면을 해당 파일에 저장합니다. |
| [`QSELECT`](QSELECT.md) | 신속 선택 패널 또는 한 줄 조건을 사용하여 유형과 특성 값으로 객체를 선택합니다. |
| [`QUICKCALC`](QUICKCALC.md) | 빠른 계산기(QuickCalc) 패널을 표시하거나 숨깁니다. |
| [`QUICKPRINT`](QUICKPRINT.md) | 대화상자 없이 선택한 객체의 범위에 맞춰 PDF 파일로 인쇄합니다. |
| [`QUICKPROFILE`](QUICKPROFILE.md) | 지정한 두 점이나 선택한 선을 따라, 또는 선형을 따라 이동하며 선형을 가로질러, 모든 서피스의 임시 단면을 팔레트에 표시합니다. 요청하면 포인트 클라우드와 IFC 객체도 표시합니다. 도면은 변경되지 않습니다. |
| [`QUICKPROPERTIES`](QUICKPROPERTIES.md) | 빠른 특성 패널을 켜거나 끕니다. 켜져 있으면 선택한 객체의 주요 특성을 커서 옆에 표시합니다. |
| [`QUIT`](QUIT.md) | `EXIT`와 같습니다. |

### R

| 명령어 | 설명 |
|---|---|
| [`RASTERCALIBRATE`](RASTERCALIBRATE.md) | 알려진 두 기준점과 실제 길이를 사용해 선택한 이미지, PDF 언더레이, 트레이싱된 도면 형상의 축척을 보정합니다. |
| [`RASTERTRACE`](RASTERTRACE.md) | 부착된 IMAGE 또는 PDF 언더레이 객체를 편집 가능한 CAD 선, 호, 원, 폴리라인 및 선택적 OCR MTEXT로 직접 벡터화합니다. |
| [`RAY`](RAY.md) | 한 점에서 시작하여 한 방향으로 끝없이 이어지는 선인 광선을 그립니다. |
| [`REBUILDCORRIDOR`](REBUILDCORRIDOR.md) | 선형, 종단, 어셈블리로 코리더를 다시 계산하고 그립니다. |
| [`RECT`](RECT.md) | 두 반대 구석을 지정하여 직사각형을 닫힌 폴리라인으로 그립니다. 필요하면 모따기, 모깎기, 회전, 폭, 고도, 두께를 적용할 수 있습니다. |
| [`RECTANG`](RECTANG.md) | `RECT`와 같습니다. |
| [`REDO`](REDO.md) | 마지막 `UNDO`를 되돌립니다. |
| [`REDRAW`](REDRAW.md) | 도면을 변경하지 않고 현재 뷰포트의 화면을 새로 고칩니다. |
| [`REDRAWALL`](REDRAWALL.md) | 도면을 변경하지 않고 모든 뷰포트의 화면을 새로 고칩니다. |
| [`REFCLOSE`](REFCLOSE.md) | 변경 사항을 저장하거나 버리고 참조 내부 편집을 끝냅니다. |
| [`REFEDIT`](REFEDIT.md) | 현재 도면에서 블록 참조나 외부 참조를 내부 편집합니다. |
| [`REFSET`](REFSET.md) | 참조를 내부 편집하는 동안 객체를 작업 세트에 넣거나 작업 세트에서 뺍니다. |
| [`REG`](REG.md) | `REGION`과 같습니다. |
| [`REGEN`](REGEN.md) | 도면 데이터로 도면의 표시 형상을 다시 만듭니다. |
| [`REGENALL`](REGENALL.md) | 도면을 재생성합니다. 현재는 `REGEN`과 같습니다. |
| [`REGION`](REGION.md) | 닫힌 평면 도형이나, 서로 이어져 닫힌 루프를 이루는 평면 모서리를 영역 객체로 바꿉니다. |
| [`RENAME`](RENAME.md) | 레이어, 블록, 문자 스타일, 치수 스타일, 선종류, UCS, 뷰의 이름을 바꿉니다. |
| [`REPLACELEGACYPOINTBLOCKS`](REPLACELEGACYPOINTBLOCKS.md) | POINT 속성이 있는 블록 참조를 COGO 점으로 바꿉니다. |
| [`REPORT`](REPORT.md) | 웹 브라우저에서 프로젝트 이슈 트래커의 새 버그 보고 양식을 엽니다. 프로그램 버전과 플랫폼은 미리 입력되어 있습니다. |
| [`RESETBLOCK`](RESETBLOCK.md) | 선택한 동적 블록 참조를 블록 정의의 기본 상태로 재설정합니다. |
| [`REVCLOUD`](REVCLOUD.md) | 직사각형, 다각형 또는 프리핸드 경로를 따라 구름형 수정 기호를 그리거나, 기존 객체를 구름형으로 바꾸거나, 구름형의 일부를 다시 그립니다. |
| [`REVERSE`](REVERSE.md) | 선, 폴리라인, 스플라인, 나선의 방향을 반대로 바꿉니다. |
| [`REVIEWNOTE`](REVIEWNOTE.md) | 도면의 한 점에 검토자의 의견인 검토 노트를 배치합니다. 검토 노트는 플롯되지 않습니다. |
| [`REVOLVE`](REVOLVE.md) | 2D 프로파일을 축을 중심으로 회전시켜 3D 솔리드 또는 서피스를 만듭니다. |
| [`REVSURF`](REVSURF.md) | 곡선을 축을 중심으로 회전하여 다각형 메시를 만듭니다. |
| [`RIBBON`](RIBBON.md) | 리본을 표시합니다. |
| [`RIBBONCLOSE`](RIBBONCLOSE.md) | 리본을 숨깁니다. |
| [`ROTATE`](ROTATE.md) | 선택한 객체를 기준점을 중심으로 각도 또는 참조 각도만큼 회전합니다. |
| [`ROTATE3D`](ROTATE3D.md) | `3DROTATE`와 같습니다. |
| [`RULESURF`](RULESURF.md) | 두 곡선 사이를 직선으로 이은 다각형 메시를 만듭니다. |

### S

| 명령어 | 설명 |
|---|---|
| [`SA`](SA.md) | `SELECTALL`과 같습니다. |
| [`SAVE`](SAVE.md) | 현재 도면을 해당 파일에 저장합니다. |
| [`SAVEALL`](SAVEALL.md) | 이미 파일이 있는 열린 도면을 모두 닫지 않고 저장합니다. |
| [`SAVEAS`](SAVEAS.md) | 현재 도면을 새 파일 이름, 위치, 형식 또는 버전으로 저장합니다. |
| [`SCALE`](SCALE.md) | 선택한 객체를 기준점을 중심으로 축척 비율 또는 참조 길이에 따라 확대하거나 축소합니다. |
| [`SCALELISTEDIT`](SCALELISTEDIT.md) | 명령행에서 도면의 주석 축척을 나열, 추가, 삭제합니다. |
| [`SCALETEXT`](SCALETEXT.md) | 선택한 문자와 여러 줄 문자의 높이를 각각의 기준점을 중심으로 변경합니다. |
| [`SCR`](SCR.md) | `SCRIPT`와 같습니다. |
| [`SCRIPT`](SCRIPT.md) | 스크립트(.scr) 파일의 명령을 한 행씩 차례로 실행합니다. |
| [`SECTION`](SECTION.md) | 축에 맞춰 정렬된 평면이 선택한 3D 솔리드 하나를 자르는 위치에 단면선을 그립니다. |
| [`SECTIONCULL`](SECTIONCULL.md) | 단면 객체 안쪽에 있는 것만 남기고 도면 공간의 나머지를 영구적으로 제거합니다. |
| [`SECTIONPLANE`](SECTIONPLANE.md) | 3D 솔리드, 서피스, 영역을 변경하지 않고 통과하는 절단 평면 역할의 단면 객체를 만듭니다. |
| [`SECTIONSHEETS`](SECTIONSHEETS.md) | 선형을 따라 만든 횡단면을 용지에 그립니다. 시트마다 배치 하나를 만들고, 각 횡단면 아래에 표고 표를 넣으며, 다시 작성할 때마다 시트 번호를 "SHEET 3 OF 26" 형식으로 다시 매깁니다. |
| [`SECTIONVOLUMES`](SECTIONVOLUMES.md) | 두 개 이상의 서피스를 선형을 따라 횡단면으로 자르고, 횡단면마다 절토와 성토 면적, 횡단면 사이의 양단면평균 토량(선택적으로 곡선 보정 적용), 토적표를 계산해 텍스트, CSV, 도면으로 제공합니다. |
| [`SELECT`](SELECT.md) | 선택된 상태로 유지되며 다음 명령에서 이전 선택 세트로 사용되는 선택 세트를 만듭니다. |
| [`SELECTALL`](SELECTALL.md) | 현재 공간에서 보이는 모든 객체를 선택합니다. |
| [`SELECTPREVIOUS`](SELECTPREVIOUS.md) | 마지막 명령을 시작할 때 선택되어 있던 객체 세트를 다시 선택합니다. |
| [`SELECTSIMILAR`](SELECTSIMILAR.md) | 유형이 같고 레이어, 이름 등 지정한 특성도 일치하는 객체를 모두 선택에 추가합니다. |
| [`SELH`](SELH.md) | `SELHANDLES`와 같습니다. |
| [`SELHANDLES`](SELHANDLES.md) | 현재 선택 항목의 보고서를 출력합니다. 공간, 객체 유형별·블록별 개수, 객체 핸들 목록이 포함됩니다. |
| [`SELSIM`](SELSIM.md) | `SELECTSIMILAR`와 같습니다. |
| [`SETBYLAYER`](SETBYLAYER.md) | 선택한 객체의 색상, 선종류, 선가중치, 투명도, 재질, 플롯 스타일을 ByLayer로 재설정합니다. |
| [`SETVAR`](SETVAR.md) | 명령행에서 시스템 변수의 값을 확인하거나 변경합니다. |
| [`SHEETSET`](SHEETSET.md) | 여러 도면의 배치를 하나의 시트 세트로 구성하는 시트 세트 관리자 팔레트를 엽니다. |
| [`SHEETSETHIDE`](SHEETSETHIDE.md) | 시트 세트 관리자 팔레트를 닫습니다. |
| [`SHELL`](SHELL.md) | 3D 솔리드의 속을 비워 지정한 두께의 얇은 벽 쉘로 만듭니다. 일부 면을 열어 둘 수도 있습니다. |
| [`SHORTCUTS`](SHORTCUTS.md) | 키 할당을 확인, 추가, 변경, 제거하는 키보드 단축키 대화상자를 엽니다. |
| [`SHRINKWRAP`](SHRINKWRAP.md) | 객체 묶음 둘레에 꼭 맞는 닫힌 이름 있는 선 하나를 그리거나, 객체 사이의 빈 공간에 닫힌 선을 그립니다. 선, 호, 폴리라인, 블록, 점을 섞어 사용할 수 있습니다. |
| [`SKETCH`](SKETCH.md) | 펜을 내린 동안 커서를 따라가는 자유형 선, 폴리라인 또는 스플라인을 그립니다. |
| [`SL`](SL.md) | `SLICE`와 같습니다. |
| [`SLICE`](SLICE.md) | 3D 솔리드, 서피스 또는 메시를 평면이나 서피스로 자르고, 한쪽 또는 양쪽을 남깁니다. |
| [`SNAP`](SNAP.md) | 커서를 그리드에 맞추는 스냅을 켜거나 끕니다. |
| [`SO`](SO.md) | `SOLID`와 같습니다. |
| [`SOLID`](SOLID.md) | 세 개 또는 네 개의 꼭짓점으로 채워진 삼각형과 사각형을 그립니다. |
| [`SOLID2D`](SOLID2D.md) | `SOLID`와 같습니다. |
| [`SOLIDCHAMFER`](SOLIDCHAMFER.md) | `CHAMFEREDGE`와 같습니다. |
| [`SOLIDEDIT`](SOLIDEDIT.md) | 3D 솔리드의 면, 모서리, 본체를 편집합니다. |
| [`SOLIDFILLET`](SOLIDFILLET.md) | `FILLETEDGE`와 같습니다. |
| [`SPACEMOUSE`](SPACEMOUSE.md) | 3D 마우스를 설정하는 옵션 대화상자의 사용자 기본 설정 페이지를 엽니다. |
| [`SPACEMOUSE3D`](SPACEMOUSE3D.md) | 3D 마우스로 모델 뷰를 초점이동, 줌, 궤도 회전하도록 설정합니다. |
| [`SPACEMOUSEAUTO`](SPACEMOUSEAUTO.md) | SPACEMOUSE3D와 마찬가지로 3D 마우스를 3D로 설정합니다. |
| [`SPACEMOUSEPAN`](SPACEMOUSEPAN.md) | 3D 마우스를 줌 없는 2D로 설정합니다. |
| [`SPACEMOUSEPANZOOM`](SPACEMOUSEPANZOOM.md) | 3D 마우스를 줌이 있는 2D로 설정합니다. |
| [`SPACEMOUSEPAUSE`](SPACEMOUSEPAUSE.md) | 3D 마우스 입력을 일시 중지하거나, 일시 중지된 입력을 다시 시작합니다. |
| [`SPELL`](SPELL.md) | 도면에 있는 문자, 여러 줄 문자, 블록 속성, 치수 문자의 맞춤법을 검사합니다. |
| [`SPHERE`](SPHERE.md) | 3D 솔리드 구를 만듭니다. |
| [`SPLINE`](SPLINE.md) | 맞춤점을 지나거나 조정 정점으로 정의되는 부드러운 스플라인을 그립니다. |
| [`SPLINECV`](SPLINECV.md) | 조정 정점을 배치하여 스플라인을 그립니다. |
| [`SPLINEDIT`](SPLINEDIT.md) | 스플라인을 편집합니다. 맞춤점, 조정 정점, 닫기, 결합, 방향, 폴리라인 변환을 다룹니다. |
| [`SPLINEFIT`](SPLINEFIT.md) | 선택한 폴리라인을 그 정점을 지나는 부드러운 스플라인으로 대치합니다. |
| [`SSM`](SSM.md) | `SHEETSET`과 같습니다. |
| [`STEPOUT`](STEPOUT.md) | 도면의 모든 3D 객체를 STEP 파일로 내보냅니다. 솔리드는 정확한 B-rep으로 내보냅니다. |
| [`STLOUT`](STLOUT.md) | 도면의 모든 3D 객체를 이진 STL 파일로 내보냅니다. |
| [`STOCKPILEVOLUME`](STOCKPILEVOLUME.md) | 부착된 포인트 클라우드의 야적 더미를 백그라운드에서 측정합니다. 진행 상황이 표시되며 취소할 수 있습니다. 하단선은 찾거나 직접 그리고, 바닥은 표고, 평면 또는 서피스로 정하며, 선으로 더미를 둘로 나눌 수 있습니다. 바닥 위와 아래의 체적, 하단선 면적, 입력한 밀도로 계산한 톤수를 구하고 텍스트와 CSV 보고서를 만듭니다. |
| [`STPOUT`](STPOUT.md) | `STEPOUT`과 같습니다. |
| [`STRETCH`](STRETCH.md) | 하나 이상의 걸침 윈도우 안에 있는 객체의 점을 이동합니다. 윈도우 밖의 점은 그대로 있으므로 객체가 신축됩니다. |
| [`STYLE`](STYLE.md) | 문자 스타일을 만들고, 편집하고, 복사하고, 가져오고, 삭제하고, 현재 스타일을 설정하는 문자 스타일 관리자를 엽니다. |
| [`STYLESMANAGER`](STYLESMANAGER.md) | 색상 번호마다 플롯 색상, 선가중치, 스크리닝을 설정하는 플롯 스타일 테이블 편집기를 엽니다. |
| [`SUBTRACT`](SUBTRACT.md) | 한 세트의 솔리드, 영역, 서피스 또는 메시에서 다른 세트의 체적을 제거합니다. |
| [`SURFACEADDPOINT`](SURFACEADDPOINT.md) | TIN 서피스에 점을 추가합니다. 편집은 서피스의 정의에 저장됩니다. |
| [`SURFACEASPECTS`](SURFACEASPECTS.md) | TIN 서피스에서 각 방위를 향하는 부분의 외곽선을 방위마다 다른 색상으로 그립니다. |
| [`SURFACEBOUNDEDVOLUME`](SURFACEBOUNDEDVOLUME.md) | 닫힌 폴리라인 안에 있는 토량 서피스의 절토, 성토, 순 토량을 보고합니다. |
| [`SURFACECATCHMENT`](SURFACECATCHMENT.md) | 한 점에 떨어뜨린 물과 같은 곳으로 물이 흘러가는 영역의 외곽선을 그립니다. |
| [`SURFACEDELETEPOINT`](SURFACEDELETEPOINT.md) | 선택한 위치에서 가장 가까운 TIN 서피스 점을 삭제합니다. 편집은 서피스의 정의에 저장됩니다. |
| [`SURFACEDRAPE`](SURFACEDRAPE.md) | 선, 폴리라인, 피처 라인 또는 선형을 TIN 서피스에 드리워 3D 폴리라인으로 만듭니다. |
| [`SURFACEELEVATIONBANDS`](SURFACEELEVATIONBANDS.md) | TIN 서피스에서 같은 폭의 표고 구간에 속하는 부분의 외곽선을 구간마다 다른 색상으로 그립니다. |
| [`SURFACEELEVATIONS`](SURFACEELEVATIONS.md) | 서피스를 표고에 따라 구간별로 또는 색상이 서로 이어지게 색칠합니다. 이 색상은 서피스의 표고 분석이며 도면에 저장됩니다. |
| [`SURFACEEXPLORER`](SURFACEEXPLORER.md) | 도면의 모든 서피스를 나열하고 각 서피스의 구성(복합 서피스의 원본 순서, 차이 서피스의 두 서피스), 삼각형 수, 면적, 표고, 복합 서피스가 최신 상태인지를 보여 주는 패널입니다. 복합 서피스의 원본을 이 패널에서 순서 변경, 추가, 제거하거나 끌 수 있습니다. |
| [`SURFACEEXTRACT`](SURFACEEXTRACT.md) | TIN 서피스의 외곽선과 등고선을 3D 폴리라인으로 그립니다. |
| [`SURFACEFROMPOINTCLOUD`](SURFACEFROMPOINTCLOUD.md) | 부착된 포인트 클라우드의 점으로 TIN 서피스를 만듭니다. 클라우드 전체를 쓰거나 윈도우, 다각형, 닫힌 폴리라인 안의 부분만 쓸 수 있습니다. |
| [`SURFACEINTERSECT`](SURFACEINTERSECT.md) | 두 TIN 서피스가 교차하는 3D 선을 하나의 객체로 그립니다. 이 객체는 서피스가 바뀌면 따라 바뀝니다. |
| [`SURFACEOFFSET`](SURFACEOFFSET.md) | TIN 서피스 전체 또는 닫힌 경계 안쪽을 위나 아래로 간격띄우기합니다. 예를 들어 마감 서피스를 각 포장층까지 내릴 수 있습니다. 경계와 간격띄우기 값마다 새 서피스가 만들어지고 원본은 그대로 유지됩니다. |
| [`SURFACERAISE`](SURFACERAISE.md) | TIN 서피스 전체를 올리거나 내립니다. 이 편집은 서피스의 정의에 보관됩니다. |
| [`SURFACESIMPLIFY`](SURFACESIMPLIFY.md) | TIN 서피스를 더 적은 점으로 줄인 사본을 새 서피스로 추가합니다. |
| [`SURFACESLOPEARROWS`](SURFACESLOPEARROWS.md) | TIN 서피스의 모든 삼각형에 물이 흐르는 방향으로 화살표를 그립니다. |
| [`SURFACESLOPEBANDS`](SURFACESLOPEBANDS.md) | TIN 서피스에서 경사 구간별로 해당하는 부분의 외곽선을 그립니다. 구간마다 색상이 다릅니다. |
| [`SURFACESMOOTH`](SURFACESMOOTH.md) | TIN 서피스를 부드럽게 만든 사본을 새 서피스로 추가합니다. |
| [`SURFACESWAPEDGE`](SURFACESWAPEDGE.md) | 지정한 점에 가장 가까운 TIN 서피스 모서리를 바꿉니다. 이 편집은 서피스의 정의에 보관됩니다. |
| [`SURFACETIE`](SURFACETIE.md) | 기준선에서 대상 서피스까지 절토 경사와 성토 경사로 비탈면을 내리거나 올리고, 비탈면이 서피스와 만나는 선을 그립니다. 기준선이나 서피스가 바뀌면 자동으로 갱신됩니다. |
| [`SURFACEWATERSHEDS`](SURFACEWATERSHEDS.md) | TIN 서피스의 각 유역 외곽선을 닫힌 3D 폴리라인으로 그립니다. |
| [`SURFBLEND`](SURFBLEND.md) | 두 서피스의 모서리 사이에 매끄러운 서피스를 만듭니다. |
| [`SURFEXTEND`](SURFEXTEND.md) | 서피스를 한 모서리 너머로 늘립니다. |
| [`SURFEXTRACTCURVE`](SURFEXTRACTCURVE.md) | 서피스 위의 한 점을 지나는 곡선을 서피스를 따라 그립니다. |
| [`SURFFILLET`](SURFFILLET.md) | 두 서피스가 만나는 곳을 모깎기 서피스로 둥글게 만듭니다. |
| [`SURFNETWORK`](SURFNETWORK.md) | 두 방향으로 뻗은 곡선 망을 지나는 서피스를 만듭니다. |
| [`SURFOFFSET`](SURFOFFSET.md) | 서피스에서 일정 거리만큼 떨어진 사본을 만듭니다. |
| [`SURFPATCH`](SURFPATCH.md) | 곡선으로 이루어진 닫힌 경계를 서피스로 채웁니다. |
| [`SURFSCULPT`](SURFSCULPT.md) | 체적을 둘러싸는 서피스로 솔리드를 만듭니다. |
| [`SURFSYM`](SURFSYM.md) | 표면 거칠기 기호(ISO 1302)를 거칠기 값, 가공 방법, 줄무늬 방향과 함께 배치합니다. |
| [`SURFTRIM`](SURFTRIM.md) | 곡선을 따라 서피스의 일부를 잘라 냅니다. |
| [`SURFUNTRIM`](SURFUNTRIM.md) | 서피스의 잘린 부분을 복원합니다. |
| [`SURVEYLABEL`](SURVEYLABEL.md) | 선택한 폴리라인의 정점, 변, 면적을 측량도 방식으로 레이블합니다. |
| [`SURVEYSYMBOLS`](SURVEYSYMBOLS.md) | 측량점 기호를 바로 삽입할 수 있는 블록으로 도면에 추가합니다. |
| [`SVGIN`](SVGIN.md) | SVG 파일을 새 블록으로 가져와 도면에 배치합니다. |
| [`SWEEP`](SWEEP.md) | 하나 이상의 프로파일을 경로 곡선을 따라 스윕하여 3D 솔리드 또는 서피스를 만듭니다. |
| [`SWEPTPATH`](SWEPTPATH.md) | 설계 차량을 경로를 따라 주행시켜 차량이 쓸고 지나가는 포락선, 바퀴와 차체 모서리의 궤적, 차체 외곽선을 그리고, 차량이 따라갈 수 없는 곳에 경고를 표시합니다. |
| [`SYCONSTRAINT`](SYCONSTRAINT.md) | `GCSYMMETRIC`과 같습니다. |
| [`SYNCPVIEWPORTS`](SYNCPVIEWPORTS.md) | 처음 선택한 배치 뷰포트의 뷰, 축척, 스냅, 그리드, 동결된 레이어를 선택한 다른 뷰포트에 복사합니다. |

### T

| 명령어 | 설명 |
|---|---|
| [`TABLE`](TABLE.md) | 빈 표, 표 스타일의 시작 표, 데이터 링크 또는 데이터 추출로 표를 삽입합니다. |
| [`TABLEDIT`](TABLEDIT.md) | 선택한 표 셀의 문자를 편집합니다. |
| [`TABLESTYLE`](TABLESTYLE.md) | 표 스타일을 만들고, 편집하고, 이름을 바꾸고, 삭제하는 표 스타일 관리자를 엽니다. |
| [`TABSURF`](TABSURF.md) | 방향 벡터를 따라 곡선을 스윕하여 다각형 메시를 만듭니다. |
| [`TCASE`](TCASE.md) | 선택한 단일 행 문자와 여러 줄 문자의 대소문자를 변경합니다. |
| [`TCIRCLE`](TCIRCLE.md) | 선택한 단일 행 문자와 여러 줄 문자를 원, 슬롯 또는 직사각형으로 둘러쌉니다. |
| [`TCONSTRAINT`](TCONSTRAINT.md) | `GCTANGENT`와 같습니다. |
| [`TCOUNT`](TCOUNT.md) | 선택한 단일 행 문자에 읽는 순서대로 번호를 매깁니다. 문자를 번호로 대치하거나 문자 앞 또는 뒤에 번호를 추가합니다. |
| [`TEDIT`](TEDIT.md) | `TEXTEDIT`와 같습니다. |
| [`TEXT`](TEXT.md) | 단일 행 문자를 작성합니다. 입력하는 각 줄은 별도의 문자 객체가 됩니다. |
| [`TEXTALIGN`](TEXTALIGN.md) | 여러 문자 객체를 한 선을 따라 균등 간격, 고정 간격 또는 현재 간격으로 정렬합니다. |
| [`TEXTEDIT`](TEXTEDIT.md) | 단일 행 문자, 여러 줄 문자, 속성, 치수, 공차 또는 다중지시선의 문자를 제자리에서 편집합니다. |
| [`TEXTEDITMODE`](TEXTEDITMODE.md) | TEXTEDIT가 객체 하나를 편집한 뒤 끝날지, 다음 객체를 계속 물을지 설정합니다. |
| [`TEXTFIT`](TEXTFIT.md) | 선택한 단일 행 문자의 폭 비율을 변경하여 각 문자의 폭을 입력한 폭과 정확히 같게 만듭니다. |
| [`TEXTMASK`](TEXTMASK.md) | 선택한 문자 뒤에 가리기 마스크를 넣어 문자 아래의 선을 숨기거나, 이 마스크를 제거합니다. |
| [`TEXTSCR`](TEXTSCR.md) | 명령행의 전체 텍스트가 표시되는 텍스트 창(명령 기록 팔레트)을 엽니다. |
| [`TEXTTOBACK`](TEXTTOBACK.md) | 현재 공간의 모든 문자, 여러 줄 문자, 치수를 그리기 순서의 맨 뒤로 보냅니다. |
| [`TEXTTOFRONT`](TEXTTOFRONT.md) | 현재 공간의 모든 문자, 여러 줄 문자, 치수를 그리기 순서의 맨 앞으로 가져옵니다. |
| [`THICKEN`](THICKEN.md) | 서피스에 두께를 주어 3D 솔리드로 바꿉니다. |
| [`TOLERANCE`](TOLERANCE.md) | 기하학적 공차 대화상자를 열고 형상 제어 프레임을 도면에 배치합니다. |
| [`TOOLBAR`](TOOLBAR.md) | 도구막대로 표시할 수 있는 리본 패널을 나열하고, 이름으로 지정하여 표시하거나 고정하거나 숨깁니다. |
| [`TOOLPALETTES`](TOOLPALETTES.md) | 블록과 그리기 도구를 팔레트 탭에 보관하고 한 번의 클릭으로 사용하는 도구 팔레트 패널을 엽니다. |
| [`TOOLPALETTESCLOSE`](TOOLPALETTESCLOSE.md) | 도구 팔레트 패널을 닫습니다. |
| [`TOPOGRID`](TOPOGRID.md) | 직사각형 영역에 좌표 그리드를 그립니다. 그리드 교점의 십자 표시, 이중 테두리, 테두리 사이의 동거와 북거가 포함됩니다. |
| [`TORIENT`](TORIENT.md) | 문자, 여러 줄 문자, 속성 정의, 블록 속성을 지정한 각도로 회전하거나, 바로 읽히도록 뒤집습니다. |
| [`TORUS`](TORUS.md) | 중심, 고리 반지름, 튜브 반지름으로 솔리드 토러스(고리)를 만듭니다. |
| [`TP`](TP.md) | `TOOLPALETTES`와 같습니다. |
| [`TRACE`](TRACE.md) | 지정한 점들을 지나는 일정한 폭의 솔리드 채우기 띠를 그립니다. 띠는 폭이 있는 폴리라인으로 저장됩니다. |
| [`TRANSFORM`](TRANSFORM.md) | 원본 점과 대상 점의 쌍을 원하는 수만큼 지정하고 최소제곱법으로 맞춘 헬메르트 변환 또는 아핀 변환으로 객체를 이동, 회전, 축척 조정하며, 각 쌍의 잔차를 나열합니다. |
| [`TRANSPARENCY`](TRANSPARENCY.md) | 선택한 래스터 이미지의 투명 픽셀을 켜거나 끕니다. |
| [`TRAVERSEADJUSTMENT`](TRAVERSEADJUSTMENT.md) | 저장된 트래버스의 폐합을 표시하고, 컴퍼스·트랜싯·크랜들·그랜트 라인 방법으로 조정하여 결과를 파일로 저장하고 도면에 그립니다. |
| [`TRAVERSEEDITOR`](TRAVERSEEDITOR.md) | 트래버스 편집기를 엽니다. 트래버스를 한 행씩 입력하고, COGO 점과 선으로 그리고, 파일로 저장합니다. |
| [`TRIM`](TRIM.md) | 객체에서 클릭한 부분을 다른 객체와 만나는 곳까지 잘라 제거합니다. |
| [`TS`](TS.md) | `TABLESTYLE`과 같습니다. |
| [`TXT2MTXT`](TXT2MTXT.md) | 선택한 단일 행 문자와 여러 줄 문자를 하나의 여러 줄 문자 객체로 합치거나, 각 문자를 개별 여러 줄 문자로 변환합니다. |
| [`TXTEXP`](TXTEXP.md) | 선택한 문자를 글자의 윤곽선을 따라가는 폴리라인으로 대치합니다. |

### U

| 명령어 | 설명 |
|---|---|
| [`U`](U.md) | `UNDO`와 같습니다. |
| [`UCS`](UCS.md) | 그리기에 사용하는 사용자 좌표계(UCS)를 설정합니다. 원점을 이동하거나, 회전하거나, 면, 객체 또는 뷰에 맞추고, 이름을 붙여 저장하거나 복원합니다. |
| [`UCSICON`](UCSICON.md) | UCS 아이콘을 표시하거나 숨기고, 아이콘을 UCS 원점에 둘지 뷰의 구석에 둘지 설정합니다. |
| [`UN`](UN.md) | `UNITS`와 같습니다. |
| [`UNDERLAY`](UNDERLAY.md) | 선택한 PDF, DWF, DGN 언더레이의 페이드, 대비, 가시성, 단색, 자르기(clip)를 변경합니다. |
| [`UNDO`](UNDO.md) | 마지막 작업 또는 지정한 수만큼의 작업을 실행 취소합니다. |
| [`UNGROUP`](UNGROUP.md) | 선택한 객체가 포함된 그룹을 해제합니다. 객체 자체는 도면에 남습니다. |
| [`UNION`](UNION.md) | 둘 이상의 3D 솔리드, 영역 또는 서피스를 객체 하나로 결합합니다. |
| [`UNISOLATEOBJECTS`](UNISOLATEOBJECTS.md) | ISOLATEOBJECTS 또는 HIDEOBJECTS로 숨긴 모든 객체를 다시 표시합니다. 숨겨진 상태로 도면에 저장된 객체도 포함됩니다. |
| [`UNITS`](UNITS.md) | 길이와 각도의 표기 방식 및 도면 단위 하나의 실제 크기를 설정하는 도면 단위 대화상자를 엽니다. |
| [`UPDATEFIELD`](UPDATEFIELD.md) | 선택한 객체의 필드를 다시 계산하여 현재 값을 표시합니다. |

### V

| 명령어 | 설명 |
|---|---|
| [`VCONSTRAINT`](VCONSTRAINT.md) | `GCVERTICAL`과 같습니다. |
| [`VERTICAL`](VERTICAL.md) | 도면 영역을 두 개의 뷰포트로 분할합니다. |
| [`VIEW`](VIEW.md) | 현재 뷰를 이름으로 저장하고, 명명된 뷰를 복원, 나열, 삭제합니다. |
| [`VIEWBASE`](VIEWBASE.md) | 모형에 있는 3D 솔리드의 기준 뷰를 배치에 놓고, 이어서 투영 뷰를 놓습니다. |
| [`VIEWDETAIL`](VIEWDETAIL.md) | 도면 뷰의 일부를 원으로 둘러싸고, 그 부분을 확대하여 상세 뷰로 배치합니다. |
| [`VIEWEDITCORRIDORSECTION`](VIEWEDITCORRIDORSECTION.md) | 코리더의 횡단면을 지반과 함께 측점별로 보여 주고, 단면을 추가하거나 제거합니다. |
| [`VIEWPROJ`](VIEWPROJ.md) | 기존 도면 뷰의 투영 뷰(직교 또는 등각투영)를 배치합니다. |
| [`VIEWSECTION`](VIEWSECTION.md) | 도면 뷰를 선을 따라 전체 단면으로 자르고 해치된 단면 뷰를 배치합니다. |
| [`VIEWTEMPLATE`](VIEWTEMPLATE.md) | 배치 뷰포트가 명명된 뷰 템플릿을 따르게 합니다. 뷰 템플릿은 뷰포트의 레이어를 설정하며, 원하면 축척도 설정합니다. |
| [`VIEWUPDATE`](VIEWUPDATE.md) | 배치에 있는 모든 도면 뷰를 현재 3D 모형으로 다시 그립니다. |
| [`VIEWUPDATEAUTO`](VIEWUPDATEAUTO.md) | 도면 뷰의 자동 업데이트를 켜거나 끕니다. |
| [`VISIBILITYSTATES`](VISIBILITYSTATES.md) | BricsCAD 파라메트릭 블록의 가시성 상태를 블록 자체 도면의 모델 공간에서 만들고 편집합니다. 상태는 BricsCAD와 같은 방식으로 저장됩니다. |
| [`VISIBILITYSTATESPANELCLOSE`](VISIBILITYSTATESPANELCLOSE.md) | 가시성 상태 팔레트를 닫습니다. |
| [`VISIBILITYSTATESPANELOPEN`](VISIBILITYSTATESPANELOPEN.md) | BricsCAD 파라메트릭 블록의 가시성 상태를 블록 자체 도면의 모델 공간에서 표시, 전환, 정렬, 편집하는 가시성 상태 팔레트를 엽니다. |
| [`VISUALSTYLES`](VISUALSTYLES.md) | 현재 뷰포트의 비주얼 스타일을 선택하고 모서리 설정을 지정하는 비주얼 스타일 관리자를 엽니다. |
| [`VPAREAS`](VPAREAS.md) | 각 배치 뷰포트의 영역을 배치 이름 및 축척과 함께 모델 공간에 윤곽선으로 표시합니다. |
| [`VPCLIP`](VPCLIP.md) | 배치 뷰포트를 닫힌 객체 또는 직접 그린 다각형에 맞춰 자르거나, 자르기를 제거합니다. |
| [`VPJOIN`](VPJOIN.md) | 타일형 뷰포트를 다시 하나의 뷰포트로 결합합니다. |
| [`VPLAYER`](VPLAYER.md) | 현재 배치 뷰포트에서만, 또는 배치의 모든 뷰포트에서 레이어를 동결하거나 동결 해제합니다. |
| [`VPORTS`](VPORTS.md) | 모델 공간을 타일형 뷰포트로 분할하거나, 도면 공간 배치에서 뷰포트 배열을 만들고 저장하고 복원합니다. |
| [`VPSYNC`](VPSYNC.md) | `SYNCPVIEWPORTS`와 같습니다. |
| [`VS`](VS.md) | `VSCURRENT`와 같습니다. |

### W

| 명령어 | 설명 |
|---|---|
| [`WATERDROP`](WATERDROP.md) | 지정한 각 점에서 물이 TIN 서피스를 따라 흘러내리는 경로를 3D 폴리라인으로 그립니다. |
| [`WB`](WB.md) | `WBLOCK`과 같습니다. `-WB`는 `-WBLOCK`과 같습니다. |
| [`WBLOCK`](WBLOCK.md) | 선택한 객체, 블록 정의 또는 전체 도면을 새 도면 파일로 저장합니다. |
| [`WEBVERSION`](WEBVERSION.md) | 브라우저에서 Open CAD Studio의 웹 버전을 엽니다. |
| [`WEDGE`](WEDGE.md) | 직사각형 밑면과 높이로 솔리드 쐐기를 만듭니다. |
| [`WELDSYM`](WELDSYM.md) | 용접 종류, 용접 쪽, 크기, 길이, 전체 둘레 용접 및 현장 용접 표시, 꼬리 주기가 있는 용접 기호(ISO 2553, 시스템 A)를 배치합니다. |
| [`WIPEOUT`](WIPEOUT.md) | 뒤에 있는 객체를 배경색으로 가리는 다각형인 가리기(WIPEOUT) 객체를 만듭니다. |
| [`WMFIN`](WMFIN.md) | Windows 메타파일(WMF)을 블록으로 가져와 도면에 배치합니다. |
| [`WSCURRENT`](WSCURRENT.md) | 다른 작업공간(Drafting & Annotation(제도 및 주석), 3D Basics(3D 기본), 3D Modeling(3D 모델링), Classic(클래식) 또는 WSSAVE로 저장한 작업공간)으로 전환하거나, 현재 작업공간을 표시합니다. |
| [`WSSAVE`](WSSAVE.md) | 현재 화면 구성(리본 또는 클래식)과 표시된 리본 탭 및 패널을 명명된 작업공간으로 저장합니다. |

### X

| 명령어 | 설명 |
|---|---|
| [`XA`](XA.md) | `XATTACH`와 같습니다. |
| [`XATTACH`](XATTACH.md) | DWG 또는 DXF 도면이나 IFC 평면도를 외부 참조로 부착합니다. |
| [`XCLIP`](XCLIP.md) | 블록 참조와 외부 참조를 경계에 맞춰 자르거나, 기존 자르기를 변경 또는 제거합니다. |
| [`XDATA`](XDATA.md) | 선택한 객체의 확장 데이터(XDATA)를 나열하거나 추가하거나 제거합니다. |
| [`XLINE`](XLINE.md) | 양방향으로 무한히 이어지는 구성선을 만듭니다. |
| [`XOPEN`](XOPEN.md) | 선택한 외부 참조의 도면 파일을 새 탭에서 엽니다. |
| [`XR`](XR.md) | `XREF`와 같습니다. |
| [`XREF`](XREF.md) | 참조를 부착, 다시 로드, 언로드, 분리, 결합(bind)하는 외부 참조 팔레트를 엽니다. |
| [`XRELOAD`](XRELOAD.md) | 현재 도면의 모든 외부 참조를 파일에서 다시 로드합니다. |

### Z

| 명령어 | 설명 |
|---|---|
| [`ZOOM`](ZOOM.md) | 현재 뷰포트에서 도면의 뷰를 확대하거나 축소합니다. |
| [`ZS`](ZS.md) | 같은 줄에 입력한 축척 비율로 줌합니다. `ZOOM`의 축척 옵션과 같습니다. |
