# 사용자 인터페이스

![기본 창](../../../wiki/images/screens/main-window.png)

창의 구성은 데스크톱 프로그램과 웹 앱이 같습니다.

| 구성 요소 | 위치 | 용도 |
|---|---|---|
| 응용프로그램 메뉴 | 왼쪽 위 버튼 | 새로 만들기, 열기, 저장, 내보내기, 최근 도면, 플롯, 닫기. |
| 신속 접근 도구막대 | 응용프로그램 메뉴 옆 | 늘 쓰는 명령과 현재 레이어, 창 전환. |
| 리본 | 제목 표시줄 아래 | 탭과 패널로 정리된 모든 도구. |
| 도면 탭 | 도면 위 | 열린 도면마다 탭 하나. Ctrl+Tab과 Ctrl+Shift+Tab으로 탭 사이를 이동합니다. |
| 도면 영역 | 가운데 | 도면, 커서, ViewCube, UCS 아이콘. |
| 배치 탭 | 도면 아래 | **Model**(모델) 탭과 시트 배치마다 탭 하나. |
| 명령행 | 아래쪽 | 명령을 입력하고, 프롬프트를 읽고, 옵션을 선택합니다. |
| 상태 막대 | 맨 아래 | 좌표와 제도 보조 기능(스냅, 직교 모드, 추적 등). |
| 팔레트 | 옆쪽에 고정 또는 유동 | 특성, 레이어, 블록, 외부 참조, 빠른 계산기 등. |

## 리본

리본은 도구를 탭으로 묶습니다. [리본 레퍼런스](Ribbon-Reference.md)에 모든 패널이 그림과 함께 나와 있습니다. 각 탭은 패널로 나뉩니다. 버튼의 작은 화살표를 누르면 관련 도구 목록이 열리고, 목록에서 마지막으로 사용한 도구가 그 버튼이 됩니다.

| 탭 | 패널 |
|---|---|
| **Draw**(그리기) | Draw(그리기) · Modify(수정) · Annotation(주석) · Layers(레이어) · Block(블록) · Properties(특성) · Groups(그룹) · Clipboard(클립보드) · Measurement(측정) |
| **Parametric**(파라메트릭) | Geometric(기하 구속) · Dimensional(치수 구속) · Manage(관리) |
| **Model**(모델) | Create(작성) · Boolean(부울) · Edges(모서리) |
| **Insert**(삽입) | Block(블록) · Block Definition(블록 정의) · Reference(참조) · Import(가져오기) · Data(데이터) · Linking & Extraction(연결 및 추출) · Content(콘텐츠) |
| **Annotate**(주석) | Text(문자) · Dimensions(치수) · Centerlines(중심선) · Leaders(지시선) · Tables(표) · Markup(마크업) · Annotation Scaling(주석 축척) |
| **View**(보기) | Viewport Tools(뷰포트 도구) · Navigate(탐색) · Model Viewports(모델 뷰포트) · Preset(사전 설정) · Palettes(팔레트) · Interface(인터페이스) · Plot(플롯) |
| **Manage**(관리) | Customization(사용자화) · Cleanup(정리) · Application(응용프로그램) |
| **Layout**(배치) | Viewport(뷰포트) · Plot(플롯)(시트 배치가 활성화되어 있을 때 표시) |

필요할 때만 나타나는 탭도 있습니다. **Block Editor**(블록 편집기)는 블록을 편집하는 동안, **Table Cell**(표 셀)은 표 셀이 선택되어 있는 동안 나타납니다.

**툴팁.** 리본이나 신속 접근 도구막대의 버튼 위에 포인터를 올려 두면 버튼 이름, 기능에 대한 한 줄 설명, 실행되는 명령이 표시됩니다. 자주 쓰는 솔리드 도구와 수정 도구(스윕, 로프트, 슬라이스, 자르기, 모깎기 등)의 툴팁에서는 명령의 짧은 미리보기도 재생됩니다. **Options › Display › Animated Previews in Command Tooltips**(옵션 › 화면표시 › 명령 툴팁에 애니메이션 미리보기 표시)에서 미리보기를 끌 수 있습니다.

