# OpenCADStudio MCP 제어 가이드 (OpenCADStudio MCP control)

> **클라이언트 개발자는 여기부터 시작하세요:** [`API-SPEC.md`](API-SPEC.md)는 규칙, 엔벨로프, 오류 코드, 전체 오퍼레이션 카탈로그를 한 문서로 묶은 전송 계층 중립적 통합 API 명세서입니다. 본 `README`는 운영자 및 사용자 관점의 가이드(설치·연결 설정, 스모크 테스트, 실습 예제)를 다룹니다.

모든 네이티브 OpenCADStudio 빌드에는 에디터와 동일한 MCP 서버가 내장되어 있습니다. `OpenCADStudio --mcp`는 표준 입출력(stdio)으로 MCP 서버를 기동하고, 필요한 경우 데스크톱 에디터를 자동으로 띄우며, Python·패키지 관리자·별도 사이드카 서비스·클라이언트 전용 코드 없이 라이브 문서를 그대로 노출합니다. MCP를 통해 AI 클라이언트는 열린 도면을 검사하고, 에디터 명령을 실행하며, 공통 프로토콜로 결과를 검증할 수 있습니다. OpenCADStudio를 설치한 뒤 AI 클라이언트에 로컬 MCP 서버를 추가하고 실행 명령을 다음과 같이 지정하세요:

```sh
OpenCADStudio --mcp
```

에디터 명령행의 **MCP** 버튼 옆 복사 버튼을 누르면 현재 실행 중인 설치 경로가 반영된 `mcpServers` 설정 조각이 클립보드에 복사되고, 명령 히스토리에 이에 대응하는 `claude mcp add` 명령줄이 출력됩니다. 클라이언트는 이 명령을 표준 입출력(stdio) 방식으로 실행해야 합니다. 실행 파일과 인자를 별도로 입력받는 클라이언트에서는 설치된 `OpenCADStudio` 실행 파일을 선택하고 유일한 인자로 `--mcp`를 입력하세요. 구체적인 등록 화면이나 설정 파일 위치는 사용하는 클라이언트를 따릅니다. 연결이 완료되면 아래의 20개 도구가 클라이언트의 MCP 도구 목록에 나타납니다.

서버는 4개의 범용 코어 도구를 제공합니다:

- `ocs_sessions`: 실행 중인 에디터 세션을 탐색하고, 세션이 없으면 OpenCADStudio를 새로 엽니다.
- `ocs_read`: 지원 기능을 탐색하고 문서 상태, 전체 데이터베이스 레코드, 명령 매니페스트, 엔티티, 속성, 커널 측정값 및 공간 관계, 실행 이력, 이벤트, 비동기 오퍼레이션 상태를 읽습니다.
- `ocs_execute`: 실제 에디터를 대상으로 단일 오퍼레이션, 원자적 레코드 갱신, 또는 순차 배치(`batch`)를 실행합니다.
- `ocs_capture`: 도면 뷰포트 또는 전체 창을 크기 제한된 PNG 이미지로 캡처해 반환합니다.

또한 자주 쓰이는 작업을 간편하게 수행할 수 있는 16개의 인텐트(Intent) 도구를 제공합니다:

| 조회 및 검사 (Inspect) | 편집 및 상태 변경 (Change) | 렌더링 (Render) |
|---|---|---|
| `ocs_inspect`, `ocs_query`, `ocs_find_text` | `ocs_run`, `ocs_new`, `ocs_open`, `ocs_save` | `ocs_render` |
| `ocs_audit`, `ocs_commands`, `ocs_measure` | `ocs_save_verified`, `ocs_select`, `ocs_cancel` | |
| | `ocs_undo`, `ocs_redo` | |

인텐트 도구는 각 오퍼레이션 인자를 최상위에서 바로 받습니다. 실행 중인 에디터 세션이 정확히 하나일 때는 `ocs_session_id`를 생략할 수 있으며, 여러 세션이 열려 있을 때만 전달하면 됩니다. 실행 계열 인텐트 도구는 `request_id`도 선택 사항으로 처리하여 누락 시 자동 생성합니다. 변경 요청을 안전하게 재시도(retry)해야 할 때는 직접 고유 ID를 전달하고 동일한 요청 재시도 시 그 ID를 재사용하세요. 자동 생성 ID는 내부 멱등성 메커니즘을 유지하지만 호출자가 키를 알 수 없으므로 재시도 안전성을 직접 제어할 수는 없습니다.

`ocs_render`는 간편한 도면 시각화 도구입니다. 내부 캡처 구현에 위임하며 기본적으로 도면 전체 범위(extents)에 맞춰 프레임을 잡습니다. 피라미드 타일, 전체 창 캡처, MCP 리소스 방식 전달이 필요할 때는 `ocs_capture`를 사용하세요. 고급 오퍼레이션과 명시적 엔벨로프 제어가 필요할 때는 `ocs_read`와 `ocs_execute`가 전체 제어 인터페이스를 제공합니다.

세션 ID나 요청 ID 없이도 다음과 같이 작도와 검증 전체 흐름을 수행할 수 있습니다:

```json
{"name":"ocs_new","arguments":{}}
{"name":"ocs_run","arguments":{"command":"LINE 0,0 10,0"}}
{"name":"ocs_run","arguments":{"command":"CIRCLE 5,5 2"}}
{"name":"ocs_inspect","arguments":{}}
{"name":"ocs_query","arguments":{"type":"Circle"}}
{"name":"ocs_render","arguments":{}}
```

### 종료된 세션 디스크립터 자동 정리

과거에는 비정상 종료된 에디터 세션이 디스크립터 파일을 남겨 세션 탐색을 지연시키는 경우가 있었습니다. 이제 탐색 단계에서 이미 종료된 프로세스를 건너뛰고 남은 파일을 즉시 삭제하며, 이전 빌드에서 기동된 브리지는 재빌드를 감지하면 스스로 종료하여 클라이언트가 새 바이너리로 브리지를 다시 시작하게 합니다. 사용자 측에서 별도 조치를 할 필요는 없으며, 업그레이드 직후 클라이언트가 버전 오류를 표시할 때만 MCP 서버 재연결을 수행하면 새 빌드가 반영됩니다.

반복 가능한 엔드투엔드 수용 테스트를 실행하려면 `python docs/automation/mcp_acceptance.py target/debug/OpenCADStudio.exe`를 실행하세요. 이 스크립트는 MCP를 통해 가시적인 기하 형상을 생성하고 DWG 2000/2013/2018 및 DXF 2000 형식으로 감사(`audit`)와 검증 저장(`save_verified`)을 수행한 뒤 `target/acceptance/` 아래에 뷰포트 PNG와 JSON 보고서를 기록합니다.

참조 상용 CAD 애플리케이션의 콘솔 실행 파일이 설치된 Windows 워크스테이션에서는 `docs/automation/reference_acceptance.ps1 -Directory target/acceptance/TIMESTAMP -ConsolePath <console.exe>`를 실행할 수 있습니다. 생성된 3개 버전의 DWG를 격리된 콘솔 프로필에서 읽기 전용으로 열고 복구 옵션 없이 `AUDIT`을 수행한 뒤 버전별 로그를 남깁니다. `QUIT` 이후에도 살아 있는 콘솔 프로세스는 타임아웃 후 강제 종료되며(러너가 직접 띄운 프로세스만 종료), `ForcedTermination` 여부는 감사 결과와 별도로 기록됩니다.

네이티브 빌드는 스크립트 및 CI를 위한 두 번째 헤드리스 진입점(`OpenCADStudio --serve`, 한 줄당 JSON 요청 하나)도 함께 제공합니다. 두 네이티브 채널의 구조, 시작 대화상자 처리 및 제한 사항은 [native.md](native.md)에 설명되어 있습니다.

전체 제어 흐름을 사용할 때는 먼저 `ocs_sessions`를 호출하고, 반환된 `session_id`를 다른 파사드 도구에 `ocs_session_id`로 전달하며, `ocs_read`로 대상 세션의 문서 상태를 읽은 뒤 그 상태 정보를 `ocs_execute`에 넘기세요. 예를 들어 실행 취소(`undo`) 요청은 다음과 같은 형태입니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "request": {
    "op": "undo",
    "request_id": "undo-1",
    "document_id": 1,
    "revision": 12
  }
}
```

익숙하지 않은 작업을 시작하기 전에는 `ocs_read`를 `op: "capabilities"`로 호출하세요. 현재 실행 중인 빌드가 지원하는 명령, 기하, 트랜잭션, 캡처, 데이터베이스 기능을 보고합니다. `records.collections` 목록은 사용 가능한 모든 데이터베이스 컬렉션과 각 레코드 개수, 편집 가능 여부(`mutable`)를 알려 줍니다.

도면을 최종 납품하기 전에는 의도한 `target_format` / `target_version`과 함께 `ocs_read`의 `op: "audit"`을 호출하세요. 감사 보고서에는 엔티티 매니페스트, 레이어, 블록, 유한 경계 상자, 중복 엔티티 핸들, DXF 댕글링(끊어진) 핸들 참조, 원본 해시, 그리고 저장 시 탈락 여부(`dropped_on_save`)와 각 탈락 레코드의 타입·핸들을 나열하는 `dropped_records`가 포함됩니다. 메모리상에서는 멀쩡한 문서라도 다른 포맷이나 구버전으로 저장할 때는 정보 손실이 발생할 수 있으므로 대상 포맷·버전 지정은 감사의 필수 일부입니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "op": "audit",
  "parameters": {"target_format": "dwg", "target_version": "2000"}
}
```

최종 납품 파일 기록에는 `save_verified`를 사용하세요. 명시적인 절대 경로를 요구하며, 별도로 승인하지 않는 한 기존 파일 덮어쓰기와 손실 변환을 거부하고, 요청한 버전으로 파일을 기록한 뒤 다시 열어 실제 기록된 버전을 확인하고 시맨틱 엔티티 매니페스트를 대조하며 원시 DXF 핸들 참조를 감사한 후 SHA-256 해시를 반환합니다. 검증에 실패하면 원인 진단을 위해 출력 파일을 보존한 채 조용히 성공 처리하는 대신 명시적 실패로 보고합니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "request": {
    "op": "save_verified",
    "request_id": "deliver-2026-09-22-1",
    "path": "C:\\drawings\\issued\\plan.dwg",
    "target_format": "dwg",
    "target_version": "2000",
    "overwrite": false
  }
}
```

익숙하지 않은 레코드를 편집하기 전에는 `ocs_read`를 `op: "record_schema"`로 호출하세요. 파라미터 없이 호출하면 빌드 시점에 생성된 전체 타입 레지스트리를 나열합니다. `collection`만 지정하면 현재 도면에 해당 타입 인스턴스가 하나도 없더라도 그 컬렉션이 허용하는 레코드 타입들을 반환합니다. `collection`과 `type`을 함께 전달하면 해당 타입의 전체 의존성 그래프, 평탄화된 속성 경로, JSON 타입, 선택 필드 및 시퀀스 표시, 열거형 배리언트, 정수 범위, 명확한 단위 주석, 식별자 필드, 쓰기 규칙을 모두 반환합니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "op": "record_schema",
  "parameters": {
    "collection": "entities",
    "type": "Insert"
  }
}
```

배열/시퀀스 필드에는 `/attributes/{index}`와 같은 `item_path_template`이 포함됩니다. `set_properties`의 경로로 사용하기 전에 `{index}`를 `records` 조회에서 확인한 실제 인덱스로 치환하세요. 일치하는 실제 레코드가 도면에 존재할 경우 `runtime_schema`가 정확한 JSON 형태와 제한된 스칼라 예시 값을 추가로 보여 줍니다. 내장 스키마 레지스트리는 빌드 시점에 48개 엔티티 배리언트, 36개 비그래픽 객체 배리언트, 심볼 테이블 레코드, 헤더 데이터, 요약 정보, 나머지 모든 저장 레코드 루트로부터 자동 생성됩니다.

`op: "records"`는 엔티티, 비그래픽 객체, 심볼 테이블 레코드, 전체 헤더, 문서 메타데이터 및 파생 데이터베이스 뷰의 직렬화 가능한 모든 속성을 반환합니다. `collection`을 생략하면 동일한 컬렉션 매니페스트를 반환하고, 전체 데이터베이스에 대한 페이지네이션 조회에는 `collection: "all"`을 사용합니다. 각 레코드는 고정된 컬렉션 이름과 핸들(또는 이름), 타입, `properties`를 가집니다. 엔티티 레코드에는 화면 표시 타입명과 파일 레코드 타입명도 함께 포함됩니다.

속성 필터링과 필드 프로젝션은 `properties` 기준 상대 경로인 RFC 6901 JSON Pointer를 사용합니다. 여러 `where` 필터는 논리곱(AND)으로 결합되며, 지원 연산자는 `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `contains`, `starts_with`, `ends_with`, `in`, `exists`, `not_exists`입니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "op": "records",
  "parameters": {
    "collection": "entities",
    "type": "Insert",
    "where": [
      {"path": "/common/layer", "value": "Equipment"},
      {"path": "/attributes/0/tag", "value": "COMPANY"}
    ],
    "paths": ["/block_name", "/insert_point", "/attributes"]
  }
}
```

