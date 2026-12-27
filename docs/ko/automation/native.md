# 네이티브 빌드 자동화 제어 (Driving the native builds)

모든 네이티브 데스크톱 빌드는 에디터 창 외에도 세 가지 자동화 진입점을 제공합니다: [README](README.md)에 설명된 MCP 서버(`OpenCADStudio --mcp`), 스크립트와 CI를 위한 헤드리스 JSON 라인 채널(`OpenCADStudio --serve`), 그리고 단발성 파일 변환기(`OpenCADStudio --export IN OUT`)입니다. 브라우저 빌드 제어는 [web.md](web.md)에 설명되어 있습니다.

## 채널 선택 기준

| 항목 | `--mcp` | `--serve` |
|---|---|---|
| 전송 방식 | MCP (stdio 기반 JSON-RPC), README에 소개된 도구 세트 제공 | `stdin`으로 한 줄에 JSON 요청 하나, `stdout`으로 한 줄에 응답 하나; `--port N` 지정 시 `127.0.0.1:N`에서 수신 |
| 에디터 연결 | 실행 중인 데스크톱 에디터에 연결하거나, 없으면 새로 기동(`ocs_sessions`, `launch_if_none`) | 창 없음; 프로세스가 살아 있는 동안 유지되는 자체 문서 세션 보유 |
| 디스플레이 필요 여부 | 필요함 (단, 아래 `--headless` 사용 시 불필요) | 불필요 |
| 쓰기 가능한 `HOME` / `XDG_CONFIG_HOME` 필요 여부 | 필요함 — 세션 디스크립터가 사용자 설정 디렉터리에 저장되며, 없을 경우 `ocs_sessions`가 `No user configuration directory` 반환 | 불필요 |
| 시작 대화상자 | 에디터 시작 대화상자 표시됨 (아래 참고) | 없음 |
| `capture` | `ocs_capture` | 오프스크린 캡처만 지원(`"renderer":"cpu"`, `aspect_fit`, `layout`); 창 스크린샷 요청 시 `gui_required` 응답 |
| 적합한 용도 | 실제 에디터를 구동하는 AI / MCP 클라이언트 | 배치 작업, CI 파이프라인, 디스플레이 없는 환경의 에이전트 |

## `--mcp --headless`

`OpenCADStudio --mcp --headless`(또는 `OCS_MCP_HEADLESS=1` 환경 변수와 함께 `--mcp`, `--http PORT` 조합도 가능)는 동일한 MCP 서버를 실행하되, 실행 중인 에디터가 없을 때 데스크톱 GUI 대신 창 없는 문서 세션을 시작합니다. 디스플레이, GPU, 시작 대화상자가 전혀 개입하지 않습니다. 세션은 `"headless": true`가 표시된 일반 비공개 디스크립터를 기록하므로 `ocs_sessions`가 일반 에디터처럼 목록에 표시하며 이후 실행되는 MCP 서버들도 이 세션에 연결됩니다.

요청 처리 방식도 데스크톱 에디터와 동일합니다: 긴 오퍼레이션은 `accepted`를 먼저 응답하고 실행되는 동안 `hello`, `state`, `operation` 폴링에 응답하므로 `ocs_sessions`가 세션을 계속 인식하며(중복 세션을 띄우지 않음), 그 사이 들어오는 다른 오퍼레이션에는 `busy`로 응답합니다. 플러그인은 100 ms 주기로 서비스됩니다. 창이 반드시 필요한 도구(`view_focus`, `user_select`, `getpoint`, 창 범위 `ocs_capture`)는 `gui_required`를 반환하지만, 오프스크린 `ocs_capture`(`renderer: "cpu"`)는 정상 동작합니다. 오퍼레이션 내부의 창 또는 클립보드 단계는 건너뛰고 자동화 디렉터리의 `gui.log`에 기록됩니다. `--read-only`를 함께 주면 서버가 시작하는 세션이 읽기 전용이 됩니다. 요청이나 실행 중인 오퍼레이션 없이 30분이 지나면 세션이 자동 종료되므로 종료 전에 도면을 저장하세요.

## `--serve`

요청을 읽기 전에 먼저 준비 완료 배너 한 줄을 출력합니다:

```json
{"ok":true,"ready":true,"version":"2026.38"}
```

`--port N` 모드에서는 연결될 때마다 이 배너가 먼저 전송됩니다. 리스너는 동시에 최대 8개 연결을 수용하며(오퍼레이션 실행은 한 번에 하나씩 직렬 처리), 재연결하더라도 문서 세션은 그대로 유지됩니다.

