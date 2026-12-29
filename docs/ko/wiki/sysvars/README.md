# 시스템 변수 레퍼런스 (한국어)

Open CAD Studio 시스템 변수 **470개**의 한국어 매뉴얼 색인입니다. 영문 원본은 [docs/wiki/sysvars/](../../../wiki/sysvars/)에 있습니다.

## 읽는 방법

- `type`은 값의 형식, `saved`는 값이 저장되는 위치, `default`는 기본값, `related`는 관련 명령과 변수입니다.
- 명령행에 변수 이름을 입력하면 현재 값을 확인하고 바꿀 수 있습니다. 명령어 색인은 [명령어 레퍼런스](../commands/README.md)를 참고하십시오.

## 색인

[A](#a) · [B](#b) · [C](#c) · [D](#d) · [E](#e) · [F](#f) · [G](#g) · [H](#h) · [I](#i) · [L](#l) · [M](#m) · [N](#n) · [O](#o) · [P](#p) · [Q](#q) · [R](#r) · [S](#s) · [T](#t) · [U](#u) · [V](#v) · [W](#w) · [X](#x) · [Z](#z)

### A

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`AFLAGS`](AFLAGS.md) | 새 속성 정의를 시작할 때 적용되는 모드를 설정합니다. | 저장 안 함 | 16(위치 잠금) |
| [`ANGBASE`](ANGBASE.md) | 각도 0의 방향을 설정합니다. 다른 방향은 이 방향을 기준으로 측정합니다. | 도면 | 0(동쪽) |
| [`ANGDIR`](ANGDIR.md) | 양의 각도를 시계 반대 방향으로 측정할지 시계 방향으로 측정할지 설정합니다. | 도면 | 0(시계 반대 방향) |
| [`ANNOALLVISIBLE`](ANNOALLVISIBLE.md) | 현재 주석 축척을 지원하지 않는 주석 객체를 표시하거나 숨깁니다. | 도면 | 모델 공간에서는 1(켜짐), 도면 공간 배치에서는 0(꺼짐) |
| [`ANNOAUTOSCALE`](ANNOAUTOSCALE.md) | 새로 설정한 주석 축척을 기존 주석 객체에 추가하고, 어떤 객체에 추가할지 정합니다. | 프로그램 설정 | -4(꺼짐, 모드 4를 기억함) |
| [`ANNOMONITOR`](ANNOMONITOR.md) | 도면과의 연관을 더 이상 확인할 수 없는 치수를 표시합니다. | 프로그램 설정 | -2(배지 없음) |
| [`APERTURE`](APERTURE.md) | 객체 스냅이 점을 잡으려면 커서가 점에 얼마나 가까워야 하는지를 화면 픽셀 단위로 설정합니다. | 프로그램 설정 | 25(픽셀) |
| [`APSTATE`](APSTATE.md) | 블록 작성 팔레트가 표시되어 있는지 알려 줍니다. | 저장 안 함 | 0(표시 안 함) |
| [`ATTDIA`](ATTDIA.md) | 블록을 삽입할 때 속성 값을 대화상자에서 물을지 명령행에서 물을지 설정합니다. | 도면 | 1(대화상자) |
| [`ATTDISP`](ATTDISP.md) | 도면에서 블록 속성을 표시하는 방법을 설정하는 명령입니다. | 도면 | Normal |
| [`ATTMODE`](ATTMODE.md) | 도면에서 블록 속성을 표시하는 방법을 설정합니다. | 도면 | 1(보통) |
| [`ATTMODE0`](ATTMODE0.md) | 모든 블록 속성을 숨깁니다. ATTMODE를 0으로 설정합니다. | 도면 | 해당 없음 |
| [`ATTMODE1`](ATTMODE1.md) | 블록 속성을 정의된 대로 표시합니다(보이는 속성은 표시, 숨김 속성은 숨김). ATTMODE를 1로 설정합니다. | 도면 | 해당 없음 |
| [`ATTMODE2`](ATTMODE2.md) | 숨김 속성을 포함하여 모든 블록 속성을 표시합니다. ATTMODE를 2로 설정합니다. | 도면 | 해당 없음 |
| [`ATTREQ`](ATTREQ.md) | 블록을 삽입할 때 속성 값을 물을지 설정합니다. | 도면 | 1(묻기) |
| [`AUNITS`](AUNITS.md) | 각도를 표시하고 해석하는 형식을 설정합니다. | 도면 | 0(십진 도) |
| [`AUPREC`](AUPREC.md) | 각도를 표시할 소수 자릿수를 설정합니다. | 도면 | 0 |
| [`AUTOCOMPLETEMODE`](AUTOCOMPLETEMODE.md) | 명령행 아래에 일치하는 명령을 나열하는 목록을 켜거나 끕니다. | 프로그램 설정 | 5(켜짐) |

### B

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`BACKGROUNDPLOT`](BACKGROUNDPLOT.md) | 작업을 계속하는 동안 플롯을 백그라운드에서 실행할지 설정합니다. | 프로그램 설정 | 1(단일 플롯을 백그라운드에서 실행) |
| [`BACTIONBARMODE`](BACTIONBARMODE.md) | 블록 편집기에서 동작을 동작 막대에 표시할지 설정합니다. | 프로그램 설정 | 1(동작 막대) |
| [`BACTIONCOLOR`](BACTIONCOLOR.md) | 블록 편집기에서 동작의 색상을 설정합니다. | 프로그램 설정 | 7 |
| [`BCONSTATUSMODE`](BCONSTATUSMODE.md) | 블록 편집기의 객체를 구속된 정도에 따라 다른 색상으로 표시합니다. | 저장 안 함 | 0(꺼짐) |
| [`BDEPENDENCYHIGHLIGHT`](BDEPENDENCYHIGHLIGHT.md) | 블록 편집기에서 선택한 매개변수, 그립 또는 동작에 종속된 객체를 강조합니다. | 프로그램 설정 | 1(켜짐) |
| [`BGRIPOBJCOLOR`](BGRIPOBJCOLOR.md) | 블록 편집기에서 매개변수 그립의 색상을 설정합니다. | 프로그램 설정 | 141 |
| [`BGRIPOBJSIZE`](BGRIPOBJSIZE.md) | 블록 편집기에서 매개변수 그립의 크기를 화면 픽셀 단위로 설정합니다. | 프로그램 설정 | 8(픽셀) |
| [`BINDTYPE`](BINDTYPE.md) | 외부 참조를 결합할 때 그 레이어, 스타일, 블록의 이름을 정하는 방법을 설정합니다. | 프로그램 설정 | 0 |
| [`BLIPMODE`](BLIPMODE.md) | 도면의 블립 표식 설정을 저장합니다. | 도면 | 0(꺼짐) |
| [`BLOCKEDITLOCK`](BLOCKEDITLOCK.md) | 블록을 편집용으로 열 수 없도록 블록 편집기를 잠급니다. | 프로그램 설정 | 0(잠금 해제) |
| [`BLOCKEDITOR`](BLOCKEDITOR.md) | 현재 도면에서 블록 편집기가 열려 있는지 알려 줍니다. | 저장 안 함 | 0(닫힘) |
| [`BLOCKMRULIST`](BLOCKMRULIST.md) | 블록 팔레트의 Recent(최근) 탭에 유지할 최근 사용 블록의 개수를 설정합니다. | 프로그램 설정 | 50 |
| [`BLOCKNAVIGATE`](BLOCKNAVIGATE.md) | 블록 팔레트의 Libraries(라이브러리) 탭에서 처음에 열 폴더를 설정합니다. | 프로그램 설정 | .(없음) |
| [`BLOCKREDEFINEMODE`](BLOCKREDEFINEMODE.md) | 팔레트에서 가져온 블록이 도면에 있는 같은 이름의 블록을 대치할지 설정합니다. | 프로그램 설정 | 1 |
| [`BLOCKSTATE`](BLOCKSTATE.md) | 블록이나 외부 참조를 내부 편집하는 중인지 알려 줍니다. | 저장 안 함 | 0(아니요) |
| [`BLOCKTESTWINDOW`](BLOCKTESTWINDOW.md) | 현재 도면 창이 블록 테스트 창인지 알려 줍니다. | 저장 안 함 | 0(아니요) |
| [`BPARAMETERCOLOR`](BPARAMETERCOLOR.md) | 블록 편집기에서 매개변수의 색상을 설정합니다. | 프로그램 설정 | 170 |
| [`BPARAMETERFONT`](BPARAMETERFONT.md) | 블록 편집기에서 매개변수 레이블과 동작 레이블의 글꼴을 설정합니다. | 프로그램 설정 | Simplex.shx |
| [`BPARAMETERSIZE`](BPARAMETERSIZE.md) | 블록 편집기에서 매개변수 레이블과 동작 레이블의 크기를 화면 픽셀 단위로 설정합니다. | 프로그램 설정 | 12(픽셀) |
| [`BPTEXTHORIZONTAL`](BPTEXTHORIZONTAL.md) | 블록 편집기의 매개변수 레이블을 매개변수에 맞춰 정렬하지 않고 수평으로 유지합니다. | 프로그램 설정 | 1(수평) |
| [`BTMARKDISPLAY`](BTMARKDISPLAY.md) | 블록 편집기에서 커서를 올려놓은 매개변수나 활성 매개변수의 값 세트 표식기를 표시합니다. | 프로그램 설정 | 1(켜짐) |
| [`BVMODE`](BVMODE.md) | 블록 편집기에서 현재 가시성 상태에서 숨겨진 객체를 표시하는 방법을 설정합니다. | 저장 안 함 | 0(숨기기) |

