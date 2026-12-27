# 자동화와 플러그인

반복되는 작업은 프로그램에 맡길 수 있습니다. 일련의 명령을 실행하는 명령 스크립트, 여러 파일을 한꺼번에 처리하는 명령줄 변환, 다른 프로그램과 AI 어시스턴트를 위한 자동화 API, 새 명령과 패널을 추가하는 플러그인이 있습니다.

## 명령 스크립트

스크립트(`.scr`)는 명령행에 입력할 내용을 적은 일반 텍스트 파일입니다. 한 줄이 명령행 한 줄입니다. 명령을 쓰고, 필요하면 그 뒤에 답을 공백으로 구분하여 적습니다. 빈 줄은 Enter 키를 누르는 것과 같습니다. `;` 또는 `#`으로 시작하는 줄은 주석입니다.

```
; draw a frame and save
LINE 0,0 5000,0 5000,4000 0,4000 C
ZOOM E
QSAVE
```

`SCRIPT` (`SCR`)로 실행하거나 명령줄에서 실행합니다:

| 명령줄 | 기능 |
|---|---|
| `OpenCADStudio --script setup.scr drawing.dwg` | 도면을 열고 편집기에서 스크립트를 실행합니다. |
| `OpenCADStudio --batch job.scr` | 창 없이 스크립트를 실행하고 종료합니다. 실패한 줄이 있으면 종료 코드가 1입니다. |
| `OpenCADStudio --each job.scr a.dwg b.dwg c.dwg` | 창 없이 도면마다 차례로 스크립트를 실행합니다. 스크립트가 저장하지 않은 내용은 저장되지 않습니다. |

스크립트에서는 `-`가 붙은 명령(`-LAYER`, `-INSERT`, `-PLOT`)을 사용합니다. 이 명령은 대화상자를 여는 대신 명령행에서 묻습니다.

## 명령줄 변환

데스크톱 프로그램은 창을 표시하지 않고 도면을 변환합니다:

```bash
OpenCADStudio --export input.dwg output.dxf
OpenCADStudio --export input-r12.dxf output.dwg --target-version R14
```

출력 형식은 파일 확장자를 따릅니다. `--target-version`은 DWG 또는 DXF 버전을 설정합니다.

## 자동화 API

다른 프로그램에서도 같은 편집 코어를 제어할 수 있습니다:

| 시작 명령 | 제공되는 기능 |
|---|---|
| `OpenCADStudio --serve` | 창 없이 동작하는(헤드리스) 자동화 서버입니다. 한 줄에 JSON 요청 하나를 받으며, 표준 입출력 또는 로컬 TCP 포트(`--port 4242`)로 통신합니다. |
| `OpenCADStudio --http <port>` | 같은 API를 일반 HTTP 클라이언트에서 쓸 수 있도록 `http://127.0.0.1:<port>`에서 REST 서버로 제공합니다. |
| `OpenCADStudio --mcp` | 실행 중인 편집기에 연결되는 AI 어시스턴트용 Model Context Protocol 서버입니다. |

이를 통해 도면을 열고 저장하고, 모든 객체와 특성을 읽고, 실행 취소 한 단계로 묶어 객체를 만들고 변경하고, 명령을 실행하고, 측정하고, 선택하고, 도면의 그림을 캡처할 수 있습니다. `audit`과 `save_verified`는 저장한 파일을 믿고 쓰기 전에 모든 내용이 유지되었는지 검사합니다.