이 채널에서는 `protocol` 필드 유무로 구분되는 두 가지 요청 스타일을 함께 사용할 수 있습니다:

| 스타일 | 요청 형태 | 지원 오퍼레이션 |
|---|---|---|
| protocol 1 | `{"protocol":1,"request_id":"…","document_id":N,"op":"…"}` — [README](README.md)에 설명된 `ocs_execute` / `ocs_read`와 동일한 요청·응답 구조 | 실행: `new`, `open`, `save`, `save_verified`, `activate`, `select`, `run`, `start`, `input`, `cancel`, `stop`, `action`, `property`, `set_properties`, `embed_image`, `dgn_import`, `entities_set`, `layout_create`, `layout_rename`, `layout_activate`, `layout_delete`, `page_setup_set`, `xref_reload`, `xref_unload`, `xref_detach`, `xref_bind`, `xref_set_path`, `xref_set_type`, `undo`, `redo`, `text_replace`<br>읽기: `state`, `capabilities`, `audit`, `text_audit`, `text_search`, `query`, `entities`, `records`, `record_schema`, `layers`, `layouts`, `xrefs`, `page_setup_get`, `header`, `properties`, `measure`, `history`, `commands`, `events`, `operation` |
| legacy | `protocol` 필드 없는 `{"op":"…"}` | `new`, `open`, `run`, `entities`, `audit`, `query`, `records`, `record_schema`, `capabilities`, `layers`, `layouts`, `xrefs`, `page_setup_get`, `header`, `select`, `save`, `undo`, `redo` |

두 스타일은 입력 대기 중인 명령을 다루는 방식이 다릅니다. 명령이 아직 활성 상태일 때 protocol 1의 `run` 또는 `start`를 보내면 `command_busy`로 거부되므로 `input`으로 이어서 진행하거나 `cancel`로 닫아야 합니다. 반면 legacy `run` 요청은 대기 중인 기존 명령을 종료하고 새 명령을 바로 시작합니다.

### Protocol-1 `save` 저장 대상 규칙

현재 열려 있는 도면 경로로 저장할 때는 도면을 열 때 기록한 파일 지문(fingerprint)을 유지하며 알려진 편집 잠금 충돌을 존중합니다. 동일한 경로를 명시적으로 전달하더라도 이 두 검사는 생략되지 않습니다. 디렉터리 별칭(alias)은 네이티브 경로 매칭 규칙에 따라 비교됩니다.
현재 파일이 심볼릭 링크인 경우, 저장은 심볼릭 링크와 논리적 문서 경로를 보존하면서 해석된 실제 대상 도면 파일을 교체합니다. 상대 참조들은 그 논리적 경로를 기준 경로로 유지합니다. 외부에서 도면 파일이 삭제되었더라도 디렉터리 별칭은 현재 파일 검사를 유지합니다.
물리적 파일 확장자가 다른 별칭 경로는 거부되므로 라이터가 암묵적으로 파일 포맷을 바꿀 수 없습니다. 논리적 별칭은 파일 배치 직전과 GUI 저장 완료 시점에도 캡처된 대상을 가리켜야 합니다.

현재 파일이 아닌 기존 파일 경로로 저장하려 할 때는 네이티브 제어 요청에 `"overwrite":true`가 포함되지 않으면 `destination_exists`로 거부됩니다. 새로 만드는 경로에는 덮어쓰기 승인이 필요하지 않습니다. 따라서 네이티브에서 A를 B로 '다른 이름으로 저장'한 뒤 제어 요청에서 다시 A로 저장하려면 명시적인 덮어쓰기 승인이 필요합니다.
새 파일을 생성해야 한다는 조건은 대기열에 들어간 저장에서도 유지되며 최종 파일을 배치할 때 원자적으로 강제됩니다. 만약 다른 애플리케이션이 먼저 해당 대상 파일을 생성했다면 저장은 실패하고 그 애플리케이션의 파일을 보존합니다. Unix에서는 대상 옆에 하드 링크를 사용하며, 하드 링크를 지원하지 않는 파일 시스템에서는 기존 파일을 덮어쓰는 대신 저장을 거부합니다. MCP `save` 스키마와 REST `/save` 라우트는 아직 `overwrite`를 노출하지 않습니다.

### Legacy `run` 명령 줄

`{"op":"run","cmd":"LINE 0,0 10,10"}`은 명령 이름 뒤의 토큰들을 순서대로 프롬프트에 입력한 뒤 Enter를 누릅니다. 응답 예시는 다음과 같습니다:

```json
{"ok":true,"cmd":"CIRCLE 0,0 5 9","status":"completed","blocked_by":null,"entities":1,"added":1,"unconsumed":["9"]}
```

| 필드 | 의미 |
|---|---|
| `status` | 완료 시 `completed`, 명령 줄 실행 후 무언가 열린 채 입력 대기 중이면 `waiting_input` |
| `blocked_by` | *이번 줄*이 열어 둔 대상: `"command"`, `"text_editor"`, `"mtext_editor"`, `"modal:<Kind>"`, 또는 `null`. 줄이 시작되기 전부터 이미 열려 있던 표면은 이번 줄의 원인으로 귀속되지 않음 |
| `entities`, `added` | 실행 후 전체 엔티티 수와 실행 전 대비 증가량 |
| `unconsumed` | 어떤 프롬프트도 요청하지 않아 남은 토큰 목록(위 예시의 `["9"]`: 반지름 입력 단계에서 이미 명령이 종료됨); 모두 소비된 경우 `[]` |

`waiting_input`은 추가 입력이 필요하다는 뜻이지 아무 작업도 일어나지 않았다는 뜻이 아닙니다. 예를 들어 `SPLINE`과 `ARC`는 엔티티가 생성된 뒤에도 계속 입력을 받을 수 있으며, `zoom_extents`도 뷰가 이미 이동한 뒤 이를 보고할 수 있습니다.

`TEXT 0,0 5 0 hello world`는 `hello world`를 담은 `Text` 엔티티 하나를 생성합니다. 줄 끝부분의 문자열을 인플레이스 편집기에 입력하고 커밋한 뒤 다음 줄까지 편집기가 열려 있지 않도록 명령을 닫습니다. 내용 없는 `TEXT` 줄은 `blocked_by: "text_editor"`와 함께 `waiting_input`을 응답합니다.