### C

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`CAMERADISPLAY`](CAMERADISPLAY.md) | 도면에서 카메라 글리프를 표시하거나 숨깁니다. | 도면 | 0(숨김) |
| [`CANNOSCALE`](CANNOSCALE.md) | 현재 주석 축척을 설정합니다. 주석 축척은 주석 객체의 크기를 결정합니다. | 도면 | 1:1 |
| [`CANNOSCALEVALUE`](CANNOSCALEVALUE.md) | 현재 주석 축척의 값을 알려 줍니다(읽기 전용). | 저장 안 함(CANNOSCALE을 따름) | 1 |
| [`CCONSTRAINTFORM`](CCONSTRAINTFORM.md) | 새 치수 구속조건을 동적 구속조건으로 할지 주석 구속조건으로 할지 설정합니다. | 저장 안 함 | 0(동적) |
| [`CDIMSTY`](CDIMSTY.md) | 새 치수에 사용하는 현재 치수 스타일을 설정합니다. | 도면 | Standard |
| [`CECOLOR`](CECOLOR.md) | 새 객체에 적용할 색상을 설정합니다. | 도면 | ByLayer |
| [`CELTSCALE`](CELTSCALE.md) | 새 객체에 적용할 선종류 축척을 설정합니다. | 도면 | 1.0 |
| [`CELTYPE`](CELTYPE.md) | 새 객체에 적용할 선종류를 표시합니다. | 도면 | ByLayer |
| [`CELWEIGHT`](CELWEIGHT.md) | 새 객체에 적용할 선가중치를 설정합니다. | 도면 | -1 |
| [`CENTERCROSSGAP`](CENTERCROSSGAP.md) | 새 중심 표식에서 중심 십자와 연장선 사이의 간격을 설정합니다. | 도면 | 0.05x |
| [`CENTERCROSSSIZE`](CENTERCROSSSIZE.md) | 새 중심 표식의 중심 십자 크기를 설정합니다. | 도면 | 0.1x |
| [`CENTEREXE`](CENTEREXE.md) | 새 중심선과 새 중심 표식의 연장선이 형상을 넘어 연장되는 길이를 설정합니다. | 도면 | 영국식 도면에서는 0.12, 미터법 도면에서는 3.5 |
| [`CENTERLAYER`](CENTERLAYER.md) | 새 중심선과 중심 표식을 배치할 레이어를 설정합니다. | 도면 | .(현재 레이어 사용) |
| [`CENTERLTSCALE`](CENTERLTSCALE.md) | 새 중심선과 중심 표식의 선종류 축척을 설정합니다. | 도면 | 1.0 |
| [`CENTERLTYPE`](CENTERLTYPE.md) | 새 중심선과 중심 표식의 선종류를 설정합니다. | 도면 | 비어 있음(CENTER2 선종류) |
| [`CENTERLTYPEFILE`](CENTERLTYPEFILE.md) | 중심선과 중심 표식의 선종류를 읽어 올 선종류 파일을 설정합니다. | 도면 | 영국식 도면에서는 표준 영국식 선종류 파일, 미터법 도면에서는 미터법 선종류 파일 |
| [`CENTERMARKEXE`](CENTERMARKEXE.md) | 새 중심 표식에 연장선을 넣을지 제어합니다. | 도면 | 1(켜짐) |
| [`CETRANSPARENCY`](CETRANSPARENCY.md) | 새 객체에 적용할 투명도를 설정합니다. | 도면 | ByLayer |
| [`CHAMFERA`](CHAMFERA.md) | CHAMFER가 시작값으로 사용하는 첫 번째 거리를 설정합니다. | 저장 안 함 | 0.0000 |
| [`CHAMFERB`](CHAMFERB.md) | CHAMFER가 시작값으로 사용하는 두 번째 거리를 설정합니다. | 저장 안 함 | 0.0000 |
| [`CHAMFERC`](CHAMFERC.md) | CHAMFER가 길이와 각도로 모따기할 때 시작값으로 사용하는 길이를 설정합니다. | 저장 안 함 | 0.0000 |
| [`CHAMFERD`](CHAMFERD.md) | CHAMFER가 길이와 각도로 모따기할 때 시작값으로 사용하는 각도를 설정합니다. | 저장 안 함 | 0 |
| [`CHAMMODE`](CHAMMODE.md) | CHAMFER가 모따기 크기를 재는 방법을 설정합니다. | 저장 안 함 | 0 |
| [`CIRCLERAD`](CIRCLERAD.md) | CIRCLE이 시작값으로 사용하는 반지름을 설정합니다. | 저장 안 함 | 1.0000 |
| [`CLAYER`](CLAYER.md) | 새 객체를 배치하는 레이어인 현재 레이어를 설정합니다. | 도면 | 0 |
| [`CLIPROMPTLINES`](CLIPROMPTLINES.md) | 실행 중인 명령의 임시 프롬프트 줄을 명령행 위에 몇 줄까지 표시할지 설정합니다. | 프로그램 설정 | 3 |
| [`CMDDESCRIPTIONS`](CMDDESCRIPTIONS.md) | 명령행 아래 목록에서 각 명령 옆의 설명을 표시하거나 숨깁니다. | 프로그램 설정 | 1(켜짐) |
| [`CMLJUST`](CMLJUST.md) | 새 여러 줄(MLINE)을 그릴 때 사용하는 자리맞추기를 설정합니다. | 도면 | 0(위) |
| [`CMLSCALE`](CMLSCALE.md) | 새 여러 줄(MLINE)을 그릴 때 사용하는 축척을 설정합니다. | 도면 | 1.0 |
| [`CMLSTYLE`](CMLSTYLE.md) | 새 여러 줄(MLINE)에 사용하는 여러 줄 스타일을 표시합니다. | 도면 | Standard |
| [`COLORSCHEME`](COLORSCHEME.md) | 프로그램 창의 색상 테마를 설정합니다. | 프로그램 설정 | Oxocarbon |
| [`COLORTHEME`](COLORTHEME.md) | 프로그램 창을 어두운 테마와 밝은 테마 사이에서 전환합니다. | 프로그램 설정 | 0(어두움) |
| [`COMMANDLINEFADETIME`](COMMANDLINEFADETIME.md) | 명령행 위의 기록 줄이 서서히 사라지기 전까지 표시되는 시간을 설정합니다. | 프로그램 설정 | 3000(밀리초) |
| [`COMMANDLINEOPACITY`](COMMANDLINEOPACITY.md) | 명령행 패널의 불투명도를 설정합니다. | 프로그램 설정 | 80(퍼센트) |
| [`COMPARECOLORADDED`](COMPARECOLORADDED.md) | 도면 비교에서 추가된 객체를 표시하는 색상을 설정합니다. | 프로그램 설정 | 64,217,89(초록색) |
| [`COMPARECOLORMODIFIED`](COMPARECOLORMODIFIED.md) | 도면 비교에서 변경된 객체를 표시하는 색상을 설정합니다. | 프로그램 설정 | 242,166,38(주황색) |
| [`COMPARECOLORREMOVED`](COMPARECOLORREMOVED.md) | 도면 비교에서 제거된 객체를 표시하는 색상을 설정합니다. | 프로그램 설정 | 242,77,64(빨간색) |
| [`COMPARETOLERANCE`](COMPARETOLERANCE.md) | 도면 비교에서 두 점을 같은 점으로 보려면 얼마나 가까워야 하는지를 설정합니다. | 프로그램 설정 | 0.0001 |
| [`CONSTRAINTBARDISPLAY`](CONSTRAINTBARDISPLAY.md) | 기하학적 구속조건의 구속조건 막대를 언제 표시할지 제어합니다. | 프로그램 설정 | 3(둘 다) |
| [`CONSTRAINTBARMODE`](CONSTRAINTBARMODE.md) | 구속조건 막대에 표시할 기하학적 구속조건의 종류를 설정합니다. | 프로그램 설정 | 4095(모든 종류) |
| [`CONSTRAINTINFER`](CONSTRAINTINFER.md) | 그리고 편집하는 동안 기하학적 구속조건을 자동으로 적용할지 제어합니다. | 프로그램 설정 | 0(꺼짐) |
| [`CONSTRAINTNAMEFORMAT`](CONSTRAINTNAMEFORMAT.md) | 동적 치수 구속조건의 문자에 표시할 내용을 설정합니다. | 저장 안 함 | 2(이름과 값) |
| [`CONSTRAINTSOLVEMODE`](CONSTRAINTSOLVEMODE.md) | 편집 후 구속조건을 해석할 때 객체의 크기를 유지할지 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`COORDS`](COORDS.md) | 상태 막대의 좌표 표시를 업데이트하는 방법을 제어합니다. | 도면 | 2(점을 지정하는 동안 극좌표) |
| [`CROSSINGAREACOLOR`](CROSSINGAREACOLOR.md) | 걸침 선택 영역(오른쪽에서 왼쪽으로 끌어서 만드는 영역)의 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`CTAB`](CTAB.md) | 현재 배치 탭의 이름을 표시하고 다른 탭으로 전환합니다. | 도면 | Model |
| [`CTABLESTYLE`](CTABLESTYLE.md) | 새 표에 사용하는 표 스타일을 설정합니다. | 도면 | Standard |
| [`CURSORSIZE`](CURSORSIZE.md) | 십자선의 선 길이를 설정합니다. | 프로그램 설정 | 5 |
| [`CURSORTYPE`](CURSORTYPE.md) | 그리기 영역에 표시되는 커서를 설정합니다. | 프로그램 설정 | 0(십자선) |
| [`CVPORT`](CVPORT.md) | 현재 뷰포트를 번호로 나타내고 다른 뷰포트를 현재로 설정합니다. | 저장 안 함 | 2(뷰포트가 하나인 모델 탭) |