전체 레퍼런스는 저장소에 있습니다: [자동화 가이드](https://github.com/HakanSeven12/OpenCADStudio/blob/main/docs/automation/README.md)와 [API 명세](https://github.com/HakanSeven12/OpenCADStudio/blob/main/docs/automation/API-SPEC.md).

## 플러그인

플러그인은 명령, 리본 탭, 팔레트, 그립, 객체 유형, 파일 형식을 추가합니다. 플러그인마다 별도의 프로세스에서 실행되므로 플러그인에 문제가 생겨도 프로그램까지 함께 종료되지 않습니다. 플러그인은 데스크톱 프로그램에서만 사용할 수 있고 웹 앱에서는 사용할 수 없습니다.

<img src="../../../../assets/icons/ui/gear.svg" width="20" alt=""> `PLUGINMANAGER`(또는 `PLUGINS`)는 플러그인 관리자를 엽니다:

- **Installed**(설치됨)에는 설치한 플러그인이 나열됩니다. 여기에서 플러그인을 **Enable**(사용), **Disable**(사용 안 함) 또는 **Uninstall**(제거)할 수 있습니다.
- **Available plugins**(사용 가능한 플러그인)에는 커뮤니티에서 게시한 플러그인이 나열됩니다. **Install**(설치)를 누르면 사용 중인 시스템에 맞는 빌드를 다운로드하여 설치합니다.

마켓플레이스 목록은 [`plugins/registry.json`](https://github.com/HakanSeven12/OpenCADStudio/blob/main/plugins/registry.json)에서 관리합니다. 이 목록에 있다고 해서 보안 검토를 거친 것은 아닙니다. 플러그인은 자체 네이티브 코드를 실행하므로 신뢰하는 플러그인만 설치하십시오.

플러그인의 대화상자, 패널 또는 표에 있는 숫자 상자에는 산술식(`=3/2`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. 단위는 플러그인의 레이블에 표시됩니다.

### LISP

함께 제공되는 OpenCAD LISP 플러그인은 열린 도면에서 LISP 루틴(`.lsp` 파일)을 로드하고 실행합니다. 이 플러그인의 명령은 **OpenCAD LISP** 리본 탭에도 있습니다. Windows 설치 프로그램(`.msi`), Linux AppImage, macOS 앱에 포함되어 있습니다. Windows에서는 MSI를 설치하지 않고 [LISP가 포함된 휴대용 사본을 만드는 방법](Installation.md#opencad-lisp가-포함된-windows-휴대용-버전)도 있습니다.

| 명령 | 기능 |
|---|---|
| `APPLOAD` | **Load/Unload Applications**(응용프로그램 로드/언로드)를 엽니다. 현재 도면에 로드할 `.lsp` 파일을 선택하고, 모든 도면에 로드되는 시작 스크립트 목록을 관리합니다. `APPLOAD <path>`는 그 파일을 바로 로드합니다. |
| `LSP <name or path>` | 스크립트 폴더의 스크립트를 이름으로 로드하거나, 임의의 `.lsp` 파일을 경로로 로드합니다. |
| `LSPRUN <expression>` | LISP 표현식 하나를 계산합니다. `(+ 1 2)`처럼 명령행에 입력한 표현식도 계산됩니다. |
| `OCIDE` | OpenCAD LISP IDE를 엽니다. 탭 방식 편집기와 콘솔이 있고, 중단점(F9), 단계 실행(F10, F11), 조사식을 갖춘 디버거가 있습니다. |
| `LSPLIST` | 로드된 루틴이 정의한 명령과 스크립트 폴더에 있는 스크립트를 나열합니다. |
| `LSPRELOAD` | 스크립트 폴더를 다시 로드합니다. |
| `LSPDIR` | 스크립트 폴더의 위치를 표시합니다. |
| `LSPERR` | 마지막 LISP 오류를 표시합니다. |

`(defun c:NAME () ...)`으로 정의한 루틴은 `NAME` 명령이 됩니다. 다른 명령과 똑같이 명령행에 입력하여 실행합니다.

`getreal` 또는 `getint` 프롬프트에서는 답에 산술식(`=2*4`)을 쓸 수 있으며, 다른 숫자 프롬프트와 같은 방식으로 해석됩니다. 단, `getint`에는 여전히 정수를 입력해야 합니다. `initget`으로 설정한 키워드는 입력한 그대로 읽습니다.

프로그램이 시작되면 스크립트 폴더에서 함수를 정의하는 모든 `.lsp` 파일을 로드합니다. 이때 이름이 `_`로 시작하는 파일은 제외합니다. 그런 다음 `autoload` 폴더에 있는 파일을 로드합니다. 스크립트 폴더는 프로그램 설정 폴더 안의 `scripts`이며, `LSPDIR`로 경로를 표시할 수 있습니다.

### Python

함께 제공되는 Python 플러그인은 `ocs` 모듈을 통해 열린 도면에서 Python 코드를 실행합니다. 객체, 레이어, 블록을 읽고 변경할 수 있으며, 모두 다른 플러그인과 같은 검사를 거치는 인터페이스를 사용합니다. `PY_EVAL`은 Python 코드 한 줄을 실행하고 `PY_RUN`은 스크립트 파일을 실행합니다.

`SCRIPTCOMMANDS`는 스크립트가 프로그램 명령을 실행할 수 있는지를 제어합니다.

### 플러그인 작성

플러그인은 버전이 관리되는 플러그인 API(`ocs_plugin_api`)를 대상으로 Rust로 작성합니다. [플러그인 템플릿](https://github.com/HakanSeven12/OpenCADStudio/tree/main/docs/plugin-template)과 [예제 플러그인](https://github.com/HakanSeven12/opencad-example-plugin)에서 시작하고, [플러그인 아키텍처](https://github.com/HakanSeven12/OpenCADStudio/blob/main/docs/plugin-architecture.md)를 읽어 보십시오. 플러그인을 마켓플레이스에 등록하려면 `plugins/registry.json`에 추가하는 풀 리퀘스트를 엽니다.

## 노드 그래프

<img src="../../../../assets/icons/ui/node_graph.svg" width="20" alt=""> 노드 그래프는 명령 대신 서로 연결된 노드로 형상을 만들고 편집합니다. 점, 곡선, 변환, 도면 객체를 나타내는 노드를 선으로 연결하면 입력이 바뀔 때마다 결과가 업데이트됩니다. 도면 옆에 있는 버튼으로 엽니다.

객체 노드의 행은 그 객체의 특성 행과 같으며, 행에 입력한 값도 특성에서와 같이 해석됩니다. 길이에는 단위 이름(`2cm`)을 쓸 수 있고, 각도는 단위 이름(`100g`)을 붙이지 않으면 도면의 각도 단위로 읽으며, 모든 행에 산술식(`=3/2`)을 쓸 수 있습니다. `(2cm, 1.5, 0)`처럼 입력하는 점에는 길이를 씁니다. Formula(수식) 노드는 그래프용 수학 계산입니다. 삼각함수는 라디안을 사용하며 단위 이름은 쓸 수 없습니다.