하나 이상의 필드를 원자적으로 교체하려면 `set_properties`를 사용하세요. OCS는 레코드 식별자, JSON 타입, 선택적 Compare-and-Set(`expected`) 값, 레이어 잠금 여부, 문서 리비전, 요청 ID를 모두 검증한 뒤 실행 취소 가능한 단일 편집으로 커밋합니다. 핸들, 소유권 슬롯, 심볼 테이블 이름 등 데이터베이스 정체성 필드는 읽기 전용이며, 레코드 간 참조 무결성을 보존하는 전용 에디터 명령을 통해서만 변경할 수 있습니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "request": {
    "op": "set_properties",
    "request_id": "attributes-1",
    "document_id": 1,
    "revision": 12,
    "collection": "entities",
    "handle": "2A",
    "updates": [
      {"path": "/attributes/0/value", "expected": "BPH", "value": "Updated"},
      {"path": "/insert_point/z", "value": 3.0}
    ]
  }
}
```

동일한 오퍼레이션으로 `objects`, 모든 심볼 테이블, `header`, `summary_info`의 항목도 편집할 수 있습니다. `mutable: false`로 표시된 컬렉션은 파생 뷰 또는 스토리지 메타데이터로 조회는 가능하지만, 일관된 재구축을 위해 원본 소스 레코드를 변경해야 합니다.

애플리케이션 소스 코드를 뒤지지 않고 명령어 구문을 확인하려면 `ocs_read`를 `op: "commands"`로 호출하세요. 필터 없이 호출하면 전체 명령과 액션 목록을 반환하며, `parameters: {"name": "PLINE"}`을 추가하면 해당 명령의 배치 실행 예시와 대화형 입력 안내를 반환합니다.

완결된 명령 한 줄은 `run`으로 보낼 수 있습니다. 프롬프트 응답들은 공백으로 구분하고, 점 좌표는 `x,y` 또는 `x,y,z`를, 옵션 선택은 화면에 표시된 토큰을 사용합니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "request": {
    "op": "run",
    "request_id": "polyline-1",
    "document_id": 1,
    "revision": 12,
    "cmd": "PLINE 0,0 10,0 10,10 C"
  }
}
```

실행할 단계들이 이미 확정되어 있을 때는 `batch`를 사용하세요. OCS는 이전 단계가 만든 상태를 다음 단계에 전달하며 첫 실패 시점에 즉시 멈춥니다. `completed_steps`와 `next_step`을 통해 어디까지 커밋되었는지 정확히 파악할 수 있습니다. 전부 성공하거나 전부 취소되는(all-or-nothing) 배치가 필요하면 `"atomic": true`를 설정하세요. 그러면 모든 단계가 하나의 유지형 트랜잭션 안에서 실행되어 성공 시 단일 Undo 단계로 커밋되고 실패 시 아무 흔적 없이 롤백되며, 배치 수준 또는 단계별 `require`/`expect` 어설션으로 사전 조건과 결과를 인라인 검증할 수 있습니다(실패 시 `code: "assertion_failed"` 및 `assertions` 세부 배열 반환). 자세한 내용은 [종속 배치 단계 가이드](batch-bindings.md)를 참고하세요.

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "response_detail": "changed_entities",
  "request": {
    "op": "batch",
    "request_id": "shape-1",
    "steps": [
      {"op": "run", "cmd": "LINE 0,0 10,0"},
      {"op": "run", "cmd": "CIRCLE 5,5 2"}
    ]
  }
}
```

실행 응답은 기본적으로 `response_detail: "compact"`를 사용하여 다음 편집에 꼭 필요한 최소 상태만 반환합니다. 영향을 받은 핸들의 현재 기하 정보를 같은 응답에서 바로 받으려면 `changed_entities`를, 전체 에디터 상태가 필요하면 `full`을 지정하세요.

대규모 배치에서는 `response_detail: "summary"`를 사용하세요. 전체 단계별 결과와 변경 목록을 생략하는 대신 단계 수, `failed_steps`, `change_count`, 압축된 최종 상태, 그리고 세부 조회용 `details` 도구 요청 객체를 반환합니다(`change_count`는 고유 엔티티 수가 아니라 변경 레코드 수를 셉니다). 경고, 실패하거나 입력 대기 중인 단계(`attention`), 활성 단계(`active_step`)는 그대로 유지되므로 다음에 취할 조치를 명확히 알 수 있습니다. 배치가 아닌 일반 오퍼레이션에서는 `summary`가 `compact`와 동일하게 동작합니다.

보관된 전체 배치 결과를 확인하려면 `details`에 안내된 도구와 인자 그대로 같은 `ocs_session_id`, `op: "batch_result"`, `parameters: {"request_id": "<원래 배치의 request_id>"}`로 `ocs_read`를 호출하세요. 어떤 단계도 재실행하거나 재개하지 않고 캐시된 스냅샷만 읽습니다. 결과는 배치를 실행한 원래 MCP 연결 내에 세션당 최대 64개 배치까지 보관되며, 축출되거나 재연결된 뒤에는 명시적으로 실패합니다. 만료된 세부 결과를 다시 보겠다는 이유만으로 변경 배치를 재실행(replay)하지 마세요. `running` 스냅샷은 완료가 아니므로 기존 배치 재시도/태스크 워크플로를 통해 작업을 이어가세요.

`ocs_read`의 `query`는 정확한 핸들 목록, 타입/레이어 필터, 필드 프로젝션, 월드 XY 경계 상자, 최근접 곡선 순위, 닫힌 곡선 내부 포함 여부, 두 평면 곡선 사이의 정확한 교차점 계산을 지원합니다. `detail: "full"`을 주면 직렬화된 엔티티 전체 속성이 추가됩니다. 최근접 점, 포함 판정, 곡선 길이, 면적, 교차점은 모두 기하 커널이 정밀 계산합니다:

```json
{
  "ocs_session_id": "SESSION_FROM_OCS_SESSIONS",
  "op": "query",
  "parameters": {"intersections": ["2A", "31"]}
}
```

익숙하지 않거나 조건부 분기가 있는 명령은 `start`로 시작한 뒤 매 응답의 `state.command`를 확인하세요. `accepts` 배열은 유효한 MCP 입력 종류를, `options`는 현재 선택 가능한 토큰을, `input_example`은 다음 요청 형태를 알려 줍니다. 각 단계마다 최신 상태 필드와 새로운 `request_id`를 붙여 보내세요.

모든 `ocs_execute` 요청에는 호출자가 생성한 `request_id`가 필요합니다. 타임아웃 발생 후 **완전히 동일한 요청**을 재시도할 때만 같은 세션 ID, 문서 ID, 기대 리비전, 선택 상태와 함께 해당 `request_id`를 재사용하세요. 추가 입력이 필요한 명령은 `waiting_input`을 보고하고, 비동기 작업은 실제 콜백이 끝날 때까지 `running` 상태를 유지합니다.

`run` 응답에는 해당 명령줄에 무슨 일이 일어났는지 설명하는 두 필드가 추가로 포함됩니다:

* `blocked_by` — 명령이 완전히 종료되었으면 `null`, 그렇지 않으면 *이번 명령줄이* 열어 둔 채 입력을 기다리고 있는 대상입니다: `"command"`(대화형 명령), `"text_editor"`(`TEXT` 내용 입력 단계가 연 인플레이스 편집기), `"mtext_editor"`, 또는 대화상자를 뜻하는 `"modal:<Kind>"`. 명령줄이 시작되기 전부터 이미 열려 있던 표면(이전 줄의 편집기, 다른 탭, 시작 대화상자)은 이번 줄의 원인으로 귀속되지 않으므로 `completed`를 폴링하는 호출자가 남이 열어 둔 편집기 때문에 멈춰 서지 않습니다. `status`가 `waiting_input`일 때는 항상 `blocked_by`가 설정됩니다.
* `unconsumed` — 어떤 프롬프트도 요구하지 않아 소비되지 않은 입력 토큰들이 원래 순서대로 담깁니다. 모두 소비된 줄은 `[]`를 보고하며, `CIRCLE 0,0 5 9`는 반지름 단계에서 명령이 종료되므로 `["9"]`를 보고합니다. 초과 입력된 토큰을 조용히 버리지 않고 명시적으로 알려 줍니다.

명령줄이 `TEXT` 내용 입력 단계로 끝나는 경우(`TEXT 0,0 5 0 hello`)에는 텍스트가 인플레이스 편집기에 자동 입력·커밋되므로 GUI 명령행에 똑같이 입력했을 때와 완전히 동일하게 동작합니다. 즉 `Text` 엔티티 하나가 생성되고 `unconsumed`는 비어 있으며 다음 줄까지 편집기가 열려 있지 않고 깔끔하게 닫힙니다. 모든 기하 연산은 OpenCADStudio와 기하 커널 내부에서 처리됩니다.

`ocs_capture`는 기본적으로 도면 뷰포트를 가장 긴 변 1600픽셀 기준으로 캡처합니다. 전체 인터페이스 화면이 필요하면 `scope`를 `window`로 설정하고, 해상도는 `max_dimension`을 256~4096 사이에서 조정하세요.

모든 캡처는 요청한 `delivery` 방식으로 이미지를 전달합니다. 폐기된 `diff`, `diff_mode`, `reset_diff_baseline` 파라미터는 이름으로 즉시 거부됩니다(카메라 이동 시 비교 기준선이 함께 흔들리고 화면 내 명령행 텍스트 변화까지 변경 픽셀로 계산되는 문제가 있어 수선 대신 제거되었습니다). 시각적 차분 비교가 필요하면 두 번 캡처한 뒤 `compare_captures`로 두 이미지를 비교하세요.

MCP `2026-07-28` 규격을 사용하는 클라이언트는 `io.modelcontextprotocol/tasks` 기능을 광고(advertise)할 수 있습니다. 그러면 OCS는 오퍼레이션이 아직 실행 중일 때 표준 태스크 핸들을 반환하고 `tasks/get`, `tasks/update`, `tasks/cancel`을 수락합니다. 그 외 클라이언트는 기존 오퍼레이션 상태를 그대로 받으며 `ocs_read`로 조회할 수 있습니다.

소스 트리의 프로토콜 스모크 테스트는 실행 파일을 블랙박스로 취급하며 Python 표준 라이브러리만 사용합니다. 지원하는 두 프로토콜 스타일, 게시된 스키마, 구조화된 오류, 코어 4개 도구 인터페이스를 모두 검증합니다:

```sh
cargo build
python3 docs/automation/mcp_smoke.py target/debug/OpenCADStudio
```

반복 가능한 라이브 에디터 평가 스크립트는 단일 배치로 격리된 엔티티 3개를 작도하고 정밀 교차점, 최근접 기하, 커널 측정값을 검증한 뒤 엔티티를 제거하고 호출 횟수·소요 시간·전송 바이트 수를 보고합니다:

```sh
python3 docs/automation/mcp_eval.py target/debug/OpenCADStudio
```

웹 빌드는 별도 프로세스 대신 두 개의 JavaScript 함수를 통해 제어합니다. 자세한 내용은 [web.md](web.md)를 참고하세요.

## HTTP 기반 MCP (`--mcp --http`)

`OpenCADStudio --mcp --http [HOST:]PORT`는 다른 프로세스나 컨테이너(예: OpenAEC SuperCloud)에 있는 클라이언트를 위해 stdio 대신 Streamable HTTP로 동일한 MCP 서버를 제공합니다. 각 `POST /mcp` 요청은 `application/json` 본문에 JSON-RPC 메시지 하나를 실어 보내고 JSON 응답 하나를 받습니다. 서버 발신 알림(태스크 진행률, 로그 줄)은 `Accept: text/event-stream` 헤더를 가진 `GET /mcp` 연결을 통해 세션별 이벤트 ID가 부여된 SSE 프레임으로 스트리밍되며, `Last-Event-ID`와 함께 재연결하면 놓친 이력을 재생해 줍니다(세션당 최대 256개 이벤트 보관). 알림, 클라이언트 응답, 또는 `notifications/cancelled`로 철회된 요청에는 본문 없는 `202 Accepted`가 반환됩니다. 메시지는 stdio와 동일한 루프에서 도착 순서대로 한 번에 하나씩 처리되므로 요청 대기 중 전송된 취소 요청이 해당 작업을 정상 취소합니다.

```sh
OpenCADStudio --mcp --http 8765                 # 127.0.0.1:8765 바인딩
export OCS_MCP_TOKEN="$(openssl rand -hex 32)"
OpenCADStudio --mcp --http 0.0.0.0:8765         # 루프백 외부 바인딩: 토큰 필수
```

| 환경 변수 | 의미 |
|---|---|
| `OCS_MCP_TOKEN` | 공유 시크릿 토큰. 클라이언트는 `Authorization: Bearer <token>` 헤더를 전송해야 합니다. 루프백 외부 주소에서 수신하려면 최소 32자 이상의 토큰이 필수이며, 설정된 경우 모든 주소에서 검증합니다. |
| `OCS_MCP_TOKEN_FILE` | 토큰이 담긴 파일 경로(`OCS_MCP_TOKEN`보다 우선 적용). 파일 수정 시각(`mtime`)이 바뀌면 다시 읽으므로 서버 재시작 없이 시크릿을 교체(rotation)할 수 있어 시크릿 매니저 연동에 유용합니다. 파일을 읽을 수 없게 되면 마지막으로 유효했던 토큰을 유지합니다. |
| `OCS_MCP_HOSTS` | 기본값 외에 요청의 `Host` 헤더에 허용할 쉼표 구분 호스트명 목록(예: `cad.example` 또는 `cad.example:443`). |
| `OCS_MCP_ORIGINS` | 호출을 허용할 쉼표 구분 브라우저 오리진 목록(예: `https://app.example`). |