### D

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`DELOBJ`](DELOBJ.md) | 객체로 솔리드나 서피스를 만들 때 원본 객체를 삭제할지 제어합니다. | 프로그램 설정 | 1 |
| [`DGNFRAME`](DGNFRAME.md) | 부착된 DGN 언더레이의 프레임을 표시하고 플롯할지 제어합니다. | 도면 | 0(숨김) |
| [`DGNIMPORTMODE`](DGNIMPORTMODE.md) | DGN 가져오기에서 가져온 내용을 넣을 위치를 설정합니다. | 프로그램 설정 | 0(새 도면) |
| [`DGNOSNAP`](DGNOSNAP.md) | 객체 스냅이 부착된 DGN 언더레이 안의 형상을 찾을지 제어합니다. | 저장 안 함 | 1(켜짐) |
| [`DIMADEC`](DIMADEC.md) | 각도 치수의 소수 자릿수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALT`](DIMALT.md) | 1차 측정값 옆에 대체 단위를 표시합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTD`](DIMALTD.md) | 대체 단위의 소수 자릿수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTF`](DIMALTF.md) | 측정값을 대체 단위로 변환하는 승수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTMZF`](DIMALTMZF.md) | 한 단위보다 작아 하위 단위로 표시되는 대체 단위 값의 승수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTMZS`](DIMALTMZS.md) | 하위 단위로 표시되는 대체 단위 값의 접미사를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTRND`](DIMALTRND.md) | 대체 단위 값을 이 증분 단위로 반올림합니다. 0이면 반올림하지 않습니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTTD`](DIMALTTD.md) | 대체 단위 공차의 소수 자릿수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTTZ`](DIMALTTZ.md) | 대체 단위 공차에서 생략할 0을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTU`](DIMALTU.md) | 대체 단위의 단위 형식(과학, 십진, 공학, 건축, 분수 등)을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMALTZ`](DIMALTZ.md) | 대체 단위 값에서 생략할 0을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMAPOST`](DIMAPOST.md) | 대체 단위 측정값의 앞과 뒤에 쓰는 문자를 설정합니다. []는 값을 나타냅니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMARCSYM`](DIMARCSYM.md) | 호 길이 치수에서 호 기호의 위치를 설정합니다. 0은 문자 앞, 1은 문자 위, 2는 없음입니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMASO`](DIMASO.md) | 파일 호환성을 위해 남겨 둔 연관 치수의 이전 스위치입니다. | 도면 | 1(켜짐) |
| [`DIMASSOC`](DIMASSOC.md) | 새 치수를 연관 치수로 할지, 일반 치수 객체로 할지, 개별 조각으로 분해할지 제어합니다. | 도면 | 2(연관) |
| [`DIMASZ`](DIMASZ.md) | 치수 화살촉의 크기를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMATFIT`](DIMATFIT.md) | 문자와 화살촉이 치수보조선 사이에 함께 들어가지 않을 때 무엇을 치수보조선 바깥으로 옮길지 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMAUNIT`](DIMAUNIT.md) | 각도 치수의 단위 형식(도, 도-분-초, 그라드, 라디안)을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMAZIN`](DIMAZIN.md) | 각도 값에서 생략할 0을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMCEN`](DIMCEN.md) | 반지름 치수와 지름 치수의 중심 표식을 설정합니다. 값은 표식의 크기이며, 음수이면 중심선도 그리고, 0이면 표식을 그리지 않습니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMCLRD`](DIMCLRD.md) | 치수선과 화살촉의 색상을 색상 번호로 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMCLRE`](DIMCLRE.md) | 치수보조선의 색상을 색상 번호로 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMCLRT`](DIMCLRT.md) | 치수 문자의 색상을 색상 번호로 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMCONTINUEMODE`](DIMCONTINUEMODE.md) | 연속 치수와 기준선 치수가 시작점이 되는 치수의 레이어와 치수 스타일을 따를지 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`DIMDEC`](DIMDEC.md) | 1차 단위의 소수 자릿수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMDLE`](DIMDLE.md) | 화살촉 대신 눈금을 사용할 때 치수선이 치수보조선을 지나 연장되는 길이를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMDLI`](DIMDLI.md) | 기준선 치수의 치수선 사이 간격을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMDSEP`](DIMDSEP.md) | 소수 값에 사용할 소수 구분 기호를 문자 코드로 설정합니다(46은 마침표, 44는 쉼표). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMEXE`](DIMEXE.md) | 치수보조선이 치수선을 지나 연장되는 길이를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMEXO`](DIMEXO.md) | 측정하는 점에서 치수보조선이 시작되는 위치까지의 거리를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMFRAC`](DIMFRAC.md) | 분수의 표기 방식을 설정합니다: 수평으로 스택, 대각선으로 스택 또는 스택하지 않음. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMFXL`](DIMFXL.md) | 고정 길이 치수보조선이 켜져 있을 때(DIMFXLON) 치수보조선의 길이를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMFXLON`](DIMFXLON.md) | 치수보조선을 고정 길이 DIMFXL로 그립니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMGAP`](DIMGAP.md) | 치수 문자와 치수선 사이의 간격을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMJOGANG`](DIMJOGANG.md) | 꺾기 반지름 치수에서 꺾기의 각도를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMJUST`](DIMJUST.md) | 치수선 방향으로 문자가 놓이는 위치를 설정합니다(가운데, 어느 한쪽 치수보조선 옆 또는 한쪽 치수보조선 위). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMLAYER`](DIMLAYER.md) | 새 치수를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |
| [`DIMLFAC`](DIMLFAC.md) | 선형 측정값을 표시하기 전에 적용하는 비율을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMLIM`](DIMLIM.md) | 측정값을 상한과 하한으로 표시합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMLUNIT`](DIMLUNIT.md) | 선형 치수의 단위 형식을 설정합니다(과학, 십진, 공학, 건축, 분수 등). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMLWD`](DIMLWD.md) | 치수선의 선가중치를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMLWE`](DIMLWE.md) | 치수보조선의 선가중치를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMMZF`](DIMMZF.md) | 하위 단위로 표시되는, 한 단위 미만의 1차 단위 값에 적용할 비율을 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMMZS`](DIMMZS.md) | 하위 단위로 표시되는 1차 단위 값의 접미사를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMPOST`](DIMPOST.md) | 1차 단위 측정값의 앞뒤에 표기할 문자를 설정합니다. <>는 측정값을 나타냅니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMRND`](DIMRND.md) | 측정한 거리를 이 증분에 맞춰 반올림합니다. 0이면 반올림하지 않습니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSAH`](DIMSAH.md) | 치수선의 양 끝에 별도의 화살촉 블록을 사용합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSCALE`](DIMSCALE.md) | 새 치수의 모든 크기(화살촉, 문자, 간격, 간격띄우기)를 하나의 비율로 조정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSD1`](DIMSD1.md) | 치수선의 첫 번째 절반을 생략합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSD2`](DIMSD2.md) | 치수선의 두 번째 절반을 생략합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSE1`](DIMSE1.md) | 첫 번째 치수보조선을 생략합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSE2`](DIMSE2.md) | 두 번째 치수보조선을 생략합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMSHO`](DIMSHO.md) | 치수를 끌고 있는 동안 치수가 업데이트되는지를 제어합니다. | 도면 | 1(켜짐) |
| [`DIMSOXD`](DIMSOXD.md) | 치수보조선 바깥쪽의 치수선을 생략합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTAD`](DIMTAD.md) | 치수선을 기준으로 문자가 놓이는 수직 위치를 설정합니다(가운데, 위, 바깥쪽 등). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTALN`](DIMTALN.md) | 스택된 공차 값을 정렬하는 기준을 설정합니다: 연산자 또는 소수 구분 기호. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTDEC`](DIMTDEC.md) | 공차 값의 소수 자릿수를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTFAC`](DIMTFAC.md) | 치수 문자를 기준으로 공차 문자와 분수 문자의 상대적인 높이를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTFILL`](DIMTFILL.md) | 치수 문자의 배경을 설정합니다: 0은 없음, 1은 도면 배경, 2는 DIMTFILLCLR 색상입니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTFILLCLR`](DIMTFILLCLR.md) | DIMTFILL이 2일 때 치수 문자 뒤에 표시할 색상을 색상 번호로 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTIH`](DIMTIH.md) | 치수보조선 사이의 문자를 수평으로 유지합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTIX`](DIMTIX.md) | 공간이 부족해 문자가 들어가지 않을 때도 문자를 치수보조선 사이에 배치합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTM`](DIMTM.md) | 공차가 켜져 있을 때 표시되는 하한(마이너스) 공차를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTMOVE`](DIMTMOVE.md) | 문자를 이동할 때의 동작을 설정합니다: 치수선이 따라가거나, 지시선이 추가되거나, 문자만 이동합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTOFL`](DIMTOFL.md) | 문자가 치수보조선 바깥쪽에 있을 때도 치수보조선 사이에 치수선을 그립니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTOH`](DIMTOH.md) | 치수보조선 바깥쪽의 문자를 수평으로 유지합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTOL`](DIMTOL.md) | 새 치수의 공차를 켜거나 끕니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTOLJ`](DIMTOLJ.md) | 측정값을 기준으로 공차 값의 수직 정렬을 설정합니다(아래, 가운데, 위). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTP`](DIMTP.md) | 공차가 켜져 있을 때 표시되는 상한(플러스) 공차를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTSZ`](DIMTSZ.md) | 화살촉 대신 그리는 기울어진 눈금의 크기를 설정합니다. 0이면 화살촉을 그립니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTVP`](DIMTVP.md) | DIMTAD가 0일 때 문자가 치수선 위나 아래로 떨어지는 거리를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTXT`](DIMTXT.md) | 치수 문자의 높이를 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTXTDIRECTION`](DIMTXTDIRECTION.md) | 치수 문자를 읽는 방향을 설정합니다: 0은 왼쪽에서 오른쪽, 1은 오른쪽에서 왼쪽입니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMTZIN`](DIMTZIN.md) | 공차 값에서 어떤 0을 생략할지 설정합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMUPT`](DIMUPT.md) | 치수선을 배치하는 점을 지정할 때 문자 위치도 함께 지정되게 합니다. | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DIMZIN`](DIMZIN.md) | 1차 단위 값에서 어떤 0을 생략할지 설정합니다(선행 0, 후행 0, 0피트 또는 0인치). | 도면(치수 스타일) | 현재 치수 스타일의 값 |
| [`DISPSILH`](DISPSILH.md) | 와이어프레임 및 모서리 표시 모드에서 3D 솔리드의 실루엣 모서리를 표시할지를 제어합니다. | 도면 | 1(켜짐) |
| [`DIVMESHBOXHEIGHT`](DIVMESHBOXHEIGHT.md) | 메시 상자의 높이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHBOXLENGTH`](DIVMESHBOXLENGTH.md) | 메시 상자의 길이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHBOXWIDTH`](DIVMESHBOXWIDTH.md) | 메시 상자의 폭 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHCONEAXIS`](DIVMESHCONEAXIS.md) | 메시 원추의 밑면 둘레 분할 수를 설정합니다. | 저장 안 함 | 8 |
| [`DIVMESHCONEBASE`](DIVMESHCONEBASE.md) | 메시 원추의 밑면 중심에서 가장자리까지의 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHCONEHEIGHT`](DIVMESHCONEHEIGHT.md) | 메시 원추의 높이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHCYLAXIS`](DIVMESHCYLAXIS.md) | 메시 원통의 밑면 둘레 분할 수를 설정합니다. | 저장 안 함 | 8 |
| [`DIVMESHCYLBASE`](DIVMESHCYLBASE.md) | 메시 원통의 밑면 중심에서 가장자리까지의 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHCYLHEIGHT`](DIVMESHCYLHEIGHT.md) | 메시 원통의 높이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHPYRBASE`](DIVMESHPYRBASE.md) | 메시 피라미드의 밑면 중심에서 가장자리까지의 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHPYRHEIGHT`](DIVMESHPYRHEIGHT.md) | 메시 피라미드의 높이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHPYRLENGTH`](DIVMESHPYRLENGTH.md) | 메시 피라미드의 밑면 각 변의 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHSPHEREAXIS`](DIVMESHSPHEREAXIS.md) | 메시 구의 축 둘레 분할 수를 설정합니다. | 저장 안 함 | 12 |
| [`DIVMESHSPHEREHEIGHT`](DIVMESHSPHEREHEIGHT.md) | 메시 구의 한 극에서 반대쪽 극까지의 분할 수를 설정합니다. | 저장 안 함 | 6 |
| [`DIVMESHTORUSPATH`](DIVMESHTORUSPATH.md) | 메시 토러스의 스윕 경로 방향 분할 수를 설정합니다. | 저장 안 함 | 8 |
| [`DIVMESHTORUSSECTION`](DIVMESHTORUSSECTION.md) | 메시 토러스의 튜브 둘레 분할 수를 설정합니다. | 저장 안 함 | 8 |
| [`DIVMESHWEDGEHEIGHT`](DIVMESHWEDGEHEIGHT.md) | 메시 쐐기의 높이 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHWEDGELENGTH`](DIVMESHWEDGELENGTH.md) | 메시 쐐기의 길이 방향 분할 수를 설정합니다. | 저장 안 함 | 4 |
| [`DIVMESHWEDGESLOPE`](DIVMESHWEDGESLOPE.md) | 메시 쐐기의 경사 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DIVMESHWEDGEWIDTH`](DIVMESHWEDGEWIDTH.md) | 메시 쐐기의 폭 방향 분할 수를 설정합니다. | 저장 안 함 | 3 |
| [`DONUTID`](DONUTID.md) | 새 도넛의 기본 안쪽 지름을 설정합니다. | 저장 안 함 | 0.5 |
| [`DONUTOD`](DONUTOD.md) | 새 도넛의 기본 바깥쪽 지름을 설정합니다. | 저장 안 함 | 1.0 |
| [`DRAGMODE`](DRAGMODE.md) | 객체를 끌고 있는 동안 객체가 표시되는 방식을 제어합니다. | 도면 | 2(자동) |
| [`DWFFRAME`](DWFFRAME.md) | DWF 언더레이의 프레임을 표시하고 플롯할지를 제어합니다. | 도면 | 2(표시하고 플롯하지 않음) |
| [`DWFOSNAP`](DWFOSNAP.md) | 객체 스냅이 부착된 DWF 언더레이 안의 형상을 찾을지를 제어합니다. | 저장 안 함 | 1(켜짐) |
| [`DXEVAL`](DXEVAL.md) | 데이터 추출 표를 도면과 대조하여 확인하는 시점과, 최신 상태가 아닌 표를 묻지 않고 업데이트할지를 제어합니다. | 도면 | 12(플롯 및 게시) |
| [`DYNCONSTRAINTDISPLAY`](DYNCONSTRAINTDISPLAY.md) | 동적 치수 구속조건을 표시할지를 제어합니다. | 저장 안 함 | 1(켜짐) |
| [`DYNDIGRIP`](DYNDIGRIP.md) | 그립을 신축하는 동안 동적 입력이 표시할 치수를 설정합니다. | 프로그램 설정 | 31(모두) |
| [`DYNDIVIS`](DYNDIVIS.md) | 그립을 신축하는 동안 동적 입력이 한 번에 표시할 치수의 수를 설정합니다. | 프로그램 설정 | 1(두 개) |
| [`DYNMODE`](DYNMODE.md) | 동적 입력을 켜거나 끕니다. | 프로그램 설정 | 3(켜짐) |
| [`DYNPICOORDS`](DYNPICOORDS.md) | 입력한 두 번째 점을 마지막 점에 대한 상대 좌표로 볼지 절대 좌표로 볼지 설정합니다. | 프로그램 설정 | 0(상대) |
| [`DYNPIFORMAT`](DYNPIFORMAT.md) | 입력한 두 번째 점을 극좌표로 볼지 직교좌표로 볼지 설정합니다. | 프로그램 설정 | 0(극좌표) |
| [`DYNPIVIS`](DYNPIVIS.md) | 동적 입력이 포인터 입력 상자를 표시하는 시점을 설정합니다. | 프로그램 설정 | 1(점을 요구할 때) |
| [`DYNPROMPT`](DYNPROMPT.md) | 동적 입력이 명령 프롬프트와 입력한 내용을 십자선 옆에 표시할지 설정합니다. | 프로그램 설정 | 1(십자선 위치) |