알려진 제한 사항(#1390): 이 경로에서 `MTEXT`, `HATCH`, `POLYGON`은 `added: 0`인 `completed`를 응답합니다. 이들은 리치 텍스트 편집기, 패턴 선택, 경계 클릭 등 단일 텍스트 줄 토큰만으로 채울 수 없는 대화형 표면을 필요로 하기 때문입니다.

## `--mcp`

MCP 서버는 데스크톱 에디터의 클라이언트로 동작합니다. `ocs_sessions`는 설정 디렉터리에서 살아 있는 에디터 세션을 조회하고 실행 중인 세션이 없으면 새로 기동하므로, 여러 MCP 연결이 하나의 에디터와 그 상태를 공유할 수 있습니다.

초기 프로필에서는 도면이 생성되기 전에 두 개의 대화상자가 먼저 열리며, 둘 다 문서 생성을 가로막습니다:

| 단계 | `ocs_sessions` 보고 값 |
|---|---|
| 기동 직후 | `modal: "AssocPrompt"` |
| 첫 번째 `close_modal` 실행 후 | `modal: "DonationPrompt"` |
| 두 번째 `close_modal` 실행 후 | `modal: null` |

대화상자가 열려 있는 동안에는 `{"op":"new"}`가 `ok`를 응답하더라도 실제 도면 탭이 생성되지 않습니다. 먼저 대화상자를 닫으세요:

```python
while (info := sessions())["modal"]:
    execute({"op": "action", "name": "close_modal", "document_id": info["document_id"]})
```

후원 안내(`DonationPrompt`)는 프로필당 애플리케이션 버전별로 한 번만 표시되므로, 자동화 프로필에서는 매 실행이 아니라 버전당 최초 1회만 마주치게 됩니다.

`new`는 새 도면을 활성 문서로 만듭니다. 요청에는 `document_id`가 포함되므로 [README](README.md) 설명대로 응답 상태(`state`)에서 `document_id`를 읽어 후속 요청에 전달하세요.

## `--export`

`OpenCADStudio --export IN OUT`은 창이나 세션 없이 `IN`을 읽고 `OUT`을 기록합니다. 출력 포맷은 확장자를 따릅니다: `.dxf`는 DXF로, 그 외 확장자는 원본 문서 버전의 DWG로 출력합니다. 버전을 명시적으로 지정하려면 `--target-version R14`(또는 `2000`, `2004`, `2007`, `2010`, `2013`, `2018`)를 추가하세요. 종료 코드는 성공 시 `0`, 입출력 실패 시 `1`, 잘못된 대상 버전 지정 시 `2`입니다(손실 변환 거부 시 `3`).

검증된 상호운용 경로(DWG → DXF 왕복)는 버전 `2000`을 사용합니다. R14 DWG 파일은 쓰고 다시 열 수 있지만, 현재 R14 DWG → DXF 변환 경로는 루트에서 분리된(orphaned) 객체 딕셔너리를 생성해 배치(Layout)와 자리표시자(placeholder) 소유권이 유효하지 않게 될 수 있습니다. `audit`과 `save_verified`는 거짓 성공을 보고하는 대신 해당 ASCII DXF를 거부합니다. `save_verified`를 통과하지 않은 변환 결과물은 납품하지 마세요. 원시 그룹 코드 핸들 검증은 바이너리 DXF에는 적용되지 않으며 감사 결과에 `skipped`로 보고됩니다.

## 대화형 단계별 입력 (Interactive steps)

한 줄로 모든 응답을 적을 수 없는 명령에는 `start`로 시작한 뒤 `input`을 사용하세요. `start` 응답의 `state.command` 안에 있는 `accepts`, `options`, `input_example`이 현재 단계가 원하는 입력 형식을 알려 줍니다:

| 입력 단계 | 요청 예시 | 비고 |
|---|---|---|
| 점 좌표 (point) | `{"op":"input","kind":"point","point":[x,y,0],"space":"wcs"}` | 좌표는 배열로 전달; `space`는 `wcs`(기본값), `ucs`, `relative` 중 선택 |
| 수치/문자 입력 (높이, 회전각 등) | `{"op":"input","kind":"text","text":"5"}` | 숫자는 `token`이 아닌 `text`로 전달; 기본값 수락은 `{"op":"input","kind":"enter"}` |
| 옵션 키워드 (`J`, `ST`, `C`) | `{"op":"input","kind":"token","text":"C"}` | 페이로드 필드 이름은 `text` |
| 객체 선택 | `{"op":"input","kind":"entity","handle":"HANDLE","point":[x,y,0]}` | 하위 엔티티 선택은 `kind: "structure"`, 현재 선택 집합 전달은 `kind: "selection"`. 선택 집합을 모으는 프롬프트에서는 객체가 집합에 추가됨 |
| `TEXT` 내용 입력 | `{"op":"action","name":"text_input","value":"hello"}` 후 `{"op":"action","name":"text_commit"}` | 명령 자체는 이미 종료되고 인플레이스 편집기가 입력을 소유함 |
| `MTEXT` 내용 입력 | `{"op":"action","name":"mtext_insert","value":"hello"}` 후 `{"op":"action","name":"mtext_commit"}` | 리치 텍스트 편집기는 전용 액션을 사용하며 `TEXT` 액션을 보내면 `editor_closed`가 반환됨 |

## 네이티브 전용 오퍼레이션

| 오퍼레이션 | `--serve` (protocol 1) | `--mcp` |
|---|---|---|
| `measure` | `{"protocol":1,"op":"measure","handles":["2A"]}` — 커널이 계산한 길이, 면적, 경계 상자 및 질량 특성 반환; 창 불필요 | `ocs_read`에서 `op: "measure"` 및 `parameters.handles` 전달 |
| `capture` | `{"protocol":1,"op":"capture","path":"out.png"}` — 에디터 창이 필요하므로 기본 창 캡처는 `gui_required` 응답(오프스크린 옵션 사용 가능) | `ocs_capture`에서 `scope`(`viewport` 또는 `window`) 및 `max_dimension` 전달 |
| `set_properties` | `collection` 필수; 색상은 인덱스 번호(`3`; `0`은 ByBlock, `256`은 ByLayer), `{"rgb":[r,g,b]}`, 또는 직렬화된 열거형(`{"Index": 1}` 또는 `"ByLayer"`)을 받으며 `"Red"` 같은 색상 이름은 `invalid_value`로 거부됨 | `ocs_execute`를 통해 동일한 요청 전달 |
| `audit` | `{"protocol":1,"op":"audit","target_format":"dwg","target_version":"2000"}` | `ocs_read`에서 `op: "audit"` 및 동일한 대상 파라미터 전달 |
| `save_verified` | 절대 경로 `path`, 고유 `request_id`, 대상 포맷/버전 필드를 포함한 protocol-1 `save_verified` | `ocs_execute`에서 `op: "save_verified"` 전달; 해시, 재열기된 버전 및 시맨틱 매니페스트 반환 |