보안 규칙은 Open Infra Studio의 MCP 서버 규칙과 동일합니다:

- 포트 번호만 지정하거나 `localhost` 또는 빈 호스트를 주면 `127.0.0.1`에서만 수신합니다. 그 외 모든 주소는 최소 32자 이상의 `OCS_MCP_TOKEN`이 필요하며, 없을 경우 수신을 시작하기 전에 종료 코드 `2`로 종료됩니다.
- `Host` 헤더는 `localhost`, `127.0.0.1`, `::1`, 수신 주소(`0.0.0.0` 또는 `::` 제외), 또는 `OCS_MCP_HOSTS`에 등록된 이름 중 하나와 정확히 일치해야 하며 그 외에는 `403`을 반환합니다(DNS 리바인딩 공격 차단).
- `Origin` 헤더가 있는 요청은 해당 오리진이 `OCS_MCP_ORIGINS`에 등록되어 있지 않으면 `403`을 받습니다. 브라우저가 아닌 일반 MCP 클라이언트는 `Origin` 헤더를 보내지 않습니다.
- 토큰이 활성화된 상태에서 `Authorization` 헤더가 누락되거나 틀리면 `WWW-Authenticate: Bearer`와 함께 `401`을 반환합니다. 토큰 비교는 상수 시간(constant-time)으로 수행됩니다.
- 위 검증 통과 후: `POST` 이외의 메서드는 `405`(단, `Accept: text/event-stream`을 가진 `GET`은 위 SSE 스트림을 엶), `/mcp` 또는 `/` 이외의 경로는 `404`, `Content-Type`이 `application/json`이 아니면 `415`, 청크 전송이거나 `Content-Length`가 없으면 `411`, 본문이 16 MiB를 초과하면 `413`, 유효한 JSON이 아닌 본문은 JSON-RPC 파싱 오류를 담은 `400`을 반환합니다.

동시에 최대 8개 연결을 처리합니다. 클라이언트는 요청 줄과 헤더를 5초 이내에(한 줄 최대 8 KiB, 전체 헤더 최대 64 KiB, 초과 시 `431`), 본문을 15초 이내에 보내야 하며 이를 넘긴 연결은 닫힙니다. 응답 대기 시간에는 상한이 없는데, 도면 앞의 사용자 조작을 기다리는 요청이 있을 수 있기 때문입니다. 실행 파일 교체 시 자동 종료하는 stdio 서버의 재빌드 감지는 HTTP 모드에서는 비활성화됩니다.

`--http HOST:PORT` 형식은 `--mcp` 전용입니다. `--mcp` 없이 `--http PORT`만 주면 다음 절에서 설명하는 루프백 전용(`127.0.0.1`) REST API가 시작됩니다.

## 관리 모드 (`OPENAEC_BEHEERD=1`)

환경 변수에 `OPENAEC_BEHEERD=1`이 설정되면 `OpenCADStudio --mcp`(stdio 및 HTTP 모두)는 에이전트가 지정하는 모든 파일 경로를 작업 폴더 `OPENAEC_MAP` 내부로 엄격히 가둡니다(confine). 어댑터는 요청이 에디터에 도달하기 전에 모든 `ocs_read`·`ocs_execute` 호출, 모든 인텐트 도구(동일 경로 통과), 그리고 실행되는 모든 `batch` 단계를 사전 검사합니다. 거부된 요청은 에디터에 전혀 전달되지 않으며 도구 오류 또는 `managed_mode` 코드를 가진 실패한 배치 단계가 거부 사유를 알려 줍니다.

파일 접근이 허용되는 조건:

- 모든 심볼릭 링크를 해석한 실제 경로(real path)가 작업 폴더 내부에 위치해야 합니다. 아직 존재하지 않는 파일은 존재하는 가장 깊은 상위 폴더를 기준으로 판정하며 나머지 경로 조각에 `..`가 있으면 거부합니다. 상대 경로는 작업 폴더 기준으로 해석됩니다. 요청 내 경로는 해석된 실제 경로로 재작성되므로 검사기와 에디터가 정확히 같은 파일을 가리킵니다.
- 작업 폴더 내부에 심볼릭 링크나 하드 링크가 2개 이상인 파일이 없어야 합니다(내부 이름으로 외부 파일에 도달하는 우회 방지; Windows에서는 하드 링크 검사를 생략함).
- 파일 이름에 따옴표, 제어 문자, 일반 공백(space) 외의 공백 문자가 없어야 합니다(Linux 및 macOS에서는 백슬래시도 금지).

유효한 `OPENAEC_MAP`(미설정, 상대 경로, 또는 폴더가 아닌 경로)이 없으면 파일 경로를 사용하는 모든 요청이 전면 차단되며, 파일을 지정하지 않는 오퍼레이션들은 정상 작동합니다.

관리 모드에서 `ocs_execute` 요청은 `ocs_execute` 스키마([`API-SPEC.md`](API-SPEC.md) §6)가 해당 오퍼레이션에 선언한 파라미터와 엔벨로프 필드만 포함할 수 있으므로, 에디터는 읽지만 스키마에 선언되지 않은 숨은 필드를 통해 파일을 전달하는 우회가 불가능합니다. `client_id`는 어댑터 고유 ID로 강제 설정됩니다.