### E

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`ELEVATION`](ELEVATION.md) | 현재 고도, 즉 현재 UCS 평면 위의 높이를 설정합니다. | 도면 | 0.0 |
| [`ERSTATE`](ERSTATE.md) | 외부 참조 팔레트가 열려 있는지를 표시합니다. | 저장 안 함 | 0(닫힘) |
| [`EXPLMODE`](EXPLMODE.md) | EXPLODE와 BURST가 축척이 균일하지 않은 블록 참조를 분해할지를 제어합니다. | 도면 | 1(켜짐) |

### F

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`FACETERDEVNORMAL`](FACETERDEVNORMAL.md) | MESHSMOOTH가 솔리드, 서피스 또는 영역을 분할할 때 이웃한 면 사이의 최대 각도를 도 단위로 설정합니다. | 저장 안 함 | 40 |
| [`FACETERDEVSURFACE`](FACETERDEVSURFACE.md) | MESHSMOOTH가 만드는 메시가 원래 표면에서 떨어질 수 있는 거리를 설정합니다. | 저장 안 함 | 0.001 |
| [`FACETERMESHTYPE`](FACETERMESHTYPE.md) | MESHSMOOTH가 솔리드, 서피스, 영역으로 만드는 면의 종류를 설정합니다. | 저장 안 함 | 0 |
| [`FACETERSMOOTHLEV`](FACETERSMOOTHLEV.md) | MESHSMOOTH가 만드는 메시의 부드럽기 수준을 설정합니다. | 저장 안 함 | 1 |
| [`FACETRES`](FACETRES.md) | 솔리드의 곡면을 얼마나 세밀하게 음영처리할지 설정합니다. | 도면 | 0.5 |
| [`FIELDDISPLAY`](FIELDDISPLAY.md) | 필드를 회색 배경으로 표시할지를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`FIELDEVAL`](FIELDEVAL.md) | 어떤 이벤트가 도면의 필드를 업데이트할지를 제어합니다. | 도면 | 31(모든 이벤트) |
| [`FILEASSOC`](FILEASSOC.md) | Open CAD Studio를 DWG 및 DXF 파일을 여는 프로그램으로 운영 체제에 등록할지를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`FILEDIA`](FILEDIA.md) | 파일 명령이 파일 대화상자를 표시할지, 명령행에서 파일 이름을 물을지를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`FILETAB`](FILETAB.md) | 도면 영역 위쪽의 파일 탭을 표시하거나 숨깁니다. | 프로그램 설정 | 파일 탭 표시 |
| [`FILLETRAD`](FILLETRAD.md) | FILLET을 시작할 때 사용할 반지름을 설정합니다. | 저장 안 함 | 0.0000 |
| [`FILLMODE`](FILLMODE.md) | 해치, 솔리드 채우기, 폭이 있는 폴리라인을 채워서 그릴지를 제어합니다. | 도면 | 1(켜짐) |
| [`FRAME`](FRAME.md) | 이미지, 언더레이, 가리기, 잘린 참조, 포인트 클라우드 자르기의 프레임 표시를 한 번에 설정합니다. | 도면 | 새 도면에서는 3(혼합) |
| [`FRAMES0`](FRAMES0.md) | 이미지, 언더레이, 가리기, 잘린 참조, 포인트 클라우드 자르기의 프레임을 숨깁니다. | 도면 | 없음(동작임) |
| [`FRAMES1`](FRAMES1.md) | 이미지, 언더레이, 가리기, 잘린 참조, 포인트 클라우드 자르기의 프레임을 표시하고 플롯합니다. | 도면 | 없음(동작임) |
| [`FRAMES2`](FRAMES2.md) | 이미지, 언더레이, 가리기, 잘린 참조, 포인트 클라우드 자르기의 프레임을 표시하지만 플롯하지 않습니다. | 도면 | 없음(동작임) |
| [`FRAMES3`](FRAMES3.md) | 프레임 변수의 값이 서로 다를 때 Frames(프레임) 목록의 혼합 상태를 나타냅니다. | 저장 안 함 | 없음(상태 표시임) |

### G

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`GEOMAPMODE`](GEOMAPMODE.md) | 현재 뷰포트에서 도면 뒤에 놓인 온라인 지도의 종류를 표시합니다. | 도면 | 0 |
| [`GEOMARKERVISIBILITY`](GEOMARKERVISIBILITY.md) | 지리적 위치의 표식기를 모델 뷰에 표시할지 여부를 제어합니다. | 도면 | 1(켜짐) |
| [`GEOMETRYCLEANUPSTATE`](GEOMETRYCLEANUPSTATE.md) | 형상 정리 팔레트가 열려 있는지를 나타냅니다. | 저장 안 함 | 0(닫힘) |
| [`GEOMETRYCLEANUPZOOMPAN`](GEOMETRYCLEANUPZOOMPAN.md) | 형상 정리 팔레트에서 오류를 선택하면 그 오류로 줌할지 여부를 설정합니다. | 프로그램 설정 | 1(켜짐) |
| [`GRIDMODE`](GRIDMODE.md) | 현재 뷰포트에서 그리드를 켜거나 끕니다. | 도면 | 0(꺼짐) |
| [`GRIDUNIT`](GRIDUNIT.md) | 현재 뷰포트에서 그리드의 X 및 Y 간격을 설정합니다. | 도면 | 10,10 |
| [`GRIPCOLOR`](GRIPCOLOR.md) | 선택되지 않은 그립의 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`GRIPDYNCOLOR`](GRIPDYNCOLOR.md) | 동적 블록의 사용자 그립 색상을 설정합니다. | 프로그램 설정 | 140 |
| [`GRIPHOT`](GRIPHOT.md) | 선택된(핫) 그립의 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`GRIPHOVER`](GRIPHOVER.md) | 커서가 그립 위에 있는 동안의 그립 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`GRIPOBJLIMIT`](GRIPOBJLIMIT.md) | 그립을 계속 표시할 수 있는 선택 객체의 최대 개수를 설정합니다. | 프로그램 설정 | 100 |
| [`GRIPSIZE`](GRIPSIZE.md) | 그립의 크기를 픽셀 단위로 설정합니다. | 프로그램 설정 | 5 |
| [`GRIPTIPS`](GRIPTIPS.md) | 커서가 동적 블록이나 연관 배열의 그립 위에 있을 때 팁을 표시할지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`GROUPDISPLAYMODE`](GROUPDISPLAYMODE.md) | 그룹 전체를 선택했을 때 그립을 표시하는 방법을 제어합니다. | 프로그램 설정 | 2(중심 그립과 상자) |

### H

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`HALOGAP`](HALOGAP.md) | 3D 뷰에서 한 객체가 다른 객체 뒤로 지나가는 곳에 표시되는 간격을 백분율로 설정합니다. | 도면 | 0 |
| [`HATCHLAYER`](HATCHLAYER.md) | 새 해치를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |
| [`HPANG`](HPANG.md) | 새 해치 패턴이 시작할 때 사용하는 각도를 설정합니다. | 저장 안 함 | 0 |
| [`HPASSOC`](HPASSOC.md) | 새 해치가 연관되어 경계를 따를지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`HPDLGMODE`](HPDLGMODE.md) | HATCH가 실행되는 동안 해치 설정 패널을 표시할지 여부를 제어합니다. | 프로그램 설정 | 2 |
| [`HPGAPTOL`](HPGAPTOL.md) | 완전히 닫히지 않은 영역의 안쪽 점을 지정할 때 해치 경계가 메울 수 있는 최대 간격을 설정합니다. | 프로그램 설정 | 0(경계가 닫혀 있어야 함) |
| [`HPLAYER`](HPLAYER.md) | 새 해치를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |
| [`HPNAME`](HPNAME.md) | 새 해치가 시작할 때 사용하는 패턴을 설정합니다. | 저장 안 함 | _SOLID(솔리드 채우기) |
| [`HPSCALE`](HPSCALE.md) | 새 해치 패턴이 시작할 때 사용하는 축척을 설정합니다. | 저장 안 함 | 1.0 |
| [`HYPERLINKBASE`](HYPERLINKBASE.md) | 도면에 있는 상대 하이퍼링크의 기준이 되는 폴더 또는 주소를 설정합니다. | 도면 | ""(비어 있음: 도면이 있는 폴더) |