**키보드로 사용하기.** **Alt** 키를 눌렀다가 놓으면 모든 탭과 신속 접근 도구막대 버튼에 키 팁이 표시됩니다. 탭의 글자를 입력하면 그 탭이 열리고, 이어서 버튼의 글자를 입력하면 그 버튼이 실행됩니다. **Esc** 키를 누르면 한 단계 뒤로 갑니다.

**검색.** 검색 상자는 리본, 메뉴, 신속 접근 도구막대에 있는 명령을 이름으로 찾아 해당 버튼을 누른 것처럼 실행합니다.

리본을 숨기려면 `RIBBONCLOSE`를 사용하고, 다시 표시하려면 `RIBBON`을 사용합니다. `CLEANSCREEN`(**Ctrl+0**)은 리본과 팔레트를 함께 숨깁니다.

## 명령행

프로그램의 모든 기능은 명령이며, 모든 명령은 입력하여 실행할 수 있습니다. 명령행은 다음과 같은 일을 합니다.

- 입력하는 동안 일치하는 명령과 시스템 변수를 한 줄 설명과 함께 **제안합니다**. 화살표 키로 목록을 이동하고, Enter 키를 누르면 강조 표시된 항목이, 클릭하면 포인터 아래의 항목이 실행됩니다. `DYNPROMPT`가 켜져 있으면 목록이 십자선 옆에 열리며, 거기에서도 클릭할 수 있습니다. 이름을 입력하여 실행할 수 있는 명령은 모두 목록에 있습니다. 다른 명령이나 버튼이 내부에서 사용하는 단계는 목록에 없으며, 그런 단계의 이름을 입력하면 명령행에 "Unknown command"(알 수 없는 명령)가 표시됩니다.
- **별칭을 받습니다**: `LINE`은 `L`, `CIRCLE`은 `C`, `TRIM`은 `TR` 등으로 입력할 수 있습니다. [명령어 레퍼런스](../commands/README.md)와 [사용자화](Customization.md#명령-별칭)를 참고하십시오.
- `[Polyline/Radius]`처럼 대괄호 안에 **옵션을 표시합니다**. 옵션의 대문자를 입력하거나 옵션을 클릭합니다.
- 빈 프롬프트에서 Enter 키나 Space 키를 누르면 **마지막 명령을 반복합니다**.
- 입력한 내용을 **기억합니다**. 위쪽 및 아래쪽 화살표 키로 이전 입력을 차례로 볼 수 있습니다. **F2** 키를 누르면 전체 명령 기록이 열립니다.

**Ctrl+9**를 누르면 명령행이 숨겨지거나 표시됩니다.

**마지막 줄들을 계속 표시하기.** 명령행 위의 줄들은 몇 초 뒤에 서서히 사라집니다. 계속 표시하려면 옵션에서 **History fade time**(기록 페이드 시간)을 0으로 설정하고 **Prompt lines**(프롬프트 줄)을 원하는 줄 수로 설정합니다(또는 `COMMANDLINEFADETIME`을 0으로, `CLIPROMPTLINES`를 3으로 설정합니다).

**줄 안에 공백 넣기.** Space 키는 Enter 키처럼 입력을 확정합니다. 줄 안에 공백을 그대로 두려면(명령과 응답을 한 줄에 쓰거나 문자를 입력할 때) 줄을 `>`로 시작하거나 명령행 옆의 **>** 버튼을 켭니다.

실행 중인 명령을 취소하려면 **Esc** 키를 누릅니다. 점을 연속해서 받는 명령은 Enter 키나 Space 키로 끝냅니다.

## 상태 막대

상태 막대에는 커서 좌표와 제도 보조 기능 버튼이 표시됩니다. 버튼을 클릭하면 해당 기능이 켜지거나 꺼지고, 마우스 오른쪽 버튼으로 클릭하면 설정이 열립니다. 막대 오른쪽 끝의 메뉴에서 표시할 버튼을 고릅니다.

| | 버튼 | 키 |
|---|---|---|
| <img src="../../../../assets/icons/status/ortho.svg" width="20" alt=""> | Ortho Mode(직교 모드) | F8 |
| <img src="../../../../assets/icons/status/polar.svg" width="20" alt=""> | Polar Tracking(극좌표 추적) | F10 |
| <img src="../../../../assets/icons/status/osnap.svg" width="20" alt=""> | Object Snap(객체 스냅) | F3 |
| <img src="../../../../assets/icons/status/otrack.svg" width="20" alt=""> | Object Snap Tracking(객체 스냅 추적) | F11 |
| <img src="../../../../assets/icons/status/dyn.svg" width="20" alt=""> | Dynamic Input(동적 입력) | F12 |
| <img src="../../../../assets/icons/status/ducs.svg" width="20" alt=""> | Dynamic UCS(동적 UCS) | F6 |
| <img src="../../../../assets/icons/status/lwt.svg" width="20" alt=""> | Show Lineweight(선가중치 표시) | |
| <img src="../../../../assets/icons/status/transparency.svg" width="20" alt=""> | Show Transparency(투명도 표시) | |
| <img src="../../../../assets/icons/status/selcycle.svg" width="20" alt=""> | Selection Cycling(선택 순환) | Ctrl+W |
| <img src="../../../../assets/icons/status/filter.svg" width="20" alt=""> | Selection Filtering(선택 필터링) | |
| <img src="../../../../assets/icons/status/quickprops.svg" width="20" alt=""> | Quick Properties(빠른 특성) | |
| <img src="../../../../assets/icons/status/isolate.svg" width="20" alt=""> | Isolate Objects(객체 분리 표시) | |
| <img src="../../../../assets/icons/status/cleanscreen.svg" width="20" alt=""> | Clean Screen(화면 정리) | Ctrl+0 |

상태 막대에는 모델/도면 공간, 주석 축척과 그 옵션, 도면 단위, 시트의 뷰포트 잠금과 축척 동기화, 도면에 위치가 지정되어 있을 때의 지리 좌표, 쿼드 커서 메뉴 스위치도 표시됩니다.

## 팔레트

팔레트는 도면 옆에 계속 열려 있는 패널입니다. 어느 쪽에든 고정하거나 탭으로 겹쳐 놓을 수 있습니다. 고정된 팔레트의 제목 표시줄에서 **Detach palette**(팔레트 분리)를 누르거나 제목 표시줄을 두 번 클릭하면 팔레트가 도면 위에 떠 있게 됩니다. 팔레트를 기본 창의 가장자리 밖으로 끌면 별도의 창이 됩니다(예: 두 번째 모니터에 놓을 때). 그 창을 고정 가장자리 위로 다시 끌면 평소처럼 미리보기가 나타나고 다시 고정됩니다. Windows에서는 이런 창도 다른 창과 똑같이 화면 가장자리에 스냅됩니다. 끄는 동안 Ctrl 키를 누르고 있으면 팔레트가 고정되지 않습니다. 팔레트는 마지막으로 있던 자리에서 열립니다.

팔레트 안을 클릭한 뒤에는 **Tab** 키로 다음 컨트롤(텍스트 필드, 확인란, 버튼 또는 드롭다운 목록)로, **Shift+Tab**으로 이전 컨트롤로 이동합니다. 포커스가 있는 컨트롤에는 테두리가 표시되며, **Space** 키를 누르면 클릭한 것처럼 작동합니다. 특성 팔레트의 텍스트 필드에서 Tab 키를 누르면 다음 텍스트 필드로 이동합니다. 명령이 실행되는 동안에는 팔레트의 컨트롤에 포커스가 있을 때만 Tab 키가 이렇게 작동하고, 그렇지 않으면 다음 동적 입력 필드로 이동합니다.

| 팔레트 | 명령 |
|---|---|
| <img src="../../../../assets/icons/properties.svg" width="20" alt=""> Properties(특성) | `PROPERTIES` (Ctrl+1) |
| <img src="../../../../assets/icons/layers/panel.svg" width="20" alt=""> Layer Manager(레이어 관리자) | `LAYER` |
| <img src="../../../../assets/icons/blocks/insert.svg" width="20" alt=""> Blocks(블록) | `BLOCKSPALETTE` |
| Files(파일) | `FILESPALETTE` |
| <img src="../../../../assets/icons/tool_palettes.svg" width="20" alt=""> Tool Palettes(도구 팔레트) | `TOOLPALETTES` |
| <img src="../../../../assets/icons/xclip.svg" width="20" alt=""> External References(외부 참조) | `EXTERNALREFERENCES` |
| <img src="../../../../assets/icons/quickcalc/quickcalc.svg" width="20" alt=""> QuickCalc(빠른 계산기) | `QUICKCALC` |
| <img src="../../../../assets/icons/sheetset.svg" width="20" alt=""> Sheet Set Manager(시트 세트 관리자) | `SHEETSET` |
| <img src="../../../../assets/icons/layers/laywalk.svg" width="20" alt=""> Layer Walk(레이어 워크) | `LAYWALK` |
| Count(개수) | `COUNTLIST` |
| Point Cloud Manager(포인트 클라우드 관리자) | `POINTCLOUDMANAGER` |
| Command History(명령 기록) | F2 |

## 대화상자

대화상자는 도면 작업을 막지 않습니다. 대화상자가 열려 있는 동안에도 줌하고, 객체를 선택하고, 명령을 입력할 수 있으며, 여러 대화상자를 동시에 열어 둘 수 있습니다. 데스크톱에서는 대화상자마다 별도의 창이 되어 어디로든 옮길 수 있습니다. 웹 앱에서는 대화상자가 페이지 안에 떠 있습니다.

대화상자에서는 **Tab** 키로 다음 컨트롤(텍스트 필드, 확인란, 옵션 버튼, 스위치, 버튼 또는 드롭다운 목록)로, **Shift+Tab**으로 이전 컨트롤로 이동합니다. 그런 다음 **Space** 키를 누르면 클릭한 것처럼 컨트롤이 작동합니다. Tab 키는 작업 중인 대화상자 안에서만 이동하며, 열려 있는 다른 대화상자나 명령행으로 가지 않습니다.

**Enter** 키는 포커스가 있는 컨트롤이 Enter 키를 직접 사용하지 않는 한 확인, 적용, 플롯처럼 강조 표시된 버튼을 누릅니다. 대화상자에 질문이 표시되어 있는 동안에는 Enter 키가 그 질문에 강조 표시된 답을 합니다. 강조 표시된 버튼이 비활성화되어 있을 때와, 서버를 허용할지 또는 다른 프로그램이 변경한 파일을 덮어쓸지처럼 직접 선택해야 하는 대화상자에서는 Enter 키를 눌러도 아무 일도 일어나지 않습니다. **Esc** 키는 대화상자를 닫습니다. 대화상자 안에 질문이나 이름 입력 행 같은 짧은 양식이 표시되어 있는 동안에는 Esc 키가 그 안의 취소 버튼처럼 그 부분만 닫습니다. 대화상자를 닫으려면 Esc 키를 한 번 더 누릅니다. 변경 내용을 버리기 전에 묻는 대화상자는 이때도 똑같이 묻습니다. 첫 번째 Esc 키는 묻고, 두 번째 Esc 키는 변경 내용을 버립니다.

## 마우스 오른쪽 버튼 메뉴와 Quad

도면에서 마우스 오른쪽 버튼을 클릭하면 커서 아래에 있는 것에 맞는 메뉴가 열립니다. 선택한 것이 없으면 반복, 최근 명령, 클립보드 도구가 나오고, 선택한 객체가 있으면 그 객체에 적용할 수 있는 편집 명령이 나옵니다.

**Quad**는 커서 위치에 나타나는 작은 메뉴입니다. 객체 위에 커서를 올리거나 객체를 몇 개 선택하면 Quad에 그 객체에 쓸 수 있는 명령이 표시되며, 가장 많이 쓸 만한 명령이 맨 앞에 나옵니다. **Shift+F12**나 상태 막대 버튼으로 켜고 끕니다.

## 특성과 빠른 특성

**Properties**(특성) 팔레트(Ctrl+1)는 선택한 객체의 특성을 일반, 형상, 문자 등으로 묶어 나열하며, 여기에서 특성을 변경할 수 있습니다. 여러 종류의 객체를 선택했으면 맨 위의 목록에서 종류를 고르거나, 모든 객체에 공통인 특성을 편집합니다.

**Quick Properties**(빠른 특성)은 가장 많이 쓰는 특성이 담긴 작은 패널을 선택한 객체 옆에 표시합니다. 상태 막대에서 켭니다.

## 색상 테마

**Options › Display**(옵션 › 화면표시)나 `COLORTHEME`으로 어두운 테마와 밝은 테마를 전환합니다.