| 오퍼레이션 | 관리 모드 동작 |
|---|---|
| `capture`를 제외한 모든 읽기(`ocs_read`) | 허용됨(파일을 지정하지 않음). `audit`은 `path`에서 확장자만 읽습니다. `ocs_capture`와 `ocs_render`는 동작하며 원시 `capture` 읽기 오퍼레이션만 거부됩니다. |
| `new` (`template`), `open`, `embed_image`, `dgn_import`, `xref_set_path`, `save_verified` (`path`), `wblock` (`path`, `template`), `block_import` (`source_path`), `batch` (`steps_file`), `takeoff` (`output_path`) | 모든 파일 필드가 작업 폴더 내부로 제한됩니다. `batch`는 각 단계가 실행될 때마다 단계별로도 검사됩니다. |
| `save` | `path` 지정 시 작업 폴더로 제한. 미지정 시 현재 도면의 원본 파일 경로를 조회해 작업 폴더 내부인지 검증한 뒤 요청에 명시합니다. 아직 파일 경로가 없는 새 도면은 `path`가 필수입니다. |
| `plot`, `page_setup_set` | `path`는 작업 폴더로 제한됩니다. 폴더 없는 순수 파일명 `plot_style`(예: `monochrome.ctb`)은 이름으로 유지되며, 폴더 경로가 포함된 경우에는 작업 폴더로 제한됩니다. |
| `xref_reload`, `xref_bind` | 활성 도면에 대해서만, 그리고 참조 파일이 작업 폴더 내부 디스크에서 발견된 경우에만 허용됩니다. |
| `property`, `set_properties`, `entities_create`, `records_create` | 필드 이름이 파일을 지칭하는 경우(`path`, `file`, `filename`, `font`, `sheet`, `stylesheet`, `folder` 등) 거부됩니다. `entities_file`과 `records_file`은 `steps_file`과 마찬가지로 작업 폴더 안에 있어야 하며, 어댑터가 직접 파일을 읽어 인라인 정의와 동일하게 내부 항목을 검사합니다. |
| `run`, `start`, `command`, `input` | 아래 [관리 모드의 명령어 입력 규칙](#typed-commands-in-managed-mode)을 따릅니다. |
| `script_run`, `plugin_reload` | 거부됨: 스크립트는 여러 명령 또는 외부 파일이므로 어댑터가 하나씩 사전 검증할 수 없으며(`run`으로 개별 실행해야 함), 플러그인 리로드는 디스크에서 네이티브 코드를 다시 로드하기 때문입니다. |
| `action` | 허용 목록에 있는 UI 액션만 가능: 토글, 레이어 스위치, 대화상자 응답, 문자/MText 편집, 실행 취소/다시 실행, 범위 줌. 거부 시 허용 목록을 반환합니다. |
| `node_graph` | `library`, `state`, `show`, `hide`만 허용: 노드 그래프는 편집마다 자동 실행되며 파일 읽기·쓰기 노드를 포함할 수 있기 때문입니다. |
| `click`, `pointer`, `key` | 거부됨: 키보드 단축키로 임의의 명령을 실행하거나 더블 클릭으로 내장 OLE 패키지를 외부 프로그램에서 열 수 있기 때문입니다. |
| 그 외 모든 오퍼레이션 | 허용됨: 엔티티·블록·그룹·선택 편집, 드로우 오더, 뷰, 배치 및 뷰포트, `sysvar`, `close`, `xref_unload`, `xref_detach`, `xref_set_type`, `plugin_call`, 플러그인 패널은 파일을 지정하지 않습니다. |

### <a id="typed-commands-in-managed-mode"></a>관리 모드의 명령어 입력 규칙

호스트와 모든 플러그인에 하나의 일관된 규칙이 적용됩니다. 에이전트는 파일에 접근할 수 없는 호스트 명령어이거나, 스스로 파일 경계를 제한하는 플러그인 명령어만 입력할 수 있습니다:

- 호출당 명령 하나만 허용됩니다. `;`, 줄바꿈, 제어 문자, 투명 명령(`'ZOOM`)은 거부되며, `start`와 `command`는 명령 이름만 받고 `run`은 `"chain": false`로 전송되어 명령이 소비하지 않은 단어는 다음 명령을 시작하는 대신 `unconsumed`로 반환됩니다. `command`의 `args`는 `input` 규칙에 따라 해당 명령의 프롬프트에 응답합니다.
- 호스트 명령은 관리 모드 허용 목록에 있는 작도, 수정, 조회, 뷰, 치수, 구속조건, 솔리드 명령과 `-LAYER`, `-BLOCK`만 허용됩니다. 호스트는 이 명령들을 파일, 파일 대화상자, 다른 명령 호출 없이 실행합니다. 파일을 읽거나 쓰는 명령(`OPEN`, `SAVEAS`, `SCRIPT`, `INSERT`, `ATTACH`, `PLOT` 등)은 목록에서 제외되며 거부 시 허용 명령 목록을 안내합니다.
- 또는 로드된 플러그인이 매니페스트에 선언한 네임스페이스(`command_prefixes`: `GIS_`처럼 `_`로 끝나는 최소 2자 이상의 접두사)에 속한 명령이 허용됩니다. 이 경우 해당 플러그인이 직접 `OPENAEC_BEHEERD`와 `OPENAEC_MAP`을 읽어 외부 파일 접근을 차단합니다. 리본 항목은 호스트 명령을 담을 수 있으므로 기준에서 제외됩니다.
- `input`은 현재 클라이언트가 직접 시작한 명령의 프롬프트에만 응답할 수 있습니다(다른 클라이언트나 사용자가 잡고 있는 명령에 대한 입력은 에디터가 거부함). 입력 텍스트에는 투명 명령이나 제어 문자를 포함할 수 없습니다.

`plugin_call`로 호출되는 플러그인 도구도 동일한 계약을 따릅니다. 번들 Python 플러그인은 스크립트가 임의 파일을 열 수 있으므로 관리 모드에서 `PY_EVAL`, `PY_RUN`, `PY_RESUME`을 거부합니다.

관리 모드가 보장하지 않는 범위:

- 작업 폴더 안에서 연 도면 자체가 외부 파일(Xref, 이미지, 폰트, 사용자 설정에 따라 변환되는 DGN 참조)을 가리키고 있을 수 있으며, 에디터는 도면을 열 때 이를 해석합니다.
- 순수 이름만 적힌 플롯 스타일은 도면 폴더나 플롯 스타일 폴더보다 먼저 에디터의 현재 작업 디렉터리에서 파일로 탐색될 수 있습니다.
- 다른 프로세스가 동시에 작업 폴더에 쓰기를 수행하는 경우 검사 시점과 에디터의 실제 접근 시점 사이에 파일이 바뀔 수 있습니다(TOCTOU).
- 호스트 명령 이름과 겹치는 접두사를 가진 플러그인이 있다면 해당 명령이 통과될 수 있습니다(번들 플러그인인 `GIS_`, `PY_`는 겹치지 않음).
- 플러그인 패널 내부 버튼은 플러그인이 선언한 명령을 실행하며, 이를 작업 폴더 안으로 제한하는 것은 해당 플러그인의 책임입니다.
- 사용자의 명령 별칭 파일(`ocad.pgp`)은 신뢰된 로컬 설정으로 간주합니다.

## 헤드리스 자동화 서버 (`--serve`)

MCP를 사용하지 않는 일반 애플리케이션 클라이언트는 `OpenCADStudio --serve`를 실행하고 `stdin`/`stdout`으로 한 줄에 JSON 객체 하나씩을 주고받습니다(`--port N`은 `127.0.0.1:<N>`으로 전환하여 한 번에 클라이언트 하나씩 처리). 첫 인사말(greeting) 줄은 빌드 버전과 세션 ID를 전달합니다:

```json
{"ok":true,"ready":true,"version":"2026.38","session_id":"…"}
```

레거시 오퍼레이션(`new`, `open`, `run`, `entities`, `query`, `records`, `layers`, `header`, `save` 등)은 활성 문서에 바로 작용하며 엔벨로프가 필요 없습니다. 공통 제어 프로토콜의 변경 오퍼레이션(`wblock`, `plot`, `embed_image`, `set_properties`, `undo` 등)은 `"protocol":1`, 호출자가 생성한 `request_id`(128바이트 이하), 그리고 `{"protocol":1,"op":"state"}`에서 얻은 `document_id`를 담은 엔벨로프로 호출합니다. `session_id`는 생략해도 되며 틀린 값일 때만 거부됩니다. 완료된 응답은 `{ok, status, request_id, result, changes, state}` 형태이며, 비동기 작업은 `status`가 `accepted`/`running`으로 유지되므로 `{"protocol":1,"op":"operation","request_id":…}`로 폴링합니다.

### `wblock` — 엔티티 또는 블록을 새 DWG/DXF로 내보내기

핸들 목록 또는 블록 이름 중 하나만 지정하며 둘 다 동시에 지정할 수는 없습니다. 현재 열려 있는 문서는 수정되지 않으며 출력 포맷은 파일 경로 확장자(`.dwg` 또는 `.dxf`)를 따릅니다:

```json
{"protocol":1,"op":"wblock","request_id":"clone-1","document_id":1,"path":"C:/out/page-01.dwg","handles":["2A","31"]}
{"protocol":1,"op":"wblock","request_id":"clone-2","document_id":1,"path":"C:/out/cover.dwg","block":"A_CPT"}
```

결과는 `{"path":…, "entities":<count>}`를 보고합니다. 참조된 레이어 정의들이 엔티티와 함께 따라가며, 블록 정의 내보내기 시에는 모델 공간으로 평탄화(flatten)되어 기록됩니다.

### `plot` — PDF 또는 SVG로 플롯 렌더링

대화상자 없이 활성 문서를 플롯합니다. `path` 확장자로 PDF 또는 SVG를 선택합니다. `layout`은 `"Model"`(기본값), 특정 배치 이름 하나, 또는 `"all"`(플롯할 내용이 없는 배치는 건너뛰고 `result.skipped`에 나열됨)을 선택합니다. `area`는 `"extents"`(기본값), `"display"`, `"limits"`, `"window"`(`window:[x0,y0,x1,y1]` 필요), 또는 `"layout"`(배치된 시트 영역, 배치 전용)입니다. `paper`는 카탈로그 용지 이름을 지정하고, `orientation`은 `"Portrait"`/`"Landscape"`, `shade`는 음영 뷰포트 플롯 모드를 선택합니다. 크기는 `"fit":true`(기본값) 또는 `"scale":"1:100"`에 더해 `center`, `offset_x/offset_y`, `upside_down`을 지원합니다. `plot_style`은 CTB 경로 또는 탐색된 이름을 받으며 `apply_plot_styles`로 저장된 테이블 적용을 켜거나 끌 수 있습니다. 출력 제어 옵션으로 `transparency`, `lineweights`, `scale_lineweights`, `paperspace_last`, `merge_lines`, `stamp`가 있습니다. 배치의 음영 뷰포트는 음영 플롯 해상도의 래스터로 출력되며, `vector_edges`(기본값 `false`)를 켜면 솔리드의 가시 모서리를 동일 렌더 깊이로 은선 처리한 벡터 선으로 래스터 위에 함께 출력합니다. SVG는 추가로 하위 SVG 변환에서도 선 두께를 일정하게 유지해 웹 지도 레이어에 유용한 `non_scaling_stroke`(기본값 `false`, CAD 플롯 축척은 변경하지 않음), 폰트 의존 텍스트 요소를 글리프 패스로 치환하는 `"text_as_outlines":true`(기본값은 검색 가능한 텍스트 유지), 그려진 모든 항목에 `data-layer` 속성을 부여해 웹 지도 소비자가 레이어를 동적으로 토글할 수 있게 하는 `layer_attributes`를 제공합니다(PDF는 SVG 전용 옵션을 무시함):

```json
{"protocol":1,"op":"plot","request_id":"plot-1","document_id":1,"path":"C:/out/pages.pdf","layout":"all","paper":"ISO_A4_(210.00_x_297.00_MM)","fit":true,"center":true}
```

명시적으로 전달한 필드는 배치에 저장된 페이지 설정을 재지정(override)하고 생략한 필드는 저장된 설정을 유지합니다. `plot_style`을 전달하면 기본적으로 스타일 적용이 켜지며 명시적인 `apply_plot_styles:false`로 끌 수 있습니다. 결과는 밀리미터 단위의 `{"path":…, "pages":<n>, "page_sizes":[[w,h],…]}`를 반환합니다.

### `plugin_wait` — 플러그인 작도 완료 대기

플러그인은 도면이 열리거나 변경된 뒤 자체 스레드에서 약간의 시차를 두고 그래픽을 그릴 수 있습니다. `plot` 전에 이 오퍼레이션을 보내면 플러그인 그래픽까지 빠짐없이 출력 파일에 담을 수 있습니다:

```json
{"op":"plugin_wait","quiet_ms":250,"timeout_ms":5000}
```

`quiet_ms`(기본값 250, 최대 5000) 동안 어떤 플러그인도 호스트에 요청을 보내지 않을 때까지, 또는 `timeout_ms`(기본값 5000, 최대 60000)가 만료될 때까지 플러그인을 서비스합니다. 응답은 `{"ok":true,"settled":true,"waited_ms":…}`이며 시간 만료 시점까지 플러그인이 계속 작업 중이었다면 `settled`가 `false`가 됩니다. 아무 요청 없이 내부 연산만 `quiet_ms`보다 오래 수행하는 느린 플러그인은 완료된 것으로 간주될 수 있으므로 `quiet_ms`를 넉넉히 지정하세요.

플러그인이 직접 작도 완료 신호(`drawing.drawn@1`, Plugin API v104)를 보낼 수도 있습니다. 이 경우 컴퓨터 부하와 무관하게 정확한 완료 시점까지 기다리도록 플러그인 이름을 지정하세요:

```json
{"op":"plugin_wait","plugins":["opencad.example"],"timeout_ms":20000}
```

지정한 모든 플러그인이 통보받은 마지막 도면 변경 처리를 완료했다고 보고하면 즉시 종료되며 이때 `quiet_ms`는 사용되지 않습니다. 응답에는 해당 변경 버전인 `version`과 시간 초과 시 아직 응답하지 않은 플러그인 목록 `waiting`(`settled: false`)이 포함됩니다. 구버전 API용으로 제작된 플러그인은 이 완료 신호를 보내지 않습니다.

### `embed_image` — 그림 부착하기

`at:[x,y]` 위치에 도면 단위의 `width`(기본값 ≈ 픽셀/100)로 이미지를 배치합니다. 기본 모드는 래스터 데이터를 독립적인 `OLE2FRAME`(`"kind":"Ole2Frame"`)으로 도면 내부에 직접 내장(embed)합니다. `"linked":true`를 주면 외부 파일 경로를 참조하는 `RasterImage` + `ImageDefinition`(`"kind":"RasterImage"`)으로 저장하며, 이 경우 도면을 옮길 때 이미지 파일도 함께 배포해야 합니다.

#### 내장(Embedded) vs 링크(Linked) — 이미지가 깨지는 조건과 복구

기본값인 내장 모드는 이미지 바이트를 DWG **내부에** 직접 담습니다. 잃어버릴 외부 경로 자체가 없으므로 배치 후 PNG 파일이 이동·이름 변경·삭제되어 발생하는 전형적인 이미지 깨짐 문제가 원천적으로 발생하지 않습니다. 어느 컴퓨터에서 열어도 똑같이 렌더링되며 `block_define`, `wblock`, `entities_copy_to`에서도 일반 엔티티처럼 함께 이동합니다. 바코드/QR 코드 배치(SPM 흐름: 부착 → 블록화 → 플롯 → 복제)는 반드시 이 기본값을 유지해야 합니다. 의도된 두 가지 트레이드오프는 이미지 파일 크기만큼 DWG 용량이 커진다는 점과 원본 PNG가 바뀌어도 도면 속 그림은 자동 갱신되지 않는다는 점인데, 이는 곧 완전 자립형 문서라는 뜻이기도 합니다.

`"linked":true`는 경로만 보관하므로 경로 유실 위험도 그대로 남습니다. 도면을 수정하지 않고 외부 이미지만 교체해야 하는 특수한 경우에만 사용하세요. 레거시 SPM.ACAD 파일은 링크된 QR 이미지를 담고 들어올 수 있어 깨진 이미지가 발견될 수 있는데, 별도 전용 오퍼레이션 없이 다음 3단계 조합으로 깔끔하게 복구할 수 있습니다:

1. 찾기: `type:"RasterImage"`로 `query`(또는 `records` 오퍼레이션) — `detail:"full"`을 주면 정의 경로와 엔티티 `bounds`가 노출됩니다.
2. 깨진 참조를 핸들로 삭제(`entities_delete`).
3. 이전 `bounds`에서 읽은 동일한 `at`/`width`에 새 이미지를 `embed_image`(내장 모드이므로 다시는 깨지지 않음)로 재배치.

블록 정의 내부의 이미지도 블록 콘텐츠를 연 뒤 동일한 방식으로 처리할 수 있습니다(SPM 카탈로그 §5.3의 `FindAndChangeRasterImagePath`가 이 3단계에 대응).

### 텍스트 내용과 경계 상자

`TEXT`/`MTEXT` 타입 엔티티에 대한 `query`는 저장된 원본 문자열을 `value`에, 서식 코드가 제거된 순수 표시 텍스트를 `text`에 담아 반환합니다(`\A1;`이나 `\P` 같은 MTEXT 인라인 코드가 해석되고 `%%d` 형식의 TEXT 코드는 실제 기호 글리프로 변환됨). `detail:"full"`에서는 폭이 퇴화(0)된 텍스트 경계 상자를 문서화된 추정치(`높이 × 0.8 × 글자 수`)로 넓혀 반환하므로 `bounds` 기반 영역 필터를 안정적으로 사용할 수 있습니다.

또한 `summary` 이상의 상세도에서는 모든 엔티티에 자신을 참조하는 구속조건 목록인 `constraints`가 `{kind, participants, enabled, conflict, form}` 항목들로 포함됩니다. 여기서 `conflict`는 솔버가 표시한 충돌 상태(`Redundant` 또는 `Conflicting`, 정상 시 `null`)이며, `form`은 치수 구속조건의 형식(`Dynamic`/`Annotational`, 기하 구속조건은 `null`)입니다(정확한 스키마는 [`API-SPEC.md`](API-SPEC.md) 참고).

### 텍스트 전용 오퍼레이션 — 검색, 감사 및 일괄 치환

대량 텍스트 작업을 위해 `query`를 넘어서는 세 가지 전용 텍스트 오퍼레이션이 제공됩니다:

**`text_search`** (읽기): 도면 내 모든 `Text`, `MText`, `Insert` 속성 값에서 패턴을 스캔합니다. 대소문자 무시, 단어 단위 매칭, 악센트 무시 옵션을 지원하며 특정 레이어, 엔티티 타입 목록, 핸들 집합으로 범위를 좁힐 수 있습니다.

```json
{"op":"text_search","find":"CUVE","match_case":false,"whole_word":true,"ignore_accents":true}
```

**`text_audit`** (읽기): 문서를 전혀 변경하지 않는 맞춤법 검사 및 일괄 치환 사전 시뮬레이션(dry-run)입니다. 모두 선택 사항인 세 가지 분석 모드를 한 번의 호출에 조합해 사용할 수 있습니다:

| 파라미터 | 동작 |
|---|---|
| `pairs` | `[{"find":"X","replace":"Y"}, …]` — 문서를 수정하지 않고 일괄 치환을 시뮬레이션하여 변경될 내역을 보고합니다. |
| `check_terms` | `["CIRTUITS","NON TRAITE"]` — 의심스러운 오탈자/금칙어 문자열을 포함한 엔티티를 검출합니다. |
| `dictionary` | `["EAU","POMPE","VANNE"]` — 이 목록에 없는 3글자 이상의 모든 단어를 미인식 단어로 보고합니다. |
| `system_spellcheck` | `true` 지정 시 에이전트 사전과 함께(또는 단독으로) OS 네이티브 맞춤법 검사기를 사용합니다. |
| `language` | 시스템 맞춤법 검사기용 BCP-47 언어 태그(예: `"en-US"`, `"fr-FR"`, 기본값은 OS 기본 언어). |
| `suggest` | `true`(기본값)일 때 미인식 단어에 대한 추천 수정어 목록을 함께 반환합니다. |

에이전트 사전과 OS 시스템 맞춤법 검사기는 계층형 파이프라인으로 동작합니다. 에이전트 사전에 일치하는 도메인 전문 용어는 즉시 통과되고, 사전에 없는 단어(또는 사전을 전달하지 않은 경우)만 활성화된 OS 맞춤법 검사기로 전달됩니다.

플랫폼별 시스템 맞춤법 검사 백엔드:

| 플랫폼 | 백엔드 | 비고 |
|---|---|---|
| Windows 8.1+ | Win32 `ISpellChecker` COM API | 언어별 지원(설정 → 언어에서 설치된 언어팩 활용). Windows는 기본적으로 전체 대문자 단어를 건너뛰므로 ALL-CAPS 단어는 소문자로 변환해 검사합니다. |
| macOS | `NSSpellChecker` | 시스템 언어 또는 `language` 파라미터 사용 |
| Linux | Hunspell `.dic` 파일 또는 `hunspell` CLI | `/usr/share/hunspell/` 사전을 직접 읽으며 없을 경우 파이프 모드로 폴백 |

에이전트 전문 용어 사전과 시스템 맞춤법 검사를 결합한 호출 예시:

```json
{
  "op": "text_audit",
  "dictionary": ["VANNE", "CHAUDIÈRE", "POMPE"],
  "system_spellcheck": true,
  "language": "fr-FR",
  "suggest": true
}
```

응답에는 `enabled`, `available`, `backend`, `language` 필드를 담은 `system_speller` 객체와 각 단어의 `handle`, `position`, 선택적 `suggestions`를 담은 `unrecognized_words` 배열이 포함됩니다.

**`text_replace`** (실행): 단일 트랜잭션 Undo가 보장되는 실제 일괄 문자열 치환을 수행합니다. `"dry_run": true`를 추가하면 문서를 수정하거나 Undo 항목을 쌓지 않고 결과를 미리 확인할 수 있습니다.

### 스모크 테스트

`--serve` stdio 경로는 엔티티 두 개를 작도하고 `wblock`으로 내보낸 뒤 `plot`으로 출력하고 기능 광고(`capabilities`)를 확인하는 Python 블랙박스 스크립트로 검증됩니다:

```sh
python3 docs/automation/serve_smoke.py target/debug/OpenCADStudio
```

## 기능 영역 (Capability areas)

자동화 인터페이스는 CAD 자동화 클라이언트가 필요로 하는 핵심 역량 영역 — 애플리케이션 및 문서 관리, 데이터베이스 객체, 에디터 제어, 이벤트 및 플롯 출력 — 을 중심으로 체계화되어 있습니다.

## REST API (`--http`) — 일반 HTTP 클라이언트용

`OpenCADStudio --http 8090`은 동일한 헤드리스 세션을 `http://127.0.0.1:<port>/api/v1`의 리소스 중심 REST 인터페이스로 노출합니다. `curl`, Python, C# `HttpClient`, JS `fetch` 등 어떤 HTTP 클라이언트에서나 바로 사용할 수 있으며 별도 SDK나 AI 전용 의존성이 필요 없습니다. 서버는 여러 요청에 걸쳐 하나의 도면 세션을 유지하고 루프백 주소에만 바인딩하며, `GET /api/v1/openapi`(`src/rest_openapi.json` 내장)에서 기계 가독형 OpenAPI 3 명세를 제공합니다.

모든 요청에는 `Authorization: Bearer <token>` 헤더가 필요하며 그 외 요청에는 `401 {"code":"unauthorized"}`가 응답됩니다. 루프백 포트는 같은 컴퓨터의 모든 프로세스와 사용자가 공유하므로 포트 접근만으로 권한을 신뢰하지 않습니다. 기동 전에 `OCS_API_TOKEN` 환경 변수로 직접 토큰을 지정하거나 시작 시 서버가 `stderr`에 출력하는 무작위 토큰을 읽으세요. CORS 헤더는 전송하지 않으므로 일반 웹 페이지가 임의로 세션을 제어하거나 읽을 수 없습니다. 동일한 토큰이 `--serve --port`(각 JSON 줄의 `"token"` 필드)와 아래의 GUI 호스팅 채널도 함께 보호합니다.

```sh
export OCS_API_TOKEN=$(openssl rand -hex 32)
OpenCADStudio --http 8090            # 헤드리스 REST 서버 시작
curl -H "Authorization: Bearer $OCS_API_TOKEN" http://127.0.0.1:8090/api/v1/ready
```

### <a id="gui-hosted-rest-channel---http--file"></a>GUI 호스팅 REST 채널 (`--http` + 파일)

`OpenCADStudio.exe "<file>" --http 8090`은 **일반 데스크톱 에디터**를 실행하면서 바로 그 프로세스 내부에 `http://127.0.0.1:8090/api/v1` 루프백 REST 채널을 함께 호스팅합니다. 사용자가 화면에서 계속 작업하는 동안 **라이브 세션을 대상으로 전체 REST API**(생성, 이동, 플롯, 쿼리, 레코드 등)를 사용할 수 있으며, 여기에 더해 이 GUI 프로세스만 응답할 수 있는 두 가지 사용자 참여형(person-in-the-loop) 선택 기능을 제공합니다. 라우트는 헤드리스 서버와 동일한 테이블과 사용성을 공유합니다.

`GET /api/v1/state`가 활성 `document_id`를 캐시하므로 이후 변경 요청에서 호출자가 문서 ID를 매번 반복하지 않아도 현재 도면을 가리킵니다. 캐시가 오래된 경우(사용자가 다른 탭으로 전환함)에도 오류가 아니라 내부적으로 상태를 한 번 새로고침한 뒤 재시도합니다. `session_id`는 필요하지 않습니다(디스크립터 핸드셰이크가 없으며 임의 값을 보내도 제거됨). 알 수 없는 `POST` 경로는 자동화 오퍼레이션 이름으로 간주해 MCP 스타일로 포워딩하므로 모든 오퍼레이션이 동작하며, 정말 매핑되지 않는 경로만 `404 {"code":"unknown_route"}`를 응답합니다.

공통 인터페이스 위에 화면과 사용자가 있어야만 동작하는 두 가지 **사용자 참여형** 선택 API가 이 채널 전용으로 제공됩니다:

| 호출 | 목적 |
|---|---|
| `POST /api/v1/getpoint` | 사용자에게 점 하나를 클릭해 달라고 요청합니다. 사용자가 클릭(또는 Esc)할 때까지 연결이 열린 채 대기합니다. |
| `POST /api/v1/user_select` | 사용자에게 샘플 객체 집합을 선택해 달라고 요청합니다. 사용자가 Enter(또는 Esc)를 누를 때까지 연결이 열린 채 대기합니다. |

요청은 연결당 하나의 스레드로 처리되므로 대기 중인 `getpoint`/`user_select`가 다른 API 호출을 막지 않으며, 최대 30분까지 대기한 뒤 초과 시 브리지가 `response_timeout`을 응답합니다.

**`getpoint`** — `{"prompt"}`는 선택 사항입니다(명령행에 표시됨):

```json
{"ok":true,"status":"completed","result":{"point":[125.5,64.25,0.0]}}
```

도면에서의 다음 왼쪽 클릭이 일반 CAD 명령이 받는 것과 동일한 스냅 적용 월드 좌표로 응답됩니다. **Escape**(또는 `{"op":"cancel"}`)를 누르면 `{"ok":true,"status":"cancelled","result":{"cancelled":true}}`를 응답합니다. 선택이 대기 중인 동안 다른 변경 요청들은 대기(`busy`)하며, 폴링 시 `status:"running"`은 사용자가 아직 클릭하지 않았음을 뜻합니다.

**`user_select`** — 대화형 선택 샘플링입니다. 사용자가 평소 마우스 조작으로 엔티티들을 고른 뒤 **Enter**로 확정하거나 **Escape**로 취소합니다. 요청 본문은 `user_select` 오퍼레이션과 동일합니다(`type`/`layer`로 선택 인정 대상 필터링, `prompt`로 명령행 안내 문구 교체, `detail`은 `summary`/`geometry`/`full`, `clear`는 기존 선택을 비우고 새로 시작 — 모두 선택 사항):

```json
POST /api/v1/user_select
{"request_id":"sample-1","type":"LINE","prompt":"샘플 객체를 선택하세요","detail":"full","clear":true}
```

사용자가 선택하는 동안 연결이 유지되며 MCP/네이티브 호출자와 동일한 페이로드로 응답합니다:

```json
{"ok":true,"status":"completed","result":{"cancelled":false,"count":1,"ignored":0,
 "handles":["2A"],"entities":[{"handle":"2A","type":"Line","layer":"0","start":[0,0,0],"end":[10,10,0],…}]}}
```

Escape(또는 `{"op":"cancel"}`)는 `{"cancelled":true,"count":0}`과 함께 `status:"cancelled"`를 응답합니다. `type`/`layer` 필터 바깥의 객체를 고른 항목은 확정 시 선택 해제되고 `ignored` 개수에 집계됩니다.

**`get_selection` 응답** — 클라이언트가 하나의 파서를 공유할 수 있도록 `handle`/`type`/`layer`/`bounds`가 `query` 출력과 정확히 일치합니다. `text`는 MTEXT 서식이 제거된 문자열이고 `value`는 원본 문자열이며(비문자 엔티티는 둘 다 `null`), `block`/`position`은 `INSERT`의 블록 정의 이름과 삽입점을 나타냅니다(그 외 엔티티는 `null`):

```json
{"ok":true,"status":"completed","result":{"count":2,"entities":[
  {"handle":"2A","type":"LwPolyline","layer":"CUT","bounds":{"min":[0,0,0],"max":[100,50,0]},"text":null,"value":null,"block":null,"position":null},
  {"handle":"31","type":"Block Reference","layer":"TITLE","bounds":{"min":[0,0,0],"max":[420,297,0]},
   "text":null,"value":null,"block":"A3","position":[0,0,0]}]}}
```

이 읽기는 수동적(passive)이므로 현재 선택 상태를 절대 바꾸지 않으며 클라이언트가 폴링하는 동안에도 사용자는 작업을 계속할 수 있습니다.

### REST 엔드포인트 목록

| 메서드 및 경로 | 목적 |
|---|---|
| `GET  /api/v1/ready` | 버전, 세션 ID, 활성 문서 ID 확인 |
| `GET  /api/v1/state` | 전체 에디터 상태(열린 문서 목록, 선택 집합, 활성 명령, 카메라) |
| `GET  /api/v1/capabilities` | `operations`를 포함한 기능 및 컬렉션 지원 목록 광고 |
| `GET  /api/v1/openapi` | 전체 REST 인터페이스의 OpenAPI 3 명세 |
| `GET  /api/v1/documents` · `POST /api/v1/documents` | 문서 목록 조회; `{"path":…}`로 도면 열기, `{"template":…}`(`.dwt`/`.dwg` 파일, 현재 활성 도면 교체)로 템플릿에서 시작, 또는 빈 본문으로 새 무제 문서 생성(`Add()`) → **201** |
| `DELETE /api/v1/documents/{id}?discard=true` | 문서 닫기; `discard=true`는 저장되지 않은 변경을 버리고 닫으며, 생략 시 수정된 문서는 `document_dirty`로 거부됨 |
| `GET  /api/v1/entities` | 엔티티 쿼리 — `type`, `layer`, `detail`, `offset`, `limit`, `fields`, `handles`, `bounds`, `near`, `contains_point`, `intersections`(쉼표 구분) 및 `where`(JSON 인코딩된 속성 필터 배열, 예: `[{"path":"/radius","op":"gt","value":2}]`) |
| `GET  /api/v1/entities/{handle}` | 단일 엔티티 조회 (`detail:"full"`) |
| `POST /api/v1/entities` | 타입 지정 엔티티 배치 생성 → `handles`와 함께 **201** |
| `POST /api/v1/entities_set` | 고유 핸들 집합의 공통 속성을 단일 Undo 단계로 원자적 일괄 수정 |
| `DELETE /api/v1/entities?handles=a,b` | 핸들 기준 삭제 (본문 `{"handles":[…]}`도 허용) |
| `POST /api/v1/entities/transform` | 이동(`move`)/복사(`copy`)/회전(`rotate`)/축척(`scale`)/대칭(`mirror`)/배열(`array`) |
| `POST /api/v1/entities/copy-to` | 열린 다른 문서로 엔티티 복사: `{"handles":[…],"document_id":target}` → 새 핸들과 함께 **201** |
| `GET  /api/v1/entities/{h}/xdata?app=` · `PUT …/xdata/{app}` · `DELETE …/xdata/{app}` | 확장 데이터(XData) 읽기 / 교체 / 삭제 |
| `POST /api/v1/blocks` | 엔티티들로부터 블록 정의(+ `Insert` 배치); `"replace":true`는 동명 기존 정의를 먼저 교체 |
| `DELETE /api/v1/blocks/{name}` | 블록 정의 및 자식/마커 삭제; 참조 중인 블록은 `?force=true`를 주어야 참조 `INSERT`까지 함께 삭제됨 |
| `POST /api/v1/file-identity` | 문서별 고정 GUID 조회·발급 (`{"renew":true}`로 재발급) |
| `POST /api/v1/groups` | 핸들 목록으로 명명된 그룹 생성 → **201** |
| `POST /api/v1/selection-sets` · `GET /api/v1/selection-sets/{name}` | 명명된 선택 세트 저장 → **201**; 불러오기 (`?select=true` 지정 시 현재 선택 집합으로 즉시 반영) |
| `POST /api/v1/get_selection` | 현재 선택 집합의 읽기 전용 스냅샷 (위의 [GUI 호스팅 REST 채널](#gui-hosted-rest-channel---http--file) 참고) |
| `GET  /api/v1/sysvars?names=a,b` · `POST /api/v1/sysvars` | 시스템 변수 읽기(본문 `{"get":[…]}`도 가능) / 설정(`{"set":{"ltscale":2.5}}`) |
| `GET  /api/v1/layouts` | Model 및 도면 공간 배치 목록(정규 이름, 핸들, 현재 활성 여부, 탭 순서) 조회 |
| `POST /api/v1/layouts` | 활성화하지 않고 기본 페이지 설정으로 새 배치 생성 → **201** |
| `PATCH /api/v1/layouts/{name}` | `{"new_name":…}`으로 도면 공간 배치 이름 변경 |
| `DELETE /api/v1/layouts/{name}` | 도면 공간 배치 삭제 (단일 Undo 단계) |
| `POST /api/v1/layouts/{name}/activate` | Model 또는 도면 공간 배치를 현재 활성 배치로 전환 (비-Undo 뷰 상태) |
| `GET · PUT /api/v1/layouts/{name}/page-setup` | 배치의 플롯 설정(용지, 방향, 맞춤/축척, 중심, 오프셋, 영역, 윈도우, 플롯 스타일) 읽기 / 쓰기 |
| `GET /api/v1/xrefs` · `POST /api/v1/xref_{reload,unload,detach,bind,set_path,set_type}` | 최신 외부 참조 현황 조회 · 직접 참조 수명주기 변경 |
| `POST /api/v1/dgn_import` | 위치 기반 프롬프트 재생 없이 명명된 옵션으로 직접 DGN 변환 가져오기 |
| `POST /api/v1/plot` · `/api/v1/wblock` · `/api/v1/images` | PDF 내보내기(`"layout":"all","per_page":true`는 배치별 개별 PDF 생성) · DWG/DXF 내보내기(`"template"`으로 새 DB 기반 지정, `"normalize":true`로 원점 이동) · 이미지 부착 |
| `POST /api/v1/commands` | 명령줄 한 줄 실행 (`{"cmd":"LINE 0,0 10,10"}`) |
| `POST /api/v1/undo` · `/redo` · `/save` | 문서 수명주기 (`*.dwt` 경로로 `/save` 호출 시 템플릿 DWG 바이트 기록) |
| `GET  /api/v1/layers` · `/header` · `/records?collection=…` | 데이터베이스 읽기 |
| `POST /api/v1/{op}` | 모든 자동화 오퍼레이션을 위한 범용 패스스루 라우트 |

모든 배치 `{name}` 경로 세그먼트는 퍼센트 인코딩하세요(예: `Floor Plan` → `Floor%20Plan`). 이름은 대소문자 구분 없이 해석되며 응답은 정규 철자를 반환합니다(없는 이름은 `layout_missing`).

HTTP 상태 코드: 성공 시 `200`/`201`; 입력 검증 실패 `400`; 알 수 없는 라우트·핸들(`code:"entity_absent"`)·배치(`code:"layout_missing"`)·외부 참조(`code:"xref_missing"`)는 `404`; 오래된 상태(`stale_state`) 또는 GUI 필요(`gui_required`)는 `409`; 사용 중(`busy`)은 `503`입니다. 모든 실패 본문은 심볼릭 `code`와 메시지를 유지하므로 클라이언트가 코드 기반으로 분기할 수 있습니다. 서버 측 `request_id` 생성과 `stale_state` 발생 시 자동 재시도는 REST 계층 내부에서 처리되므로 호출자는 일반 HTTP 요청만 보내면 됩니다.

### `curl` 실습 예제 (Walkthrough)

```sh
# 1. 엔티티 일괄 생성 ("FRAME" 레이어가 없으면 자동 생성되며,
#    배치 전체가 단일 Undo 단계로 원자적 커밋됩니다).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/entities \
  -H "Content-Type: application/json" \
  -d '{"entities":[
        {"type":"Line","start":[0,0],"end":[100,0],"layer":"FRAME"},
        {"type":"LwPolyline","vertices":[[0,0],[100,0],[100,60],[0,60]],"closed":true},
        {"type":"Text","value":"PAGE-01","position":[10,50],"height":3.0},
        {"type":"Circle","center":[80,30],"radius":5}
      ]}'
# → 201 {"ok":true,"status":"completed","result":{"handles":["63","64","65","66"],…}}

# 2. 검증: 생성된 선 다시 조회하기.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/entities?type=Line&detail=full"
# → {"ok":true,"entities":[{"handle":"63","start":[0,0,0],"end":[100,0,0],…},…]

# 3. 원을 오른쪽으로 10 단위 이동.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/entities/transform \
  -H "Content-Type: application/json" \
  -d '{"handles":["66"],"action":"move","vector":[10,0]}'

# 4. 문자에 확장 데이터(XData) 기록 (RegApp "SPM"은 암묵적으로 자동 등록됨).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X PUT http://127.0.0.1:8090/api/v1/entities/65/xdata/SPM \
  -H "Content-Type: application/json" \
  -d '[{"code":1000,"value":"PAGE-01"},{"code":1070,"value":3}]'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/entities/65/xdata?app=SPM"

# 5. 두 프레임 선을 블록 정의 + Insert 참조로 변환.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/blocks \
  -H "Content-Type: application/json" \
  -d '{"name":"FRAME-MARK","base":[0,0,0],"handles":["63","67"]}'
# → 201 {"result":{"block":"FRAME-MARK","insert":"6B"}}

# 6. 파일 저장 및 영속성 확인.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/save \
  -H "Content-Type: application/json" -d '{"path":"C:/out/session.dwg"}'

# 7. 임의 속성으로 엔티티 필터링 (RFC 6901 포인터 및 비교 연산자).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/entities?type=Circle&detail=geometry&where=%5B%7B%22path%22%3A%22%2Fradius%22%2C%22op%22%3A%22gt%22%2C%22value%22%3A2%7D%5D"

# 8. 도면 시스템 변수 설정 및 재조회.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/sysvars \
  -H "Content-Type: application/json" -d '{"set":{"ltscale":2.5}}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/sysvars?names=ltscale,mirrtext"

# 9. 구조화된 오퍼레이션으로 시트 구성 (-LAYOUT 스크립팅 불필요).
#    생성은 배치를 자동 활성화하지 않으므로 활성화는 별도 요청으로 명시합니다.
#    경로 내 공백과 예약 문자는 퍼센트 인코딩합니다.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/layouts \
  -H "Content-Type: application/json" -d '{"name":"Floor Plan"}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/layouts/Floor%20Plan/activate \
  -H "Content-Type: application/json" -d '{}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X PUT http://127.0.0.1:8090/api/v1/layouts/Floor%20Plan/page-setup \
  -H "Content-Type: application/json" \
  -d '{"paper":"ISO_A4_(210.00_x_297.00_MM)","orientation":"landscape","fit":true,"center":true,"offset_x":5,"offset_y":5,"area":"layout"}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" http://127.0.0.1:8090/api/v1/layouts/Floor%20Plan/page-setup
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" http://127.0.0.1:8090/api/v1/layouts
# 모든 배치를 개별 PDF 파일로 플롯 (result.files에 파일별 항목 반환).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/plot \
  -H "Content-Type: application/json" \
  -d '{"path":"C:/out/plan.pdf","layout":"all","per_page":true}'

# 10. 도면을 템플릿으로 저장 (.dwt는 DWG 바이트이며 파일 잠금을 유지하지 않음) 후
#     해당 템플릿으로부터 새 도면 시작.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/save \
  -H "Content-Type: application/json" -d '{"path":"C:/out/session.dwt"}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/documents \
  -H "Content-Type: application/json" -d '{"template":"C:/out/session.dwt"}'

# 11. 두 번째 문서를 만든 뒤 문서 간 엔티티 복사.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/documents -d '{}'   # 새 문서
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/entities/copy-to \
  -H "Content-Type: application/json" \
  -d '{"handles":["63","67"],"document_id":2}'

# 12. 복사본들을 그룹으로 묶고 명명된 선택 세트로 저장한 뒤 다시 불러와 선택.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/groups \
  -H "Content-Type: application/json" -d '{"name":"FRAME","handles":["63","67"]}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/selection-sets \
  -H "Content-Type: application/json" -d '{"name":"frame-set","handles":["63","67"]}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/selection-sets/frame-set?select=true"

# 13. 저장하지 않은 변경 사항을 버리고 문서 닫기.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X DELETE "http://127.0.0.1:8090/api/v1/documents/2?discard=true"
```

생성 → 검증 → 변환 → XData → 블록 → 저장 → 재열기 → 영속성 검증 → 삭제 → Undo에 이어 `where` 필터, 시스템 변수, 구조화된 배치 목록/생성/조회/이름 변경/활성화/삭제, 페이지 설정, 퍼센트 인코딩 이름 및 페이지별 개별 플롯, `.dwt` 템플릿 저장 및 템플릿 기반 새 도면 왕복, 문서 간 복사, 그룹 및 선택 세트, 변경 무시 닫기까지의 전체 수명주기는 자동화된 블랙박스 테스트로 검증됩니다:

```sh
python3 docs/automation/rest_smoke.py target/debug/OpenCADStudio
```

## 엔티티 오퍼레이션 레퍼런스 (프로토콜 오퍼레이션)

아래는 REST 라우트들이 내부적으로 호출하는 기반 프로토콜 오퍼레이션들입니다. 모든 네이티브·웹 전송 계층(stdio `--serve`, TCP, MCP, wasm)이 동일한 이름과 의미론으로 이들을 노출합니다. 와이어 프로토콜에서 각도는 **도(degrees)** 단위이며, 점은 `[x,y]`(`z=0`) 또는 `[x,y,z]`를 받고, 핸들은 16진수 문자열입니다.

### `entities_create` — 엔티티 일괄 추가

타입이 지정된 엔티티 정의 배열로, 커밋 전 전체 항목을 먼저 검증하며 단일 Undo 단계로 기록됩니다. 존재하지 않는 `layer`는 자동 생성되어 `layers_created`에 보고됩니다.

| `type` | 필드 |
|---|---|
| `Line` | `start`, `end`, 선택적 `thickness` |
| `Circle` | `center`, `radius` (≥ 0) |
| `Arc` | `center`, `radius` (> 0), `start_angle_deg`, `end_angle_deg` |
| `Spline` | `control_points`(`degree`보다 많아야 함) 또는 `fit_points`(≥ 2), 선택적 `degree`(1–10, 기본값 3), `knots`(제어점 수 + 차수 + 1, 비감소 수열), `weights`(제어점당 양수 1개), `closed`, `periodic`, `rational`, `planar`, `linear` |
| `LwPolyline` | `vertices` (≥ 2), `closed`, 선택적 `constant_width` |
| `Point` | `location` |
| `Text` | `value`, `position`, 선택적 `height`(기본값 2.5), `rotation_deg`, `style` |
| `MText` | `value`, `position`, 선택적 `height`, `width`, `rotation_deg`, `style` |
| `Insert` | `block`(존재해야 함), `position`, 선택적 `scale`(숫자 또는 `[x,y,z]`, 0 불가), `rotation_deg`, `attributes`(`{"TAG":"value"}`; 태그는 대소문자 무관, 생략된 태그는 기본값 유지; 존재하지 않거나 상수인 태그는 거부됨) |
| `Solid` | `corners` (3개 또는 4개의 `[x,y,z]`) |
| `Hatch` | `boundary`(3개 이상의 점, 닫힌 루프), `solid` 또는 `pattern`(카탈로그 이름, 기본값 `ANSI31`), `pattern_scale`, `pattern_angle_deg` |

모든 엔티티 정의는 공통으로 `layer`와 `color`(ACI 인덱스)를 받을 수 있습니다. 응답: `{"handles":[…], "created":N, "layers_created":[…]}`. 잘못된 정의(`unknown_entity_type`, `invalid_radius`, `invalid_vertices` 등)가 하나라도 있으면 아무것도 커밋하지 않고 배치 전체를 중단합니다.

### `entities_set` — 공통 속성 원자적 일괄 수정

전달된 모든 핸들에 평탄한(flat) 속성 패치 하나를 단일 Undo 단계로 적용합니다:

```json
{"protocol":1,"op":"entities_set","request_id":"cleanup-1","document_id":1,
 "handles":["2E2","32D"],"layer":"Hranice katastru","color":"ByLayer",
 "linetype":"Continuous","linetype_scale":1.0,"invisible":false,
 "label":"Cadastral cleanup"}
```

생략된 필드는 변경되지 않으며 최소 하나 이상의 편집 필드가 필요합니다. `layer`와 명명된 `linetype`은 이미 도면에 존재해야 하며 대소문자 구분 없이 매칭됩니다. 색상은 `"ByLayer"`/`"ByBlock"`, ACI `0..256`, `{"Index":5}`, `{"Rgb":{"r":24,"g":0,"b":0}}`, 또는 `{"rgb":[24,0,0]}`을 허용합니다. 핸들은 중복이 없어야 하고 모든 대상이 존재하며 편집 가능해야 합니다. 알 수 없는 필드, 잘못된 핸들, 잠긴 레이어, 유효하지 않은 값이 있으면 히스토리를 열기 전에 요청 전체를 거부합니다.

결과는 `{requested,written,unchanged}`이며 `written`은 실제로 값이 바뀐 개수를 셉니다. 동일한 요청을 반복하면 `written:0`으로 성공하고 불필요한 Undo 항목을 만들지 않습니다. 플러그인 IPC 청크 분할 없이 한 번의 호출로 수천 개의 엔티티를 처리할 수 있으며 `label`로 단일 Undo 그룹 이름을 지정합니다. REST `POST /api/v1/entities_set` 또는 MCP `ocs_execute`로 바로 호출하세요(`-PROPERTIES`나 Python 프롬프트 스크립팅 불필요).

### `entities_delete` — 엔티티 삭제

`{"op":"entities_delete","handles":[…]}` — 모든 핸들이 존재해야 합니다(`entity_absent`가 누락된 핸들을 나열하며 아무것도 삭제되지 않음). 단일 Undo 단계로 실행되며, `result.erased`는 삭제된 객체 수를, `result.skipped`는 삭제되지 않고 남은 객체와 사유(`reason`: `locked`, `not_editable`, `sheet_viewport`)를 반환합니다. 중복 전달된 핸들은 1회로 처리됩니다.

### `clip` — 경계 기준 잘라내기

`{"op":"clip","boundary":{"rectangle":[0,0,100,100]},"keep":"inside"}`는 `CLIPBOUNDARY` 명령과 동일하게 평면상에서 형상을 잘라냅니다. `boundary`는 `rectangle` `[x1,y1,x2,y2]`, `polygon` `[[x,y],…]`, 또는 `handle`(닫힌 객체) 중 하나이며, `keep`은 `inside`(기본값), `outside`, `both` 중 하나입니다. `handles` 기본값은 현재 선택 집합(선택이 없으면 현재 공간 전체)입니다. `strict`는 어느 한 객체라도 실패하면 아무것도 변경하지 않으며, `keep_type`(기본값 `true`)은 잘린 폴리페이스 메시를 폴리페이스 메시로 유지하고, `include_invisible`(기본값 `false`)은 보이지 않는 객체도 함께 클리핑합니다.

`result.applied`는 도면 변경 여부를 알려 주고, `result.cut`은 잘린 각 객체와 조각(`pieces`)들을, `erased`·`unchanged`·`failed`(`reason` 포함, `unchanged`에도 포함)는 나머지 객체들을 나열합니다. 전체 클리핑은 단일 Undo 단계로 기록됩니다.

### `entities_transform` — 이동, 회전, 축척, 대칭, 배열

`{"op":"entities_transform","handles":[…],"action":…}` 형태이며 `action`별 파라미터는 다음과 같습니다:

- `move` / `copy` — `vector:[dx,dy(,dz)]`; `copy`는 원본을 유지하고 새 핸들을 `result.created`에 반환합니다.
- `rotate` — `center:[x,y]`, `angle_deg` (반시계 방향 양수).
- `scale` — `center`, `factor` (0이 아닌 값).
- `mirror` — `axis:[[x1,y1],[x2,y2]]` (두 점은 서로 달라야 함); 원본 유지는 선택적 `"copy":true`.
- `array` — `rows`, `columns`, `row_spacing`, `column_spacing`; `rows × columns − 1`개의 사본을 생성합니다(원본이 `0,0` 셀 위치).

`result.affected`는 대상 엔티티 수를, `result.created`는 복사/대칭 복사/배열로 새로 생성된 핸들 목록을 보고합니다.

### `xdata_set` / `xdata_get` — 확장 데이터 (XData)

`{"op":"xdata_set","handles":[…],"app":"SPM","data":[{"code":1000,"value":"PAGE-01"},{"code":1070,"value":7}]}` — 지정한 모든 핸들에서 해당 애플리케이션 레코드를 교체하고 `APPID` 심볼 테이블 항목을 암묵적으로 등록합니다. 지원 그룹 코드: `1000` 문자열, `1003` 레이어 이름, `1004` 16진수 바이트, `1005` 16진수 핸들, `1010`–`1013` `[x,y,z]`(점, 위치, 변위, 방향), `1040`/`1041`/`1042` 실수, `1070` 16비트 정수, `1071` 32비트 정수. 빈 `data` 배열(또는 생략)을 전달하면 해당 XData 레코드를 삭제합니다.

`xdata_get`은 **읽기** 오퍼레이션입니다: `{"op":"xdata_get","handles":[…],"app":"SPM"}` → `{"ok":true,"items":[{"handle":"65","xdata":{"SPM":["PAGE-01",7]}}` (`request_id`와 `document_id` 불필요).

### `block_define` / `block_delete` — 블록 정의 수명주기

```json
{"op":"block_define","name":"MARK","base":[0,0,0],"handles":["63","67"],"insert_at":[0,0,0]}
{"op":"block_define","name":"MARK","base":[0,0,0],"handles":["6C"],"replace":true}
{"op":"block_delete","name":"MARK"}
```

`BLOCK` 명령과 동일한 의미론을 따릅니다: 원본 엔티티들이 블록 정의 내부로 이동(`base` = 블록 원점 기준으로 평탄화)하고 `insert_at`(기본값 `base`)에 `Insert` 하나가 배치되므로 도면의 겉모습은 그대로 유지된 채 재사용 가능한 블록이 됩니다. 응답: `{"block":"MARK","insert":"6B"}`. 이름은 고유해야 하며 `*`로 시작할 수 없습니다. `"replace":true`는 새 정의를 만들기 전 동일한 Undo 단계 안에서 동명 기존 정의(자식, 마커, `Insert` 참조 포함)를 먼저 제거합니다(SPM 바코드 재가져오기 흐름에서 `"already exists"` 실패 없이 멱등 처리 가능).

`block_delete`는 블록 정의(자식, `Block`/`BlockEnd` 마커, 테이블 레코드)를 완전히 제거합니다. `INSERT`, 치수 스타일 화살촉 블록, 다중지시선 블록 콘텐츠 등 무언가가 아직 참조 중인 정의는 `block_referenced`로 거부됩니다. `"force":true`를 추가하면 참조 중인 `INSERT`들을 같은 Undo 단계에서 함께 삭제하고 재지정된 참조 수를 `result.references`로 알려 줍니다. `result.erased`는 해당 단계가 제거한 총 엔티티 수입니다. 없는 이름은 `block_missing`, `*` 접두사 배치 레코드·익명·Xref 정의는 `block_protected`, 현재 `BEDIT` 블록 편집기에 열려 있는 블록은 `block_in_edit`를 반환합니다. 생성된 정의는 저장/열기 왕복 후에도 유지되며 `wblock`(블록 이름 기준) 및 `entities_create`의 `Insert` 생성에서 바로 사용할 수 있습니다.

### `file_identity` — 문서별 고유 GUID

```json
{"op":"file_identity"}                     → {"identity":"<guid>","created":true}
{"op":"file_identity"}                     → {"identity":"<동일 guid>","created":false}
{"op":"file_identity","renew":true}        → {"identity":"<새 guid>","created":true}
```

최초 호출 시 발급되고 `"renew":true`일 때만 새로 고쳐지는 도면별 고정 RFC 4122 v4 GUID입니다. 원점에 높이 `0.0001`의 보이지 않는 마커 텍스트 하나를 두고 `SPMDOCUNIQUE` XData 애플리케이션에 기록하므로(SPM.ACAD의 파일 식별 방식과 동일), 저장/열기 왕복은 물론 마커를 포함한 복제본에서도 그대로 보존됩니다. `GET /api/v1/state`는 문서의 16진수 핸들 시드인 `hand_seed`도 함께 보고합니다.

### `view_focus` — GUI 세션 뷰 맞춤

```json
{"op":"view_focus","handles":["65"],"highlight":true}
```

지정한 엔티티들이 화면에 꽉 차도록 뷰를 맞추고 선택 상태로 만듭니다. 헤드리스 서버는 `code:"gui_required"`로 거부하며 REST에서는 HTTP `409`를 반환합니다.

### `dgn_import` — 프롬프트 없는 직접 DGN 변환 가져오기

```json
{"protocol":1,"op":"dgn_import","request_id":"dgn-1","document_id":1,
 "path":"draco-dgn-in-7.dgn","model":"Default","units":"Master",
 "mapping":"Standard","codepage":1250}
```

위치 기반 프롬프트 응답 없이 `-DGNIMPORT`와 동일한 변환·배치 파이프라인을 호출합니다. 모델 읽기, 변환, 새 도면 생성은 UI 스레드 밖에서 비동기로 수행되며 배치가 완료되면 오퍼레이션이 확정됩니다(대용량 파일은 먼저 `accepted`를 응답하므로 `operation`으로 폴링). 빌드가 끝나기 전에 대상 새 도면이 편집·저장·닫힌 경우에는 또 다른 새 도면에 가져오기를 열고 `state.document_id`에 그 문서 ID를 보고합니다. 빌드 도중 `cancel`을 보내면 가져오기를 폐기하고 새 도면을 빈 상태로 남깁니다. 모델 이름은 대소문자 무관하게 매칭되며 생략 시 첫 번째 디자인 모델을 선택합니다. 단위는 `Master`/`Sub`, 매핑은 `Standard`입니다(`;codepage=N` 접미사도 허용하되 명시적 숫자 `codepage`가 우선 적용). 결과에는 정규화된 `model`, `path`, 그리고 블록 정의 멤버와 후속 참조 부착을 제외한 최상위 변환 엔티티 수인 `entities`가 포함됩니다.

실패 코드는 `invalid_dgn`, `model_missing`(`available_models` 포함), `invalid_units`, `invalid_mapping`, `invalid_codepage`, `empty_dgn_model`이며, 검증은 새 탭이나 Undo 항목을 만들기 전에 완료됩니다. 대상 도면, 텍스트 노드, 중복 명명, 참조 처리 방식은 명령에 저장된 DGN 가져오기 설정을 따릅니다. REST `POST /api/v1/dgn_import` 또는 MCP `ocs_execute`를 사용하세요.

### `xrefs` / `xref_*` — 구조화된 외부 참조 수명주기 관리

```json
{"op":"xrefs"}
{"protocol":1,"op":"xref_set_type","request_id":"xr-1","document_id":1,
 "id":"8F","reference_type":"overlay"}
{"protocol":1,"op":"xref_set_path","request_id":"xr-2","document_id":1,
 "id":"8F","path_type":"relative"}
{"protocol":1,"op":"xref_reload","request_id":"xr-3","document_id":1,"id":"8F"}
```

`xrefs`는 `{count,xrefs[]}`를 반환하는 수동적 최신 읽기입니다. 각 행은 `id`, `name`, `kind`, `format`, `reference_type`, `status`, 원본 `saved_path`, `resolved_path`, `parent_id`, `nested`, `size_bytes`, `modified_unix_ms`를 노출합니다. 목록에는 직접 및 중첩 도면 Xref, 링크된 래스터 이미지, 언더레이, 포인트 클라우드가 포함되며 내장(embedded) 이미지는 외부 참조가 아니므로 제외됩니다.

6개의 엔벨로프 변경 오퍼레이션(`xref_reload`, `xref_unload`, `xref_detach`, `xref_bind`, `xref_set_path`, `xref_set_type`)은 활성 문서의 직접 참조 `id` 하나에 대해 동작하며 실제 변경 시 단일 Undo 단계를 생성합니다. `xref_set_path`는 `path` 또는 `path_type`(`full`/`relative`/`none`) 중 정확히 하나만 받으며 암묵적으로 다시 로드하지 않고 결과에 `reload_required`를 표시합니다. `xref_set_type`은 `reference_type:"attach"` 또는 `"overlay"`를 받습니다. `xref_unload`는 언로드 상태가 `session_only`인지 보고하고, `xref_bind`는 로컬 `block` 이름과 `unremapped` 개수를 보고합니다. 변경 없는 경로·타입·언로드 반복 호출은 히스토리를 생성하지 않습니다.

중첩 행은 읽기 전용(`xref_nested_read_only`)이고, 알 수 없는 ID는 `xref_missing`, 지원하지 않는 종류/동작 조합은 `xref_kind_unsupported`를 반환합니다. 오탈자 필드는 네이티브/REST에서 `unknown_xref_field`로, MCP 사전 검증에서는 도구 검증 오류로 거부됩니다. 다시 로드에 실패해도 기존 콘텐츠는 보존되며 진단 정보가 함께 반환됩니다. DWG/DXF Xref는 다시 로드·바인드·타입 변경을 모두 지원하며, 래스터 다시 로드나 비-DWG 바인드/타입 변경은 명시적으로 거부됩니다. 최종 `INSERT` 실패 시 원자적 롤백이 보장될 때까지 구조화된 신규 부착 오퍼레이션은 노출하지 않으므로 참조 생성에는 `XATTACH` 명령을 사용한 뒤 위 오퍼레이션들로 관리하세요. REST는 `GET /api/v1/xrefs` 및 `POST /api/v1/{operation}`, MCP는 `ocs_read` 및 `ocs_execute`를 사용합니다.

### `action` — UI 토글 및 열린 대화상자 제어

```json
{"op":"action","name":"grid","value":"on"}
```

UI 토글은 이름으로 제어하며, 열려 있는 가져오기 대화상자는 필드 단위로 제어합니다. 예를 들어 DGN 가져오기 창은 `dgn_import_dialog` 이름에 `value="path=<file>"`, `"model=<index>"`, `"target=new|current"`, `"conflict=prefix|ignore"`, `"units=master|sub"`, `"explode=on|off"`, `"code_page=<windows page>"`(예: 기본 `1252`, 중부유럽 `1250`, Shift-JIS `932`, UTF-8 `65001`), `"references=translate|ignore|underlay"`, `"existing=prompt|overwrite|keep"`, `"mapping=layer|linetype|lineweight|color"`를 설정한 뒤 `"ok"`로 가져오거나 `"cancel"`로 취소합니다(먼저 `DGNIMPORT` 등으로 창이 열려 있어야 함).

## 문서, 시트 및 조직화 오퍼레이션 (프로토콜 오퍼레이션)

엔티티 오퍼레이션과 동일한 엔벨로프 규칙(`protocol:1`, 호출자 생성 `request_id`, `document_id` 지정, 단일 Undo 단계)을 따르며 각도는 모두 **도(degrees)** 단위입니다.

### `close` — 문서 닫기

```json
{"protocol":1,"op":"close","request_id":"cl-1","document_id":1,"discard":true}
```

지정한 문서를 닫습니다. 저장되지 않은 변경 사항이 있는 문서는 `"discard":true`를 주지 않으면 `code:"document_dirty"`로 거부되며, 없는 문서 ID는 `document_closed`를 반환합니다. 마지막 탭을 닫으면 빈 새 도면 탭으로 대체되므로 세션에는 항상 최소 하나의 문서가 유지됩니다. `result.closed`가 결과를 보고합니다. `activate`, `close`, `entities_copy_to`는 활성 문서 제한이 면제되어 열려 있는 어떤 문서든 직접 지정할 수 있습니다.

### `sysvar` — 시스템 변수 읽기 및 쓰기

```json
{"protocol":1,"op":"sysvar","request_id":"sv-1","document_id":1,"set":{"ltscale":2.5,"clayer":"Walls"}}
{"protocol":1,"op":"sysvar","request_id":"sv-2","document_id":1,"get":["ltscale","extmax"]}
```

`set`은 `이름 → 값` JSON 객체를 원자적으로 적용합니다(알 수 없는 이름은 `unknown_sysvar`, 잘못된 값은 `invalid_sysvar_value`로 부분 적용 없이 전체 거부). `get`(목록 생략 시 읽을 수 있는 모든 변수 반환)은 `result.values`를 반환합니다:

| 변수 | 의미 | 쓰기 가능 |
|---|---|---|
| `ltscale` | 전역 선종류 축척 (양수) | ✓ |
| `celtscale` | 현재 엔티티 선종류 축척 | ✓ |
| `clayer` | 현재 레이어 (존재해야 함) | ✓ |
| `ctextstyle` | 현재 문자 스타일 (존재해야 함) | ✓ |
| `textsize` | 기본 문자 높이 | ✓ |
| `filletrad` | 모깎기(Fillet) 반지름 (≥ 0) | ✓ |
| `mirrtext` | 대칭 시 문자 반전 플래그 (`0`/`1`) | ✓ |
| `insunits` | 삽입 단위 (정수) | ✓ |
| `osmode` | 객체 스냅 비트마스크 (정수) | ✓ |
| `pdmode` / `pdsize` | 점 표시 모양 / 크기 | ✓ |
| `extmin` / `extmax` | 모델 공간 범위 `[x,y,z]` | 읽기 전용 |
| `constraintstatus` | 활성 공간의 구속 상태: `{scope, constraint_count, enabled_count, dof}` | 읽기 전용 |

### 배치(Layouts) 및 페이지 설정

`-LAYOUT` 명령줄 스크립팅 대신 구조화된 배치 오퍼레이션을 사용하세요. 생성은 기본 페이지 설정, 시트 뷰포트, 그리고 `LAYOUTCREATEVIEWPORT`가 켜져 있을 때의 초기 모델 뷰포트를 추가하지만 의도적으로 새 배치를 **자동 활성화하지 않습니다**. 새 시트를 현재 활성 상태로 만들려면 `layout_create` 뒤에 `layout_activate`를 조합하세요:

```json
{"op":"layouts"}
{"protocol":1,"op":"layout_create","request_id":"lc-1","document_id":1,"name":"PLAN"}
{"protocol":1,"op":"layout_activate","request_id":"la-1","document_id":1,"name":"plan"}
{"protocol":1,"op":"page_setup_set","request_id":"ps-1","document_id":1,"layout":"PLAN",
 "paper":"ISO_A4_(210.00_x_297.00_MM)","orientation":"landscape","scale":"1:100","center":true,
 "offset_x":12.5,"offset_y":-4.0,"area":"window","window":[0,0,210,297],"plot_style":"monochrome.ctb"}
{"op":"page_setup_get","layout":"PLAN"}
{"protocol":1,"op":"layout_rename","request_id":"lr-1","document_id":1,"name":"PLAN","new_name":"Floor Plan"}
{"protocol":1,"op":"layout_delete","request_id":"ld-1","document_id":1,"name":"floor plan"}
```

수동적 읽기인 `layouts`는 `current`, `count`, `layouts[]`(각 항목에 `name`, `handle`, `current`, `model`, `tab_order`)를 반환합니다. `page_setup_get`은 정규 `layout` 이름과 `initialized`, `paper`, `paper_width_mm`, `paper_height_mm`, `rotation`, `orientation`, `scale`(`numerator`, `denominator`, `fit`), `center`, `plot_style`, `area`, `view`, `window`, `offset_x`, `offset_y`를 담은 `page_setup`을 반환합니다.

`page_setup_set`은 명시한 필드만 갱신하고 나머지 필드는 기존 저장 값을 그대로 유지합니다. 예를 들어 `offset_x`/`offset_y`(mm), `area`, `window`가 그대로 반영되며 용지 방향만 바꾸는 업데이트도 나머지 설정을 보존합니다. `paper`는 용지 카탈로그에서 조회하고, 크기는 `"fit":true` 또는 `"1:100"` 같은 양수 비율 `"scale":"용지:도면"`을 사용합니다. 방향은 용지 고유의 기본 방향을 고려해 계산됩니다. `area:"window"`는 모든 전송 계층에서 유한하고 양수 크기를 가진 `window`를 요구합니다. 초기 뷰포트 생성은 언제나 Undo 가능한 생성/페이지 설정 쓰기에 속하며 활성화(`layout_activate`) 시에는 엔티티가 생성되지 않습니다. 저장된 페이지 설정은 `plot`에서 해당 필드를 생략했을 때 기본값으로 사용됩니다.

배치 이름은 대소문자를 구분하지 않고 매칭되며 응답은 정규 철자를 돌려줍니다. 없는 이름은 `layout_missing`, 중복 이름은 `layout_exists`, 빈 이름이나 빈 `new_name`은 `name_required`, 금지 문자나 길이 초과는 `invalid_layout_name`입니다. `Model`은 `layouts`에 표시되고 활성화할 수 있지만 이름 변경이나 삭제는 `layout_protected`를 반환합니다. 이름 변경과 삭제는 각각 단일 Undo 단계를 만들며, 활성화는 비-Undo 뷰 상태 변경이고, 두 읽기는 수동적입니다.

MCP에서는 `ocs_read`로 `op:"layouts"` 및 `op:"page_setup_get"`(`parameters.layout`)을 호출하고 변경은 `ocs_execute`를 사용합니다.

### 템플릿 — `.dwt`에서 시작 및 `.dwt`로 저장

```json
{"protocol":1,"op":"new","request_id":"nt-1","template":"C:/tpl/base.dwt"}
{"protocol":1,"op":"wblock","request_id":"wb-1","document_id":1,"path":"C:/out/x.dxf","handles":["2A"],"template":"C:/tpl/base.dwg"}
```

`"template"`을 지정한 `new`는 `.dwg`/`.dxf`/`.dwt` 파일로부터 무제(untitled) 새 도면을 시작합니다. 심볼 테이블, 스타일, 엔티티를 템플릿에서 가져오되 원본 파일 경로는 유지하지 않습니다(`result.total`이 가져온 엔티티 수를 집계). `.dwt` 파일은 **DWG 바이트** 그 자체로, 동일한 바이너리 DWG 라이터가 숨김 임시 파일에 기록한 뒤 원자적으로 이름을 변경해 배치하므로 대상 파일에 잠금이 남지 않고 반쯤 기록된 깨진 템플릿이 생길 수 없습니다. `"template"`을 지정한 `wblock`은 원본 도면 대신 템플릿의 테이블과 스타일을 내보낼 데이터베이스의 기반으로 삼습니다.

### `entities_copy_to` — 다른 열린 문서로 엔티티 복사

```json
{"protocol":1,"op":"entities_copy_to","request_id":"cp-1","document_id":2,"handles":["2A","31"]}
```

현재 활성 문서의 엔티티들을 `document_id`로 지정한 열린 대상 문서로 복사합니다. 모든 핸들이 원본에 존재해야 하고(`entity_absent`), 대상 문서가 열려 있어야 합니다(`document_closed`). 대화형 복사 시 함께 따라가는 모든 종속 항목(필요한 레이어·선종류·스타일 레코드, 그리고 복사된 참조의 블록 정의와 하위 객체 그래프 전체)이 전이적으로 함께 복사됩니다. 원본 도면 자체에도 정의가 없던 끊어진 참조는 도면 로드 시와 마찬가지로 끊어진 참조로 남으며 `audit`이 이를 보고합니다. `result.created`는 대상 문서에 생성된 새 핸들 목록을, `result.count`는 개수를 반환합니다. 빈 `POST /documents`(REST)와 결합하면 다중 문서 조립 워크플로를 구성할 수 있습니다.

### `group_create` — 명명된 그룹 생성

```json
{"protocol":1,"op":"group_create","request_id":"g-1","document_id":1,"name":"FRAME","handles":["2A","31"]}
```

존재하는 핸들들(누락 시 `entity_absent`) 위에 명명된 그룹을 생성하고 `result`에 `group` 이름과 그룹 객체 `handle`을 반환합니다.

### `selection_set_save` / `selection_set_load` — 선택 세트 저장 및 재사용

```json
{"protocol":1,"op":"selection_set_save","request_id":"s-1","document_id":1,"name":"frame-set","handles":["2A","31"]}
{"protocol":1,"op":"selection_set_load","request_id":"s-2","document_id":1,"name":"frame-set","select":false}
```

명명된 선택 세트는 도면 내부(`OCS_NAMED_SELECTIONS` 딕셔너리)에 저장되므로 파일을 다시 열어도 유지되며 `NAMEDSEL` 명령이 다루는 세트와 동일합니다. `save`는 도면에 존재하는 객체 핸들들을 단일 Undo 단계로 저장하고(`count` 반환) 대소문자 구분 없이 이미 존재하는 이름은 덮어씁니다(잘못된 이름은 `invalid_value`, 유효 핸들이 없으면 `entity_absent`). `load`는 대소문자 구분 없이 세트를 찾아 반환하며 `"select":true`(기본값)일 때 현재 선택 집합으로도 즉시 반영합니다(`result.selected`, 없는 이름은 `selection_set_missing`).

### `user_select` — 화면 앞 사용자에게 엔티티 선택 요청

```json
{"protocol":1,"op":"user_select","request_id":"us-1","document_id":1,"type":"CIRCLE","layer":"Equipment","prompt":"장비 원들을 선택하세요","detail":"full","clear":true}
```

GUI를 조작 중인 사용자에게 화면 제어권을 넘깁니다. 사용자가 평소 제스처로 엔티티를 고른 뒤 **Enter로 확정하거나 Escape로 취소**할 때까지 폴링 호출자는 `status:"running"`을 보게 되며 다른 변경 요청들은 대기합니다. 따라서 `running`을 멈춤(hang)이 아닌 "사용자가 아직 고르는 중"으로 처리하세요. 확정 시 `result`에 `cancelled:false`, 선택된 `handles`, 그리고 `detail`(`summary`, `geometry`, 기본값 `full`) 수준에 맞춘 `entities`가 반환됩니다. Escape는 빈 목록과 `cancelled:true`를, 아무것도 고르지 않고 바로 Enter를 누르면 빈 응답을 돌려줍니다.

선택적 필터 `type` / `layer`는 사용자의 마우스 클릭 자체를 막지 않고 **최종 응답 시점에** 필터 바깥 객체를 선택 해제해 `result.ignored`에 집계합니다. `prompt`는 화면 안내 문구를 교체하고 `clear`(기본값 `true`)는 빈 선택에서 시작합니다. 데스크톱 GUI가 필수이며 헤드리스 `--http`/`--serve` 세션은 `gui_required`를 반환합니다.

### `plot` 배치별 개별 PDF 출력 (`per_page`)

`{"op":"plot", …, "layout":"all","per_page":true}`는 하나의 다중 페이지 PDF 대신 **배치당 PDF 파일 하나씩**을 생성하고 배치별 파일 항목 배열인 `result.files`(`[{path,…},…]`)를 반환하여 시트 단위 개별 납품에 바로 사용할 수 있게 합니다. `per_page`를 생략하면 `{path, pages, page_sizes}` 형식을 유지합니다.

### `query`의 `where` — 속성 필터

```json
{"op":"query","type":"Circle","detail":"geometry",
 "where":[{"path":"/radius","op":"gt","value":2},{"path":"/layer","op":"eq","value":"Walls"}]}
```

`where`는 반환되는 엔티티 JSON 구조에 대해 RFC 6901 JSON Pointer 경로로 쿼리 결과를 필터링합니다. `/layer`는 모든 `detail`에서 동작하고, `/radius` 같은 기하 필드는 `detail:"geometry"`에서, `/properties/common/color/Index` 같은 직렬화 필드는 `detail:"full"`에서 동작합니다(`/common/layer` 같은 레거시 원시 속성 경로도 폴백으로 계속 지원). 지원 연산자는 `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `contains`, `starts_with`, `ends_with`, `in`, `exists`, `not_exists`이며 AND로 결합되고 엔티티 검사 전에 사전 검증됩니다. 동일한 필터를 REST `GET /entities?where=<json-encoded>`에서도 사용할 수 있습니다. 해치 쿼리는 경계를 다시 읽을 수 있도록 `properties` 아래에 루프 정의를 노출합니다.