### I

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`IMAGEFRAME`](IMAGEFRAME.md) | 래스터 이미지의 프레임을 표시하고 플롯할지 여부를 제어합니다. | 도면 | 1(표시하고 플롯함) |
| [`INPUTSEARCHDELAY`](INPUTSEARCHDELAY.md) | 키를 누른 뒤 명령행이 일치하는 명령을 나열하기까지 기다리는 시간을 설정합니다. | 프로그램 설정 | 300(밀리초) |
| [`INSBASE`](INSBASE.md) | 현재 공간의 기준점을 설정합니다. 이 점은 이 도면을 다른 도면에 삽입할 때 삽입점으로 사용됩니다. | 도면 | 0,0,0 |
| [`INSNAME`](INSNAME.md) | INSERT의 명령행 형식에서 제시하는 기본 블록 이름을 저장합니다. | 저장 안 함 | ""(없음) |
| [`INSUNITS`](INSUNITS.md) | 도면 단위를 설정합니다. 단위가 다른 도면에서 삽입한 블록과 도면의 축척을 조정하는 데 사용됩니다. | 도면 | 새 도면은 6(미터), 값이 저장되지 않은 파일은 0(단위 없음) |
| [`INSUNITSDEFSOURCE`](INSUNITSDEFSOURCE.md) | 자체 삽입 단위가 단위 없음인 블록이나 도면을 삽입할 때 적용할 단위를 설정합니다. | 프로그램 설정 | 0 |
| [`INSUNITSDEFTARGET`](INSUNITSDEFTARGET.md) | 현재 도면의 INSUNITS가 0일 때, 삽입한 내용의 축척에 사용할 현재 도면의 단위를 설정합니다. | 프로그램 설정 | 0 |
| [`ISAVEBAK`](ISAVEBAK.md) | 파일을 덮어써서 저장할 때 백업 사본(.bak)을 만들지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`ISOLINES`](ISOLINES.md) | 와이어프레임 표시에서 3D 솔리드와 서피스의 곡면마다 그리는 등각선(isoline)의 개수를 설정합니다. | 도면 | 새 도면은 8, 값이 저장되지 않은 파일은 4 |

### L

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`LAYLOCKFADECTL`](LAYLOCKFADECTL.md) | 잠긴 레이어의 객체를 흐리게 표시하는 정도를 퍼센트로 설정합니다. | 프로그램 설정 | 50 |
| [`LAYOUTCREATEVIEWPORT`](LAYOUTCREATEVIEWPORT.md) | 배치를 처음 열 때 뷰포트를 만들지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`LAYOUTTAB`](LAYOUTTAB.md) | 모델 탭과 배치 탭을 표시하거나 숨깁니다. | 프로그램 설정 | 1(탭 표시) |
| [`LIMCHECK`](LIMCHECK.md) | 모델 공간의 도면 한계를 벗어난 점을 거부할지 여부를 제어합니다. | 도면 | 0(꺼짐) |
| [`LINESMOOTHING`](LINESMOOTHING.md) | 선의 가장자리를 부드럽게 그릴지, 픽셀 그대로 선명하게 그릴지를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`LINETYPE3DPLINE`](LINETYPE3DPLINE.md) | 3D 폴리라인을 선종류대로 그릴지, 연속선으로 유지할지를 설정합니다. | 프로그램 설정 | 0(꺼짐) |
| [`LOGFILEMODE`](LOGFILEMODE.md) | 명령행에 표시되는 모든 내용을 로그 파일에도 쓸지 여부를 제어합니다. | 프로그램 설정 | 0(꺼짐) |
| [`LOGFILEPATH`](LOGFILEPATH.md) | 명령행 로그 파일을 쓸 폴더를 설정합니다. | 프로그램 설정 | ""(설정 폴더 안의 logs 폴더) |
| [`LTSCALE`](LTSCALE.md) | 도면에 있는 모든 객체의 전체 선종류 축척을 설정합니다. | 도면 | 1.0 |
| [`LUNITS`](LUNITS.md) | 길이와 좌표를 표시하는 형식을 설정합니다. | 도면 | 2(십진) |
| [`LUPREC`](LUPREC.md) | 길이와 좌표에 표시할 소수 자릿수를 설정합니다. | 도면 | 4 |
| [`LWDEFAULT`](LWDEFAULT.md) | Default(기본값) 선가중치의 폭을 설정합니다. | 프로그램 설정 | 25(0.25 mm) |
| [`LWDISPLAY`](LWDISPLAY.md) | 객체를 선가중치대로 그릴지 여부를 제어합니다. | 도면 | 0(꺼짐) |

### M

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`MATCHMODE`](MATCHMODE.md) | MATCHPROP이 원본 객체에서 복사할 특성을 설정합니다. 특성마다 비트 하나를 사용합니다. | 프로그램 설정 | 261631(플롯 스타일을 제외한 모든 특성) |
| [`MAXACTVP`](MAXACTVP.md) | 한 번에 활성화할 수 있는 배치 뷰포트의 최대 개수를 설정합니다. | 도면 | 64 |
| [`MBUTTONPAN`](MBUTTONPAN.md) | 도면 영역에서 마우스 가운데 버튼(또는 휠 버튼)의 기능을 설정합니다. | 프로그램 설정 | 1(초점이동) |
| [`MEASUREMENT`](MEASUREMENT.md) | 프로그램 라이브러리의 해치 패턴과 선종류의 크기에 대해 도면이 영국식인지 미터법인지를 설정합니다. | 도면 | 새 도면은 1(미터법), 값이 저장되지 않은 파일은 0(영국식) |
| [`MEASUREMODE`](MEASUREMODE.md) | MEASUREGEOM이 빠른 측정으로 시작할지 여부를 설정합니다. | 프로그램 설정 | 0 |
| [`MENUBAR`](MENUBAR.md) | 메뉴 막대를 표시하거나 숨깁니다. | 프로그램 설정 | 0(숨김) |
| [`MIRRTEXT`](MIRRTEXT.md) | MIRROR가 문자를 뒤집을지, 읽을 수 있는 상태로 유지할지를 제어합니다. | 도면 | 0(꺼짐) |
| [`MLEADERLAYER`](MLEADERLAYER.md) | 새 다중지시선을 배치할 레이어를 설정합니다. | 도면 | .(현재 레이어) |
| [`MODEMACRO`](MODEMACRO.md) | DIESEL 문자열로 계산한 사용자 문자를 상태 막대의 왼쪽 끝에 표시합니다. | 저장 안 함 | ""(표시 안 함) |
| [`MSLTSCALE`](MSLTSCALE.md) | 모델 공간의 선종류에 현재 주석 축척을 적용할지 여부를 제어합니다. | 도면 | 1(켜짐) |
| [`MSOLESCALE`](MSOLESCALE.md) | 모델 공간에 있는 OLE 객체의 축척 값을 저장합니다. 이 값은 도면 파일에 보관됩니다. | 도면 | 1.0 |

### N

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`NAVVCUBEOPACITY`](NAVVCUBEOPACITY.md) | 커서가 ViewCube에서 떨어져 있을 때 ViewCube의 불투명도를 설정합니다. | 프로그램 설정 | 50(퍼센트) |

### O

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`OFFSETDIST`](OFFSETDIST.md) | OFFSET이 시작할 때 사용하는 거리를 설정합니다. | 저장 안 함 | 1.0000 |
| [`OFFSETGAPTYPE`](OFFSETGAPTYPE.md) | 폴리라인을 바깥쪽으로 간격띄우기할 때 구석을 닫는 방법을 설정합니다. | 프로그램 설정 | 0(연장) |
| [`OLEFRAME`](OLEFRAME.md) | OLE 객체의 프레임을 표시하고 플롯할지 여부를 제어합니다. | 도면 | 2(표시하고 플롯하지 않음) |
| [`OLEHIDE`](OLEHIDE.md) | 어떤 OLE 객체를 표시할지 제어합니다. | 프로그램 설정 | 0(모두 표시) |
| [`OLEQUALITY`](OLEQUALITY.md) | 새 OLE 객체에 적용할 플롯 품질을 설정합니다. | 프로그램 설정 | 3(자동) |
| [`OLESTARTUP`](OLESTARTUP.md) | OLE 시작 스위치를 저장합니다. 이 값은 도면 파일에 보관됩니다. | 도면 | 0(꺼짐) |
| [`ORTHOMODE`](ORTHOMODE.md) | 커서를 수평 및 수직 방향으로 제한할지 여부를 제어합니다. | 도면 | 0(꺼짐) |
| [`OSMODE`](OSMODE.md) | 계속 적용할 객체 스냅 모드를 설정합니다. 모드마다 비트 하나를 사용합니다. | 프로그램 설정 | 63(끝점, 중간점, 중심, 노드, 사분점, 교차점) |
| [`OSNAPZ`](OSNAPZ.md) | 객체 스냅이 스냅한 객체의 Z 값을 사용할지, 현재 고도를 사용할지를 제어합니다. | 프로그램 설정 | 0(꺼짐) |

### P

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`PAPERUPDATE`](PAPERUPDATE.md) | 선택한 프린터가 페이지 설정의 용지 크기를 지원하지 않을 때의 동작을 제어합니다. | 프로그램 설정 | 0(시트 유지) |
| [`PDFFRAME`](PDFFRAME.md) | PDF 언더레이의 프레임을 표시하고 플롯할지 여부를 제어합니다. | 도면 | 1(표시하고 플롯함) |
| [`PDFIMPORTFILTER`](PDFIMPORTFILTER.md) | PDFIMPORT에서 제외할 PDF 내용의 종류를 설정합니다. 종류마다 비트 하나를 사용합니다. | 저장 안 함 | 8(래스터 이미지 제외) |
| [`PDFIMPORTIMAGEPATH`](PDFIMPORTIMAGEPATH.md) | PDFIMPORT가 추출한 래스터 이미지를 저장할 폴더를 설정합니다. | 저장 안 함 | PDF Images(PDF 파일 옆의 폴더) |
| [`PDFIMPORTLAYERS`](PDFIMPORTLAYERS.md) | PDFIMPORT가 가져온 객체를 배치할 레이어를 설정합니다. | 저장 안 함 | 0(PDF 레이어) |
| [`PDFIMPORTMODE`](PDFIMPORTMODE.md) | PDFIMPORT가 가져온 객체를 만드는 방법을 설정합니다. 옵션마다 비트 하나를 사용합니다. | 저장 안 함 | 6(선가중치 적용, 세그먼트 결합) |
| [`PDFIMPORTOCR`](PDFIMPORTOCR.md) | 래스터 트레이싱 전에 선택적 한글/영문 OCR을 실행해 문자 영역을 마스킹하고 편집 가능한 MTEXT로 복원할지 설정합니다. | 저장 안 함 | 0(꺼짐) |
| [`PDFIMPORTRASTERMODE`](PDFIMPORTRASTERMODE.md) | PDFIMPORT가 PDF 페이지의 래스터 이미지를 처리하는 방식을 설정합니다. | 저장 안 함 | 0(PNG 파일 첨부) |
| [`PDFIMPORTTRACESPLIT`](PDFIMPORTTRACESPLIT.md) | 래스터 트레이싱 결과를 선폭 기준으로 굵은/가는 CAD 레이어로 자동 분리할지 설정합니다. | 저장 안 함 | 0(단일 형상 레이어) |
| [`PDFOSNAP`](PDFOSNAP.md) | 객체 스냅이 PDF 언더레이 안의 형상을 찾을지 여부를 제어합니다. | 저장 안 함 | 1(켜짐) |
| [`PDFSHXBESTFONT`](PDFSHXBESTFONT.md) | PDFSHXTEXT가 모든 글꼴을 비교하여 가장 잘 맞는 글꼴을 사용할지 여부를 제어합니다. | 프로그램 설정 | 0(꺼짐) |
| [`PDFSHXLAYER`](PDFSHXLAYER.md) | PDF 문자 인식으로 만든 문자를 배치할 레이어를 설정합니다. | 프로그램 설정 | ON (1) |
| [`PDFSHXTEXTSETTINGS`](PDFSHXTEXTSETTINGS.md) | 다음 PDF 문자 인식에서 설정을 먼저 열게 합니다. | 프로그램 설정 | 0(꺼짐) |
| [`PDMODE`](PDMODE.md) | 점 객체를 그리는 데 사용할 모양을 설정합니다. | 도면 | 0(점) |
| [`PDSIZE`](PDSIZE.md) | 점 객체의 표시 크기를 설정합니다. | 도면 | 0(뷰포트 높이의 5%) |
| [`PELLIPSE`](PELLIPSE.md) | ELLIPSE 명령이 실제 타원을 만들지, 폴리라인을 만들지를 설정합니다. | 도면 | 0(실제 타원) |
| [`PERSPECTIVE`](PERSPECTIVE.md) | 현재 뷰를 평행 투영과 투시 투영 사이에서 전환합니다. | 저장 안 함(현재 뷰) | 0(평행) |
| [`PICKADD`](PICKADD.md) | 객체를 클릭하면 선택에 추가할지, 기존 선택을 대체할지를 설정합니다. | 프로그램 설정 | 2(추가) |
| [`PICKAUTO`](PICKAUTO.md) | 빈 공간이나 객체 위에서 마우스 버튼을 누를 때 선택 윈도우를 시작하는 방법을 설정합니다. | 프로그램 설정 | 5 |
| [`PICKBOX`](PICKBOX.md) | 커서에 표시되는 선택 상자의 크기와, 객체를 선택하려면 얼마나 가까이 클릭해야 하는지를 설정합니다. | 프로그램 설정 | 3 |
| [`PICKDRAG`](PICKDRAG.md) | 자동 선택 영역을 시작하고 끝내는 방법을 선택합니다. | 프로그램 설정 | 2 |
| [`PICKFIRST`](PICKFIRST.md) | 명령을 시작하기 전에 객체를 선택할 수 있는지 여부를 설정합니다. | 프로그램 설정 | 1(켜짐) |
| [`PICKLOCKED`](PICKLOCKED.md) | 잠긴 레이어의 객체를 선택할 수 있는지 여부를 설정합니다. | 프로그램 설정 | 1(선택 가능) |
| [`PICKSTYLE`](PICKSTYLE.md) | 그룹의 구성원 하나를 선택하면 그룹 전체를 선택할지 여부를 설정합니다. | 도면 | 1(그룹 선택 켜짐) |
| [`PLANLOCK`](PLANLOCK.md) | 모델 뷰를 제도 평면에 잠가 2D 평면 뷰로 유지합니다. | 저장 안 함 | 0(꺼짐) 또는 "Open drawings with the 2D lock on"(2D 잠금을 켠 상태로 도면 열기) 옵션의 값 |
| [`PLIMCHECK`](PLIMCHECK.md) | 현재 도면 공간 배치에서 한계 검사를 켜거나 끕니다. | 도면 | 0(꺼짐) |
| [`PLINEGEN`](PLINEGEN.md) | 2D 폴리라인의 정점에서 선종류 패턴을 이어 가는 방법에 대한 도면 기본값입니다. | 도면 | 0(꺼짐) |
| [`PLINEWID`](PLINEWID.md) | 새 폴리라인의 기본 폭을 설정합니다. | 저장 안 함 | 0.0000 |
| [`PLOTOFFSET`](PLOTOFFSET.md) | 플롯 간격띄우기를 측정하는 기준 위치를 설정합니다. | 프로그램 설정 | 0(인쇄 가능 영역) |
| [`PLOTROTMODE`](PLOTROTMODE.md) | 플롯 회전 설정이며, 이 설정을 사용하는 페이지 설정을 위해 유지됩니다. | 프로그램 설정 | 2 |
| [`PLOTTRANSPARENCYOVERRIDE`](PLOTTRANSPARENCYOVERRIDE.md) | 플롯할 때 객체 투명도를 사용할지 여부를 설정합니다. | 프로그램 설정 | 1(플롯 설정 사용) |
| [`POINTCLOUD2DVSDISPLAY`](POINTCLOUD2DVSDISPLAY.md) | 2D 와이어프레임 비주얼 스타일에서 포인트 클라우드의 상자와 메시지를 표시할지 여부를 설정합니다. | 도면 | 0 |
| [`POINTCLOUDAUTOUPDATE`](POINTCLOUDAUTOUPDATE.md) | 변경 후 포인트 클라우드를 자동으로 재생성하는 포인트 클라우드 설정입니다. | 도면 | 0(꺼짐) |
| [`POINTCLOUDBOUNDARY`](POINTCLOUDBOUNDARY.md) | 클라우드의 경계를 표시하는 포인트 클라우드 설정입니다. | 도면 | 1 |
| [`POINTCLOUDCACHESIZE`](POINTCLOUDCACHESIZE.md) | 메모리 캐시 크기에 대한 포인트 클라우드 설정입니다. | 도면 | 512 |
| [`POINTCLOUDCLIPFRAME`](POINTCLOUDCLIPFRAME.md) | 포인트 클라우드의 자르기 경계를 표시하고 플롯할지 여부를 설정합니다. | 도면 | 2(표시하고 플롯하지 않음) |
| [`POINTCLOUDDENSITY`](POINTCLOUDDENSITY.md) | 포인트 클라우드에 표시할 점의 수를 점 제한에 대한 백분율로 설정합니다. | 도면 | 15 |
| [`POINTCLOUDLIGHTING`](POINTCLOUDLIGHTING.md) | 음영처리된 비주얼 스타일에서 포인트 클라우드에 조명을 적용하는 방법을 설정합니다. | 도면 | 0(조명 없음) |
| [`POINTCLOUDLIGHTSOURCE`](POINTCLOUDLIGHTSOURCE.md) | 포인트 클라우드를 음영처리하는 데 사용할 조명을 설정합니다. | 도면 | 0(주 조명과 보조 조명) |
| [`POINTCLOUDLOCK`](POINTCLOUDLOCK.md) | 새 포인트 클라우드를 잠긴 상태로 부착할지 여부를 설정합니다. | 도면 | 0(잠금 해제) |
| [`POINTCLOUDLOD`](POINTCLOUDLOD.md) | 포인트 클라우드의 상세 수준을 10분의 1 단위로 설정합니다. | 도면 | 10(최대 상세도) |
| [`POINTCLOUDPOINTMAX`](POINTCLOUDPOINTMAX.md) | 포인트 클라우드 하나에 표시할 점의 최대 개수를 설정합니다. | 도면 | 10000000 |
| [`POINTCLOUDPOINTMAXLEGACY`](POINTCLOUDPOINTMAXLEGACY.md) | 이전 포인트 클라우드 형식의 점 제한에 대한 포인트 클라우드 설정입니다. | 도면 | 1500000 |
| [`POINTCLOUDPOINTSIZE`](POINTCLOUDPOINTSIZE.md) | 포인트 클라우드에 있는 각 점의 크기를 픽셀 단위로 설정합니다. | 도면 | 2 |
| [`POINTCLOUDRTDENSITY`](POINTCLOUDRTDENSITY.md) | 줌, 초점이동 또는 궤도 회전하는 동안 표시할 점의 백분율을 설정합니다. | 도면 | 5 |
| [`POINTCLOUDSHADING`](POINTCLOUDSHADING.md) | 포인트 클라우드 음영처리 설정입니다. | 도면 | 0(꺼짐) |
| [`POINTCLOUDVISRETAIN`](POINTCLOUDVISRETAIN.md) | 스캔과 영역의 가시성을 유지하는 포인트 클라우드 설정입니다. | 도면 | 1(켜짐) |
| [`POLARANG`](POLARANG.md) | 극좌표 추적의 각도 증분을 도 단위로 설정합니다. | 프로그램 설정 | 45 |
| [`POLYSIDES`](POLYSIDES.md) | POLYGON이 시작할 때 사용하는 변의 수를 설정합니다. | 저장 안 함 | 6 |
| [`PREVIEWFILTER`](PREVIEWFILTER.md) | 롤오버 강조 표시에서 제외할 객체의 종류를 설정합니다. | 프로그램 설정 | 7 |
| [`PROJMODE`](PROJMODE.md) | TRIM과 EXTEND가 작업하는 평면을 설정합니다. | 프로그램 설정 | 1 |
| [`PSLTSCALE`](PSLTSCALE.md) | 배치 뷰포트의 선종류가 모든 뷰포트 축척에서 시트 위의 대시 크기를 똑같이 유지할지 설정합니다. | 도면 | 1(켜짐) |

### Q

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`QPLOCATION`](QPLOCATION.md) | 빠른 특성 패널이 나타나는 위치를 설정합니다. | 프로그램 설정 | 0(커서를 따라감) |
| [`QPMODE`](QPMODE.md) | 선택한 객체에 대한 빠른 특성 패널을 켜거나 끕니다. | 프로그램 설정 | 0(꺼짐) |
| [`QTEXTMODE`](QTEXTMODE.md) | 문자를 단순한 상자로 표시하는 도면 설정입니다. | 도면 | 0(꺼짐) |
| [`QUAD`](QUAD.md) | 쿼드 커서 메뉴를 켜거나 끕니다. | 프로그램 설정 | 0(꺼짐) |
| [`QUADCOMMANDLAUNCH`](QUADCOMMANDLAUNCH.md) | 객체 위에서 마우스 오른쪽 버튼을 클릭하면 해당 객체의 기본 명령을 바로 실행할지 설정합니다. | 프로그램 설정 | 0(꺼짐) |
| [`QUADWIDTH`](QUADWIDTH.md) | 펼친 쿼드 커서 메뉴의 열 수를 설정합니다. | 프로그램 설정 | 6 |

### R

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`REBUILD2DCV`](REBUILD2DCV.md) | CVREBUILD가 스플라인을 재구성할 때 제시하는 조정 정점 수를 설정합니다. | 프로그램 설정 | 6 |
| [`REBUILD2DDEGREE`](REBUILD2DDEGREE.md) | CVREBUILD가 스플라인을 재구성할 때 제시하는 차수를 설정합니다. | 프로그램 설정 | 3 |
| [`REBUILD2DOPTION`](REBUILD2DOPTION.md) | CVREBUILD가 재구성하는 원래 스플라인을 삭제할지 설정합니다. | 프로그램 설정 | 1 |
| [`REFEDITNAME`](REFEDITNAME.md) | 내부 편집 중인 블록 또는 참조의 이름을 표시합니다. | 저장 안 함 | ""(비어 있음) |
| [`REGENMODE`](REGENMODE.md) | 도면의 자동 재생성에 대한 도면 설정입니다. | 도면 | 1(켜짐) |
| [`REVCLOUDAPPROXARCLEN`](REVCLOUDAPPROXARCLEN.md) | 새 구름형 수정 기호의 대략적인 호 길이를 설정합니다. | 도면 | 0(뷰에 따름) |
| [`REVCLOUDARCVARIANCE`](REVCLOUDARCVARIANCE.md) | 구름형 수정 기호를 이루는 호의 길이를 서로 다르게 할지 설정합니다. | 프로그램 설정 | ON (1) |
| [`REVCLOUDCREATEMODE`](REVCLOUDCREATEMODE.md) | REVCLOUD에서 새 구름형 수정 기호를 시작할 때의 모양을 설정합니다. | 프로그램 설정 | 1(직사각형) |
| [`REVCLOUDGRIPS`](REVCLOUDGRIPS.md) | 선택한 구름형 수정 기호에 표시할 그립을 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`REVCLOUDLAYER`](REVCLOUDLAYER.md) | 새 구름형 수정 기호를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |

### S

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`SAVEFILEPATH`](SAVEFILEPATH.md) | 자동 저장 사본을 기록할 폴더를 설정합니다. | 프로그램 설정 | ""(비어 있음: 프로그램 설정 폴더 안의 자동 저장 폴더) |
| [`SAVETIME`](SAVETIME.md) | 자동 저장 간격을 분 단위로 설정합니다. 0이면 자동 저장이 꺼집니다. | 프로그램 설정 | 10(분) |
| [`SCALEPICKMODE`](SCALEPICKMODE.md) | SCALE이 축척 비율 프롬프트에서 지정한 점을 읽는 방식을 설정합니다. | 프로그램 설정 | 0 |
| [`SDI`](SDI.md) | 한 번에 도면을 하나만 열 수 있는지, 여러 개 열 수 있는지를 제어합니다. | 저장 안 함 | 0(꺼짐) |
| [`SELECTIONANNODISPLAY`](SELECTIONANNODISPLAY.md) | 선택한 주석 객체의 다른 축척 표현을 표시할지 설정합니다. | 프로그램 설정 | 1 |
| [`SELECTIONAREA`](SELECTIONAREA.md) | 선택 윈도우를 반투명 색상으로 채울지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`SELECTIONAREAOPACITY`](SELECTIONAREAOPACITY.md) | 선택 윈도우 채우기의 진하기를 설정합니다. | 프로그램 설정 | 12(퍼센트) |
| [`SELECTIONCYCLING`](SELECTIONCYCLING.md) | 커서 아래의 객체와 정점을 차례로 이동하는 기능과, 그중에서 선택하는 목록을 제어합니다. | 프로그램 설정 | 0(꺼짐) |
| [`SELECTIONEFFECT`](SELECTIONEFFECT.md) | 선택한 객체를 강조 표시하는 방식을 설정합니다. | 프로그램 설정 | 1(켜짐) |
| [`SELECTIONEFFECTCOLOR`](SELECTIONEFFECTCOLOR.md) | 선택한 객체의 강조 표시 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`SELECTIONPREVIEW`](SELECTIONPREVIEW.md) | 커서가 객체 위를 지나갈 때 언제 객체를 강조 표시할지 제어합니다. | 프로그램 설정 | 3(둘 다) |
| [`SELECTIONPREVIEWLIMIT`](SELECTIONPREVIEWLIMIT.md) | 선택 윈도우가 열려 있는 동안 강조 표시할 최대 객체 수를 설정합니다. | 프로그램 설정 | 20000 |
| [`SELECTSIMILARMODE`](SELECTSIMILARMODE.md) | SELECTSIMILAR에서 객체 유형 외에 일치해야 하는 특성을 설정합니다. | 프로그램 설정 | 130(레이어와 이름) |
| [`SETBYLAYERMODE`](SETBYLAYERMODE.md) | SETBYLAYER가 ByLayer로 재설정하는 특성을 설정합니다. | 저장 안 함 | 255(모두) |
| [`SHADEDGE`](SHADEDGE.md) | 면과 모서리의 음영처리 방식을 저장합니다. 파일 교환을 위해 유지됩니다. | 도면 | 3 |
| [`SHADEMODE`](SHADEMODE.md) | 현재 뷰의 비주얼 스타일을 설정합니다. | 저장 안 함 | — |
| [`SHORTCUTMENU`](SHORTCUTMENU.md) | 도면 영역에서 마우스 오른쪽 버튼을 클릭할 때의 동작을 제어합니다. | 프로그램 설정 | 11(바로가기 메뉴) |
| [`SHORTCUTMENUDURATION`](SHORTCUTMENUDURATION.md) | 시간에 민감한 오른쪽 클릭에서 바로가기 메뉴를 열기 위해 마우스 오른쪽 버튼을 누르고 있어야 하는 시간을 설정합니다. | 프로그램 설정 | 250(밀리초) |
| [`SHOWHIST`](SHOWHIST.md) | 3D 솔리드의 이력에 저장된 원래 형상을 표시할지 여부를 제어합니다. | 도면 | 1(솔리드별) |
| [`SKETCHINC`](SKETCHINC.md) | SKETCH의 기록 간격, 즉 기록되는 점 사이의 최소 거리를 설정합니다. | 도면 | 0.1 |
| [`SKPOLY`](SKPOLY.md) | SKETCH가 만드는 객체의 종류를 설정합니다. | 도면 | 0(선) |
| [`SKTOLERANCE`](SKTOLERANCE.md) | 스케치한 스플라인이 스케치한 점을 얼마나 가깝게 따르는지 설정합니다. | 도면 | 0.5 |
| [`SMOOTHMESHCONVERT`](SMOOTHMESHCONVERT.md) | 솔리드나 서피스로 변환한 메시를 부드럽게 할지 각진 면으로 할지, 그리고 평평한 면을 병합할지 설정합니다. | 저장 안 함 | 0 |
| [`SMOOTHMESHMAXLEV`](SMOOTHMESHMAXLEV.md) | MESHSMOOTHMORE로 올릴 수 있는 가장 높은 부드럽기 수준을 설정합니다. | 저장 안 함 | 4 |
| [`SNAPANG`](SNAPANG.md) | 현재 UCS에서 스냅, 그리드, 십자선, 직교 모드 방향의 회전 각도를 설정합니다. | 프로그램 설정 | 0(도) |
| [`SNAPISOPAIR`](SNAPISOPAIR.md) | 현재 등각투영 평면을 설정합니다. | 프로그램 설정 | 0 |
| [`SNAPMODE`](SNAPMODE.md) | 스냅 모드를 켜거나 끕니다. | 도면(뷰포트별) | 0(꺼짐) |
| [`SNAPTYPE`](SNAPTYPE.md) | 스냅 스타일을 직사각형 또는 등각투영으로 설정합니다. | 프로그램 설정 | 0 |
| [`SNAPUNIT`](SNAPUNIT.md) | 현재 뷰포트에서 스냅 모드의 X 간격과 Y 간격을 설정합니다. | 도면 | 10,10 |
| [`SOLIDHIST`](SOLIDHIST.md) | 새 3D 솔리드가 만들어질 때 사용된 형상의 이력을 유지할지 여부를 제어합니다. | 도면 | 0(꺼짐) |
| [`SORTENTS`](SORTENTS.md) | 객체의 그리기 순서를 따르는 작업을 저장합니다. 파일 교환을 위해 유지됩니다. | 도면 | 127 |
| [`SPLFRAME`](SPLFRAME.md) | 스플라인 맞춤 3D 폴리라인의 조정 프레임을 그릴지 여부를 제어합니다. | 도면 | 0(꺼짐) |
| [`SPLINESEGS`](SPLINESEGS.md) | 스플라인 맞춤 폴리라인의 각 구간을 몇 개의 세그먼트로 그릴지 설정합니다. | 도면 | 8 |
| [`SPLINETYPE`](SPLINETYPE.md) | 스플라인 맞춤 폴리라인의 스플라인 종류를 저장합니다. 파일 교환을 위해 유지됩니다. | 도면 | 6 |
| [`SSFOUND`](SSFOUND.md) | 마지막으로 연 도면에 대해 찾은 시트 세트의 경로를 표시합니다. | 저장 안 함 | ""(비어 있음) |
| [`SSLOCATE`](SSLOCATE.md) | 도면을 열 때 그 도면의 시트 세트를 찾아서 열지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`SSMAUTOOPEN`](SSMAUTOOPEN.md) | 시트 세트에 속한 도면을 열 때 시트 세트 관리자를 열지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`SSMPOLLTIME`](SSMPOLLTIME.md) | 시트 세트 관리자에 있는 시트의 상태를 다시 확인하는 주기를 초 단위로 설정합니다. | 프로그램 설정 | 60(초) |
| [`SSMSHEETSTATUS`](SSMSHEETSTATUS.md) | 도면이 없거나 이미 열려 있는 경우 등 시트의 상태를 시트 세트 관리자가 확인하는 방식을 제어합니다. | 프로그램 설정 | 2(주기적으로 확인) |
| [`SSMSTATE`](SSMSTATE.md) | 시트 세트 관리자가 열려 있는지 여부를 표시합니다. | 저장 안 함 | 0(닫힘) |
| [`STATUSBAR`](STATUSBAR.md) | 상태 막대를 표시하거나 숨깁니다. | 프로그램 설정 | 1(표시) |
| [`SURFACEASSOCIATIVITY`](SURFACEASSOCIATIVITY.md) | 새 서피스를 만들 때 사용한 객체와 서피스의 연결을 유지할지 여부를 제어합니다. | 프로그램 설정 | 1(켜짐) |
| [`SURFACEAUTOTRIM`](SURFACEAUTOTRIM.md) | PROJECTGEOMETRY가 서피스에 투영한 곡선으로 그 서피스를 자를지 설정합니다. | 저장 안 함 | 0 |
| [`SURFACEMODELINGMODE`](SURFACEMODELINGMODE.md) | 새 서피스를 절차적 서피스로 만들지 NURBS 서피스로 만들지 설정합니다. | 저장 안 함 | 0 |
| [`SURFTAB1`](SURFTAB1.md) | REVSURF, RULESURF, TABSURF, EDGESURF로 만드는 메시의 M 방향 분할 수를 설정합니다. | 도면 | 6 |
| [`SURFTAB2`](SURFTAB2.md) | REVSURF와 EDGESURF로 만드는 메시의 N 방향 분할 수를 설정합니다. | 도면 | 6 |
| [`SURFTYPE`](SURFTYPE.md) | PEDIT의 Smooth surface(표면 부드럽게)가 다각형 메시에 적용하는 부드럽게 하기의 종류를 설정합니다. | 도면 | 6(3차 B-스플라인) |
| [`SURFU`](SURFU.md) | PEDIT가 다각형 메시를 부드럽게 할 때 M 방향의 표면 밀도를 설정합니다. | 도면 | 6 |
| [`SURFV`](SURFV.md) | PEDIT가 다각형 메시를 부드럽게 할 때 N 방향의 표면 밀도를 설정합니다. | 도면 | 6 |

### T

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`TABLELAYER`](TABLELAYER.md) | 새 표를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |
| [`TEXTFILL`](TEXTFILL.md) | TrueType 문자를 채워서 그릴지 윤곽선으로 그릴지를 제어합니다. | 프로그램 설정 | 1(채움) |
| [`TEXTLAYER`](TEXTLAYER.md) | 새 문자와 여러 줄 문자를 배치할 레이어를 설정합니다. | 도면 | ""(비어 있음: 현재 레이어) |
| [`TEXTQLTY`](TEXTQLTY.md) | TrueType 문자 윤곽선의 부드럽기를 저장합니다. 파일 교환을 위해 유지됩니다. | 도면 | 50 |
| [`TEXTSIZE`](TEXTSIZE.md) | 높이가 고정되지 않은 문자 스타일로 그리는 새 문자의 기본 높이를 설정합니다. | 도면 | 2.5 |
| [`TEXTSTYLE`](TEXTSTYLE.md) | 현재 문자 스타일의 이름을 표시합니다. | 도면 | Standard |
| [`THICKNESS`](THICKNESS.md) | 새 객체의 기본 3D 두께를 저장합니다. | 도면 | 0 |
| [`TILEMODE`](TILEMODE.md) | 모델 공간과 도면 공간 배치를 전환합니다. | 도면 | 1(모델) |
| [`TRACEWID`](TRACEWID.md) | TRACE로 그리는 띠의 기본 폭을 저장합니다. | 도면 | 0.05 |
| [`TRIMEXTENDMODE`](TRIMEXTENDMODE.md) | TRIM과 EXTEND를 빠른 작업 모드로 시작할지 표준 모드로 시작할지 설정합니다. | 프로그램 설정 | 1(빠른 작업) |
| [`TRIMMODE`](TRIMMODE.md) | FILLET과 CHAMFER가 연결하는 객체를 자를지 설정합니다. | 저장 안 함 | 1 |
| [`TXT2MTXTCOMBINEMTEXT`](TXT2MTXTCOMBINEMTEXT.md) | TXT2MTXT가 선택한 문자를 하나의 여러 줄 문자 객체로 결합할지 설정합니다. | 프로그램 설정 | 1(결합) |
| [`TXT2MTXTLINESPACING`](TXT2MTXTLINESPACING.md) | TXT2MTXT가 결합한 문자에 균일한 줄 간격을 적용할지 설정합니다. | 프로그램 설정 | 1(균일) |
| [`TXT2MTXTTEXTORDER`](TXT2MTXTTEXTORDER.md) | TXT2MTXT가 선택한 문자를 결합하는 순서를 설정합니다. | 프로그램 설정 | 0(위에서 아래로) |
| [`TXT2MTXTWORDWRAP`](TXT2MTXTWORDWRAP.md) | TXT2MTXT가 결합한 줄을 자동 줄바꿈되는 하나의 단락으로 이을지 설정합니다. | 프로그램 설정 | 1(켜짐) |

### U

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`UCSDETECT`](UCSDETECT.md) | 동적 UCS를 켜거나 끕니다. | 프로그램 설정 | 1(켜짐) |
| [`UCSFOLLOW`](UCSFOLLOW.md) | UCS가 바뀔 때 뷰를 그 UCS의 평면 뷰로 전환할지 설정합니다. | 도면 | 0(꺼짐) |
| [`UCSORTHO`](UCSORTHO.md) | 직교 뷰 사전 설정을 선택할 때 해당하는 직교 UCS도 함께 설정할지 정합니다. | 프로그램 설정 | 1(켜짐) |
| [`UCSVIEW`](UCSVIEW.md) | 저장하는 명명된 뷰에 현재 UCS를 함께 보관할지 설정합니다. | 프로그램 설정 | 1(켜짐) |
| [`UNITMODE`](UNITMODE.md) | 피트, 인치, 분수를 입력하는 형식 그대로 표시할지 설정합니다. | 도면 | 0 |
| [`UOSNAP`](UOSNAP.md) | PDF, DWF, DGN 언더레이 안의 형상에 대한 객체 스냅을 한꺼번에 켜거나 끕니다. | 저장 안 함 | 1(켜짐) |
| [`UOSNAP0`](UOSNAP0.md) | 언더레이 형상에 대한 객체 스냅을 끕니다. UOSNAP을 0으로 설정합니다. | 저장 안 함 | 해당 없음 |
| [`UOSNAP1`](UOSNAP1.md) | 언더레이 형상에 대한 객체 스냅을 켭니다. UOSNAP을 1로 설정합니다. | 저장 안 함 | 해당 없음 |
| [`USERI`](USERI.md) | 사용자가 정한 정수를 USERI1~USERI5의 다섯 개 레지스터에 저장합니다. | 도면 | 0 |
| [`USERI1`](USERI1.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 정수입니다. | 도면 | 0 |
| [`USERI2`](USERI2.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 정수입니다. | 도면 | 0 |
| [`USERI3`](USERI3.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 정수입니다. | 도면 | 0 |
| [`USERI4`](USERI4.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 정수입니다. | 도면 | 0 |
| [`USERI5`](USERI5.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 정수입니다. | 도면 | 0 |
| [`USERR`](USERR.md) | 사용자가 정한 실수를 USERR1~USERR5의 다섯 개 레지스터에 저장합니다. | 도면 | 0 |
| [`USERR1`](USERR1.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 실수입니다. | 도면 | 0 |
| [`USERR2`](USERR2.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 실수입니다. | 도면 | 0 |
| [`USERR3`](USERR3.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 실수입니다. | 도면 | 0 |
| [`USERR4`](USERR4.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 실수입니다. | 도면 | 0 |
| [`USERR5`](USERR5.md) | 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 도면에 보관하는 실수입니다. | 도면 | 0 |
| [`USERS1`](USERS1.md) | 도면이 열려 있는 동안 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 보관하는 텍스트입니다. | 저장 안 함 | ""(비어 있음) |
| [`USERS2`](USERS2.md) | 도면이 열려 있는 동안 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 보관하는 텍스트입니다. | 저장 안 함 | ""(비어 있음) |
| [`USERS3`](USERS3.md) | 도면이 열려 있는 동안 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 보관하는 텍스트입니다. | 저장 안 함 | ""(비어 있음) |
| [`USERS4`](USERS4.md) | 도면이 열려 있는 동안 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 보관하는 텍스트입니다. | 저장 안 함 | ""(비어 있음) |
| [`USERS5`](USERS5.md) | 도면이 열려 있는 동안 사용자가 자유롭게 쓸 수 있도록(스크립트, 매크로, 애드온) 보관하는 텍스트입니다. | 저장 안 함 | ""(비어 있음) |
| [`USRTIMER`](USRTIMER.md) | 사용자 경과 시간 타이머를 켜거나 끕니다. | 도면 | 1(켜짐) |

### V

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`VIEWPORTLAYER`](VIEWPORTLAYER.md) | 새 배치 뷰포트를 배치할 레이어를 설정합니다. | 도면 | "."(현재 레이어 사용) |
| [`VISRETAIN`](VISRETAIN.md) | 외부 참조 레이어에 적용한 변경을 다시 로드한 뒤에도 유지할지 설정합니다. | 도면 | 1(켜짐) |
| [`VPCONTROL`](VPCONTROL.md) | 도면 구석의 뷰포트 컨트롤을 표시하거나 숨깁니다. | 프로그램 설정 | 1(표시) |
| [`VPHIGHLIGHT`](VPHIGHLIGHT.md) | 커서 아래에 있는 모델 뷰포트 둘레의 윤곽선을 켜거나 끕니다. | 프로그램 설정 | 1(켜짐) |
| [`VPHIGHLIGHTOPACITY`](VPHIGHLIGHTOPACITY.md) | 모델 뷰포트에 표시되는 마우스 오버 윤곽선의 진하기를 퍼센트로 설정합니다. | 프로그램 설정 | 50 |
| [`VSCURRENT`](VSCURRENT.md) | 현재 뷰의 비주얼 스타일을 설정합니다. | 도면 | Wireframe 2D |
| [`VSEDGECOLOR`](VSEDGECOLOR.md) | 모서리를 표시하는 음영처리 비주얼 스타일의 모서리 색상을 설정합니다. | 프로그램 설정 | BLACK |
| [`VSEDGESMOOTH`](VSEDGESMOOTH.md) | 모서리를 표시하는 음영처리 비주얼 스타일에서 메시 모서리를 숨기는 기준이 되는 주름 각도를 설정합니다. 이 각도보다 작으면 모서리를 그리지 않습니다. | 프로그램 설정 | 1 |
| [`VSOCCLUDEDEDGES`](VSOCCLUDEDEDGES.md) | 숨은선(Hidden) 비주얼 스타일에서 면에 가려진 3D 솔리드의 모서리를 파선으로 표시합니다. | 프로그램 설정 | 0 |

### W

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`WINDOWAREACOLOR`](WINDOWAREACOLOR.md) | 윈도우 선택 영역(왼쪽에서 오른쪽으로 끌기)의 채우기 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`WINDOWSAREACOLOR`](WINDOWSAREACOLOR.md) | 윈도우 선택 영역(왼쪽에서 오른쪽으로 끌기)의 채우기 색상을 설정합니다. | 프로그램 설정 | 0(테마 색상) |
| [`WIPEOUTFRAME`](WIPEOUTFRAME.md) | 가리기(WIPEOUT)의 프레임을 표시하고 플롯할지 설정합니다. | 도면 | 1(표시하고 플롯함) |
| [`WORLDVIEW`](WORLDVIEW.md) | 3D 뷰 입력을 표준 좌표계를 기준으로 할지 현재 UCS를 기준으로 할지 설정합니다. | 도면 | 1(표준) |

### X

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`XCLIPFRAME`](XCLIPFRAME.md) | 잘린 블록과 외부 참조의 자르기 경계를 표시하고 플롯할지 설정합니다. | 도면 | 2(표시하고 플롯하지 않음) |
| [`XDWGFADECTL`](XDWGFADECTL.md) | 외부 참조를 배경 쪽으로 흐리게 하는 페이드 정도를 퍼센트로 설정합니다. | 프로그램 설정 | 70 |
| [`XEDIT`](XEDIT.md) | 이 도면을 외부 참조로 사용할 때 다른 도면에서 내부 편집할 수 있게 할지 설정합니다. | 도면 | 1(켜짐) |
| [`XFADECTL`](XFADECTL.md) | 편집 중인 참조 밖에 있는 객체의 페이드 정도를 퍼센트로 설정합니다. | 프로그램 설정 | 70 |
| [`XNOTIFYTIME`](XNOTIFYTIME.md) | 부착된 도면 참조가 디스크에서 변경되었는지 확인하는 간격을 분 단위로 설정합니다. | 프로그램 설정 | 5 |
| [`XREFLAYER`](XREFLAYER.md) | 새 외부 참조를 배치할 레이어를 설정합니다. | 도면 | .(현재 레이어) |
| [`XREFNOTIFY`](XREFNOTIFY.md) | 부착된 도면 참조가 디스크에서 변경되었을 때 알릴지 설정합니다. | 프로그램 설정 | 2(변경된 참조 알림) |
| [`XREFOVERRIDE`](XREFOVERRIDE.md) | 부착된 도면 참조의 객체를 해당 레이어의 특성으로 그릴지 설정합니다. | 도면 | 0(자체 특성) |

### Z

| 변수 | 설명 | 저장 위치 | 기본값 |
|---|---|---|---|
| [`ZOOMFACTOR`](ZOOMFACTOR.md) | 마우스 휠을 한 단계 돌릴 때 줌되는 정도를 설정합니다. | 프로그램 설정 | 60 |
| [`ZOOMWHEEL`](ZOOMWHEEL.md) | 마우스 휠로 줌하는 방향을 설정합니다. | 프로그램 설정 | 0(보통) |
