# OpenCADStudio 자동화 API — 통합 명세서 (Specification)

명세 버전 **1.1** · API 프로토콜 **1** · 포크 빌드 `2026.41` 이상 적용 (§3.5 및 §6.12를 제외한 모든 항목은 `2026.40`부터 적용).

이 문서는 OpenCADStudio 자동화 API의 완결된 단일 참조 명세서입니다. 클라이언트에 필요한 모든 사항 — 표기 규칙, 전송 계층, 오퍼레이션 카탈로그, 입력 검증 규칙, 오류 코드, 실전 예제 — 이 여기에 정리되어 있습니다. 본 API는 전송 계층에 독립적(transport-neutral)입니다. 단일 오퍼레이션 디스패처가 모든 클라이언트를 처리하므로 요청이 로컬 HTTP 포트, stdio 파이프, TCP 소켓, AI 도구(MCP) 세션 중 어느 경로로 도착하더라도 완전히 동일한 의미론으로 실행됩니다.

MCP 세션 연결 설정과 단계별 REST 실습 가이드는 [`docs/ko/automation/README.md`](README.md)에 수록되어 있으므로 본 문서에서는 중복 서술 대신 링크로 연결합니다.

---

## 1. 개요 (Overview)

| 개념 | 의미 |
|---|---|
| **세션 (Session)** | 실행 중인 에디터 프로세스 하나. 고유 세션 ID, 이벤트 커서, 1개 이상의 열린 문서를 소유합니다. |
| **문서 (Document)** | 도면 하나(탭 하나). 고정된 `document_id`로 식별되며 한 시점에 정확히 하나의 문서만 **활성(active)** 상태입니다. |
| **핸들 (Handle)** | 모든 데이터베이스 객체의 고유 식별자인 16진수 문자열(예: `"2A"`). 저장 후 다시 열어도 변하지 않으며 모든 읽기, 수정, 삭제, 복제 오퍼레이션의 기본 키로 사용됩니다. |
| **오퍼레이션 (Operation)** | 하나의 원자적 실행 단위. 데이터 변경 오퍼레이션은 뷰 상태 변경으로 명시된 경우를 제외하면 모두 실행 취소(Undo) 가능하며, 읽기 오퍼레이션은 상태를 전혀 바꾸지 않는 수동적(passive) 연산입니다. 거부된 요청은 아무것도 변경하지 않습니다. |
| **엔벨로프 (Envelope)** | 변경 요청 래퍼: `"protocol":1`, 호출자가 생성한 `request_id`, 편집 대상 `document_id`로 구성됩니다. |
| **픽 (Pick)** | 사용자 참여형(human-in-the-loop) 오퍼레이션(`user_select`, `getpoint`, §6.12): 화면 앞의 *사용자*가 응답할 때까지 오퍼레이션이 대기(pending) 상태로 유지됩니다. |

우선순위 순 핵심 설계 원칙:

1. **멱등성 (Idempotency)** — *동일한* `request_id`로 다시 전송된 변경 요청은 두 번 실행되는 대신 캐시된 이전 결과를 그대로 반환합니다. 논리적 작업마다 새 `request_id`(128바이트 이하)를 하나 생성하고, 타임아웃 이후 동일 요청을 재시도할 때만 재사용하세요.
2. **낙관적 상태 동기화 (Optimistic state)** — 먼저 `state`를 읽고 변경 요청에 `document_id`(및 보유 중인 경우 `revision`/`geometry_revision`)를 담아 보내세요. 재시도 가능 집합(§5.2)에 속하는 코드로 거부되었다면 "내 스냅샷이 뒤처졌다"는 뜻이므로 상태를 새로고침한 뒤 재시도하세요.
3. **원자성 (Atomicity)** — 모든 변경은 전부 반영되거나 전혀 반영되지 않습니다(all-or-nothing). 문서 데이터 변경은 정확히 하나의 실행 취소(Undo) 단계를 생성하며, `layout_activate` 같은 예외만 비-Undo 뷰 상태를 바꿉니다. 다단계 트랜잭션은 클라이언트의 `batch` 오퍼레이션 또는 고정된 `revision`/트랜잭션에 대한 연속 오퍼레이션으로 구성합니다.
4. **기하 연산은 엔진 내부에서 수행 (Geometry stays in the engine)** — 길이·면적 측정, 점 포함 여부, 곡선 교차점, 거리 순위 계산은 내장 기하 커널이 수행하므로 클라이언트가 외부에서 재구현할 필요가 없습니다.

---

## 2. 표기 및 단위 규칙 (Conventions)

| 항목 | 규약 |
|---|---|
| 각도 (Angles) | 와이어 상에서 항상 **도(degrees)** 단위, 반시계 방향이 양수 (`rotation_deg`, `angle_deg`, `start_angle_deg`, `end_angle_deg`) |
| 점 좌표 (Points) | `[x, y]`(`z = 0`) 또는 `[x, y, z]`, 월드 좌표계(WCS). 대화형 `input`은 추가로 `"space":"ucs"` / `"relative"`를 허용 |
| 거리 및 크기 | 도면 단위 (단, `paper_width_mm`처럼 도면 공간 용지 필드임이 명시된 경우에만 밀리미터 단위) |
| 색상 (Colors) | 정수 인덱스 `1–255`(`1` 빨강 … `7` 흰색), `256` ByLayer, `0` ByBlock; 명시된 오퍼레이션에서는 트루컬러 RGB도 허용 |
| 핸들 (Handles) | 대소문자 무관 16진수 문자열 (`0x` 접두사 불필요) |
| 이름 (Names) | 레이어 / 블록 / 스타일 / 배치 이름은 대소문자 구분 없이 고유해야 하며 `*` 접두사 이름은 시스템 예약됨 |
| 불리언 (Booleans) | JSON `true` / `false` |
| 템플릿 (Templates) | `*.dwt` 파일은 DWG 바이트로 읽고 기록됨 (동일한 컨테이너에 확장자만 템플릿) |
| 용지 크기 | 카탈로그 이름, 예: `"ISO_A4_(210.00_x_297.00_MM)"` (결과에는 정규 이름이 반환됨) |
| 플롯 축척 | `"fit"` 또는 `"1:100"` 형식의 `"용지:도면"` 양수 비율 |

---

## 3. 전송 계층 (Transports)

모든 전송 계층은 동일한 내부 디스패처와 통신하므로 클라이언트 환경에 맞는 하나를 선택하면 됩니다. REST와 MCP는 전체 인터페이스를 광고하며 런타임 기능 감지는 `capabilities`(§4)를 사용합니다.

### 3.1 HTTP REST — 헤드리스 (`--http <port>`)

`OpenCADStudio --http 8090`은 `http://127.0.0.1:<port>/api/v1`에서 리소스 중심 REST 인터페이스 뒤에 창 없는 전용 세션을 구동합니다(루프백 전용 바인딩, JSON 본문, 연결당 요청 1개, CORS 헤더 미전송). 전체 인터페이스의 기계 가독형 OpenAPI 3 명세는 `GET /api/v1/openapi`에서 제공됩니다.

모든 요청은 `Authorization: Bearer <token>` 헤더를 포함해야 합니다. 실행 시 `OCS_API_TOKEN` 환경 변수를 지정했으면 그 값을, 그렇지 않으면 시작 시 `stderr`에 출력된 무작위 토큰을 사용합니다. 토큰이 없거나 틀린 요청에는 **401** `{"code":"unauthorized"}`가 반환됩니다. 루프백 포트는 머신 내 모든 프로세스와 사용자가 공유하므로 포트 자체는 인증 수단이 아닙니다.

| HTTP 상태 | 의미 |
|---|---|
| `200` | 성공 (읽기 또는 갱신) |
| `201` | 리소스 생성됨 (문서, 엔티티, 블록, 그룹, 선택 세트, 배치) |
| `400` | 입력 검증 실패, 잘못된 `Content-Length`, 또는 유효하지 않은 UTF-8 퍼센트 인코딩 — 본문에 심볼릭 `code`와 메시지 유지 |
| `401` | Bearer 토큰 누락 또는 불일치 (`code:"unauthorized"`) |
| `404` | 알 수 없는 라우트, 없는 핸들 (`code:"entity_absent"`), 또는 없는 배치 (`code:"layout_missing"`) |
| `409` | 상태 충돌 (`stale_state`, `document_not_active`) 또는 GUI 창 필요 (`gui_required`) |
| `413` | 요청 본문이 `MAX_BODY`(`16 MiB`) 초과 |
| `431` | 요청 줄 또는 헤더가 크기/개수 상한 초과 |
| `501` | 지원하지 않는 HTTP 프레이밍 (`Transfer-Encoding`) |
| `503` | 디스패처 사용 중, 또는 대화형/장시간 요청(`getpoint`, `user_select`, `plot`, `open`, `save`, `capture`) 4개가 이미 대기 중 |

REST 계층은 서버 측에서 `request_id`를 자동 생성하고 활성 `document_id`를 캐시하며 재시도 가능 거부 시 1회 자동 재시도하므로 일반 HTTP 클라이언트는 엔벨로프 상태를 직접 관리할 필요가 없습니다. 고급 클라이언트는 `/api/v1/{op}`에 명시적 본문을 `POST`하여 모든 오퍼레이션(대기 중 작업 폴링용 `operation` 및 `cancel` 포함)을 직접 호출할 수 있습니다.

연결은 각각 전용 스레드에서 처리되므로 느린 작업(`plot`, 대용량 도면 열기)이나 연결 후 멈춘 클라이언트가 다른 호출자의 소켓을 막지 않습니다. 단, 오퍼레이션 실행 자체는 전용 세션 위에서 한 번에 하나씩 직렬로 수행되므로(모든 전송 계층 공통 단일 디스패처) 동시 연결은 병렬 변경이 아닌 응답성을 보장합니다. **15초** 동안 아무 데이터도 보내지 않는 연결은 종료됩니다.

### 3.2 HTTP REST — GUI 호스팅 (`--http <port>` **+ 도면 파일**)

`OpenCADStudio.exe "<file>" --http 8090`은 **일반 에디터 창**을 띄우고 바로 그 프로세스 안에서 사용자가 작업 중인 도면을 대상으로 동일한 REST 인터페이스를 호스팅합니다. 동일한 라우트와 의미론에 더해 이 프로세스가 소유한 창이 필요한 §6.12의 사용자 참여형 픽(Pick)이 활성화됩니다. 알아 둘 차이점:

- `GET /state`가 서버 측 `document_id` 캐시를 초기화하므로 이후 변경 요청에서 문서 ID를 반복하지 않아도 라이브 도면에 적용됩니다. 사용자가 탭을 전환해 캐시가 오래된 경우에도 오류 대신 상태 새로고침 후 1회 자동 재시도합니다.
- `session_id`는 불필요합니다(디스크립터 핸드셰이크가 없으며 임의 값은 제거됨).
- 연결당 스레드 1개: 대기 중인 픽이 다른 호출을 블로킹하지 않습니다. 픽은 최대 **30분**까지 대기할 수 있으며, 그 외 오퍼레이션은 **300초** 이내에 응답하지 못하면 `response_timeout`을 반환합니다.
- 대기 중인 픽은 자신의 HTTP 연결을 감시합니다. 클라이언트가 연결을 끊는 순간(자체 타임아웃, 크래시, 프로브 강제 종료) 대기 중이던 픽을 `cancel`로 자동 철회하여 채널을 즉시 비우므로, 사용자가 Esc를 누를 때까지 다음 픽이 `interactive_pending`으로 막히는 일이 없습니다. 30분 상한이 만료될 때도 동일하게 자동 철회됩니다.
- 모든 픽은 상태 변화마다(시작, 연결 종료로 인한 취소, 완료) `stderr`에 `[pick] <op> <request_id>` 로그 줄을 남기므로 클라이언트 로그와 줄 단위로 교차 대조할 수 있습니다.
- 알 수 없는 `POST` 경로는 오퍼레이션 호출로 간주해 포워딩하며(`operation` 폴링 및 `cancel` 철회 포함), 매핑되지 않는 경로만 `404 {"code":"unknown_route"}`를 반환합니다.
- §3.1과 동일한 Bearer 토큰이 모든 요청에 필요합니다.

### 3.3 stdio JSONL (`--serve`)

`stdin`/`stdout`을 통해 한 줄에 JSON 값 하나씩을 교환합니다. `stdout`의 **첫 번째 줄**은 준비 완료 인사말인 `{"ok":true,"ready":true,"version":"…","session_id":"…"}`이며, 이후 모든 줄은 1:1 요청/응답 쌍입니다(레거시 읽기는 엔벨로프 불필요, 변경은 §1의 엔벨로프 사용).

### 3.4 TCP (`--serve --port N`)

`127.0.0.1:<N>` 위에서 §3.3과 동일한 JSONL 프로토콜을 제공하며 최대 8개의 동시 연결을 허용합니다(연결당 유휴/읽기 기한 15초; 세션 내 오퍼레이션 실행은 직렬). 모든 요청 줄에는 `"token":"<token>"`(§3.1의 토큰)이 포함되어야 하며, 누락된 줄에는 `{"ok":false,"code":"unauthorized"}`를 응답하고 연결을 닫습니다.

### 3.5 AI 도구 세션 (`--mcp`)

JSON Schema로 인자가 기술된 20개 도구를 노출합니다. 4개는 범용 파사드 도구(`ocs_sessions`, `ocs_read`, §6의 57개 변경 오퍼레이션을 모두 포괄하는 `ocs_execute`, `ocs_capture`)이며, 16개는 동일 오퍼레이션 경로 위의 인텐트 도구(`ocs_inspect`, `ocs_query`, `ocs_find_text`, `ocs_audit`, `ocs_commands`, `ocs_measure`, `ocs_render`, `ocs_run`, `ocs_new`, `ocs_open`, `ocs_save`, `ocs_save_verified`, `ocs_select`, `ocs_cancel`, `ocs_undo`, `ocs_redo`)입니다.

인텐트 도구는 오퍼레이션 인자를 직접 노출합니다. 세션이 하나뿐일 때는 `ocs_session_id`를 생략할 수 있으며 여러 세션을 구분할 때만 필수입니다. 실행 계열 인텐트 도구는 `request_id`를 선택 사항으로 두되 호출자가 전달한 값은 그대로 통과시키므로 안전한 재시도에는 고유 ID를 직접 전달해 재사용하세요(자동 생성 ID는 자율 재시도의 안전성을 보장하지 않음). `ocs_run`은 `command`를 오퍼레이션의 `cmd`로 매핑하며, `ocs_render`는 `view: "extents"`를 기본값으로 캡처 동작을 재사용합니다. 세션 탐색, 멱등성, 검증, 태스크 동작, 기능 광고는 파사드 경로와 완전히 동일합니다. 설정 방법은 [`README.md`](README.md)의 MCP 섹션을 참고하세요.

### 3.6 HTTP 기반 AI 도구 세션 (`--mcp --http [HOST:]PORT`)

§3.5 서버를 Streamable HTTP(MCP `2025-06-18`)로 제공합니다. 각 `POST /mcp`는 `application/json`으로 JSON-RPC 메시지 하나를 전달하고 JSON-RPC 메시지 하나(`200`)를 응답받으며, 알림·클라이언트 응답·`notifications/cancelled`로 철회된 요청에는 본문 없는 `202`가 반환됩니다. `Accept: text/event-stream`을 담은 `GET /mcp`는 서버→클라이언트 이벤트 스트림을 열어 대기 중인 알림(태스크 진행률, 로그 줄)을 세션별 이벤트 ID가 붙은 SSE `message` 프레임으로 전달하며, 세션당 최대 256개의 이력을 보관하므로 `Last-Event-ID`와 함께 재연결하면 누락된 알림을 다시 받을 수 있습니다. 메시지는 stdio와 동일한 루프에서 도착 순서대로 직렬 처리되며 한 프로세스가 하나의 MCP 세션입니다.

| 검증 규칙 | 위반 시 응답 |
|---|---|
| 단독 `PORT`(또는 호스트 `localhost`)는 `127.0.0.1`에서 수신. 그 외 주소는 최소 32자 이상의 `OCS_MCP_TOKEN` 필수. | 서버 기동 거부 (종료 코드 `2`) |
| `Host` 헤더는 `localhost`, `127.0.0.1`, `::1`, 수신 주소(`0.0.0.0`/`::` 제외), 또는 `OCS_MCP_HOSTS`(쉼표 구분) 내 이름 중 하나와 정확히 일치해야 함. | `403` |
| `Origin` 헤더가 있을 경우 `OCS_MCP_ORIGINS`(쉼표 구분)에 등록된 오리진이어야 함. | `403` |
| `OCS_MCP_TOKEN`이 설정된 경우 모든 주소에서 정확히 하나의 `Authorization: Bearer <token>`을 상수 시간 비교로 검증. `OCS_MCP_TOKEN_FILE` 지정 시 우선 적용되며 파일 `mtime` 변경 시 재시작 없이 토큰 자동 갱신. | `WWW-Authenticate: Bearer`와 함께 `401` |
| 메서드는 `POST`(이벤트 스트림은 `Accept: text/event-stream`을 가진 `GET`), 경로는 `/mcp`(또는 `/`). | `Allow: POST`와 함께 `405`; `404` |
| `Content-Type: application/json`; 단일 `Content-Length` 필수, 청크 본문 불가, 최대 16 MiB. | `415`; `411`; `413` |
| 본문이 유효한 JSON이어야 함. | JSON-RPC 파싱 오류(`-32700`)를 담은 `400` |

검증은 위 순서대로 실행되므로 `Host`, `Origin`, 토큰을 통과하지 못한 클라이언트는 내부 정보를 전혀 알 수 없습니다(읽기 자체가 불가능한 잘못된 요청 줄·헤더·`Content-Length`만 그 전에 `400` 또는 `431` 반환). 동시에 최대 8개 연결을 처리하며 요청 줄·헤더는 5초 이내(한 줄 최대 8 KiB, 전체 최대 64 KiB, 초과 시 `431`), 본문은 15초 이내에 도착해야 합니다.

### 3.7 관리 모드 (`OPENAEC_BEHEERD=1`)

`OPENAEC_BEHEERD=1`이 설정되면 §3.5/§3.6 서버는 에이전트가 지정하는 모든 파일을 작업 폴더 `OPENAEC_MAP` 내부로 제한합니다. 어댑터는 에디터 도달 전에 모든 `ocs_read`·`ocs_execute` 요청(인텐트 도구 포함)과 모든 `batch` 단계를 검사하며 거부된 단계는 `managed_mode` 코드로 실패합니다.

- 파일 필드 격리: 심볼릭 링크 해석 후 실제 경로(real path)가 작업 폴더 안에 있어야 하며 요청은 그 실제 경로로 재작성됩니다. 새 파일은 존재하는 최장 상위 폴더로 판정하고 나머지 조각의 `..`를 거부하며, 상대 경로는 작업 폴더 기준입니다. 작업 폴더 내부에는 심볼릭 링크나 다중 하드 링크 파일이 없어야 합니다. 유효한 `OPENAEC_MAP`이 없으면 모든 파일 접근이 차단됩니다.
- 실행 요청은 해당 오퍼레이션에 선언된 파라미터와 엔벨로프 필드만 담을 수 있으며 `client_id`는 어댑터 자체 ID로 고정됩니다.
- 오퍼레이션별 규칙: `new`, `open`, `embed_image`, `dgn_import`, `xref_set_path`, `save_verified`, `wblock`, `block_import`, `plot`, `save`(`path` 생략 시 도면 자체 파일 경로 포함), `batch`(`steps_file`), `takeoff`(`output_path`)의 파일 필드와 폴더가 포함된 `plot_style`은 작업 폴더로 제한됩니다. `xref_reload`/`xref_bind`는 활성 도면의 참조가 작업 폴더 안에서 발견되어야 합니다. 파일을 지칭하는 이름의 레코드 필드는 `property`, `set_properties`, `entities_create`, `records_create`에서 거부되며, `action`과 `node_graph`는 고정 허용 목록만 수락하고, `click`, `pointer`, `key`, `script_run`, `plugin_reload`, 원시 `capture` 읽기는 거부됩니다.
- 명령어 입력(`run`, `start`, `command`): 호출당 명령 하나만 허용되며 파일을 사용하지 않는 허용 호스트 명령이거나 로드된 플러그인이 선언한 `command_prefixes`(`_`로 끝나는 접두사) 네임스페이스의 명령만 허용됩니다(플러그인이 자체 파일 인자를 격리). `run`은 `"chain": false`(§6.10)로 전송됩니다.

허용 호스트 명령 목록, 액션 목록 및 관리 모드 비적용 범위를 포함한 운영자 가이드는 [`README.md`](README.md)의 관리 모드 섹션을 참고하세요.

---

## 4. 세션 및 상태 (Session and state)

`{"protocol":1,"op":"state"}`(또는 `GET /api/v1/state`)는 클라이언트가 판단하고 행동하는 데 필요한 모든 상태를 반환합니다:

| 필드 | 의미 |
|---|---|
| `session_id` | 실행 중인 세션의 ID; MCP 전송 계층에서는 필수이며 다른 채널에서는 생략 가능(*틀린* 값일 때만 거부됨) |
| `document_id` | 현재 활성 문서 ID |
| `revision`, `geometry_revision` | 데이터 및 기하 변경용 낙관적 동시성 토큰 |
| `hand_seed` | 도면의 16진수 핸들 시드 — 파일별로 단조 증가하는 객체 카운터 |
| `documents[]` | 열려 있는 모든 문서 목록: `id`, `title`, `path`, `dirty`, `revision` |
| `selection[]` | 현재 선택된 핸들 배열 (선택 순서 유지) |
| `block_editor` | 블록 편집기에 열려 있는 정의 `{name, handle}` 또는 `null` — 설정되어 있는 동안 생성되는 기하 형상은 해당 블록 정의에 추가됨 |
| `command` | 실행 중인 대화형 명령 상태: `accepts[]`, `options[]`, `input_example` |
| `operation` | 현재 대기 중인 비동기 오퍼레이션이 있을 경우 해당 `request_id` |
| `capabilities` | 지원 기능 목록 (전용 `capabilities` 읽기로도 조회 가능) |

`hello`는 `state`의 별칭입니다. `file_identity`(§6.1)는 추가로 모든 도면에 영구적인 고정 GUID를 부여합니다.

---

## 5. 오류 모델 (Error model)

### 5.1 응답 엔벨로프

확정된 모든 응답은 다음 구조를 따릅니다:

```json
{"ok":true,"status":"completed","request_id":"…","result":{…},"changes":[…],"state":{…}}
```

`status`는 `completed`, `accepted`, `running`(비동기 작업 — `{"protocol":1,"op":"operation","request_id":…}`로 폴링), `waiting_input`(대화형 명령이 추가 입력을 요구함), `cancelled`, `failed` 중 하나입니다. `changes[]`는 클라이언트가 가볍게 화면/캐시를 갱신할 수 있도록 영향을 받은 핸들 목록(최대 1000개)을 담습니다.

### 5.2 오류 코드

실패 응답은 `{"ok":false,"code":"…","error":"…"}` 형식입니다. `code`는 고정된 심볼릭 식별자이므로 메시지 문구가 아니라 `code`를 기준으로 분기하세요.

| 코드 | 의미 | 재시도 가능 여부 |
|---|---|---|
| `stale_state`, `session_changed` | 호출자의 상태 스냅샷이 뒤처짐 | 가능 — 아무것도 실행되지 않았으므로 `state`를 새로고침한 뒤 1회 재시도(동일 `request_id` 안전; 편집 시 `camera_revision`은 에코하지 말 것) |
| `document_required`, `document_not_active`, `document_closed` | 엔벨로프 문서 지정 문제 | 가능 (`state` 새로고침 후 재시도) |
| `document_dirty` | 닫을 경우 저장되지 않은 변경 사항이 유실됨 | 불가 — 의도한 경우 `"discard":true`를 추가해 재전송 |
| `entity_absent` | 지정한 핸들이 존재하지 않음 (메시지에 누락 핸들 명시) | 상태 새로고침 및 재조회 |
| `command_busy` | 대화형 명령이 활성 상태임; 응답에 `command`, `document_id`, 소유자 `owner_client_id`(사용자가 잡고 있으면 `null`) 포함 | 먼저 명령을 끝내거나 `cancel` 수행 |
| `gui_required` | 에디터 창이 필요한 오퍼레이션 (`view_focus` 및 헤드리스 채널에서의 §6.12 픽) | 헤드리스 세션에서는 불가 |
| `busy` | 비동기 작업이 아직 실행 중 | `operation` 폴링 |
| `interactive_pending` | 다른 사용자 픽(§6.12)이 이미 응답을 기다리는 중 | 완료를 기다리거나 `cancel`로 철회 |
| `user_input_busy` | 사용자가 직접 명령 실행 중이거나 대화상자를 열어 둔 상태(Enter/Esc 입력권이 사용자에게 있음) | 대기 후 재시도 |
| `invalid_detail` | `user_select`의 `detail`이 `summary`/`geometry`/`full` 범위를 벗어남 | 불가 |
| `selection_changed` | 사전 조건 `selection[]`이 더 이상 현재 선택과 일치하지 않음 | 재조회 및 확인 |
| `name_required`, `window_required`, `entities_required`, `selection_required`, `app_required`, `path_required`, `handles_required`, `block_required` | 필수 필드 누락 | 불가 |
| `unknown_entity_type`, `invalid_radius`, `invalid_vertices`, `invalid_point`, `invalid_text`, `invalid_scale`, `invalid_paper`, `invalid_handle`, `invalid_xdata`, `invalid_sysvar_value`, `invalid_layout_name`, `invalid_orientation`, `invalid_area`, `invalid_offset`, `invalid_window` | 입력 검증 실패 — 아무것도 커밋되지 않음 | 불가 |
| `unknown_sysvar` | 레지스트리(§6.7)에 없는 시스템 변수 | 불가 |
| `layout_exists`, `layout_missing`, `layout_protected`, `layout_name_unchanged`, `layer_failed`, `block_failed`, `block_missing`, `block_protected`, `block_cycle`, `selection_set_missing`, `template_missing`, `template_failed`, `save_failed` | 도메인 규칙에 따른 명시적 거부 | 불가 |

알 수 없는 라우트는 `code:"unknown_route"`(HTTP `404`), 대기 시간 초과 요청은 `code:"response_timeout"`을 반환합니다.

---

## 6. 오퍼레이션 레퍼런스 (Operations reference)

아래의 모든 변경(mutation) 오퍼레이션은 엔벨로프 오퍼레이션(§1)입니다. 읽기 오퍼레이션(`query`, `records`, `layers`, `layouts`, `xrefs`, `page_setup_get`, `header`, `xdata_get`, `capabilities` 등)은 엔벨로프가 필요 없으며 상태를 바꾸지 않는 수동적 연산입니다. 57개 변경 오퍼레이션 전체가 MCP 스키마에 등재되어 있으며, `capabilities`가 배치 및 Xref 오퍼레이션을 포함한 런타임 기능 가용성을 광고합니다. REST 패스스루 라우트는 `POST /api/v1/{op}`에서 모든 변경 오퍼레이션을 수락합니다.

### 6.1 문서, 세션 및 수명주기

| 오퍼레이션 | 요청 필드 (엔벨로프 외) | 주요 결과 필드 |
|---|---|---|
| `new` | 선택적 `"template":"<.dwt/.dwg/.dxf>"` — 템플릿의 테이블/스타일/엔티티를 가져와 원본 경로 없는 새 무제 도면 시작 | `total` (가져온 엔티티 수) |
| `open` | `"path"` — 도면을 열어 활성 문서로 전환 | 엔티티 요약; 일부 레코드를 읽지 못한 복구 열기 시 `"recovered":true` 및 `"read_errors":[…]` 포함 |
| `activate` | `"document_id"` | — |
| `close` | 선택적 `"discard":true` — 미저장 변경 존재 시 생략하면 `document_dirty` 거부; 마지막 탭을 닫으면 빈 새 도면 생성 | `closed` |
| `save` | 선택적 `"path"` (무제 문서일 때는 필수). `*.dwg`/`*.dxf`는 확장자 추종, `*.dwt` 경로는 템플릿(DWG 바이트) 기록 | `saved` |
| `file_identity` | 선택적 `"renew":true` — 최초 호출 시 발급되어 도면 내부에 영구 저장되는 RFC 4122 v4 GUID; 저장/열기 및 복제 후에도 유지 | `identity`, `created` |
| `undo` / `redo` | — | — |

REST: `POST /documents`(`{}` → 새 문서, `{"template":…}`, `{"path":…}`), `DELETE /documents/{id}?discard=true`, `POST /save`.

### 6.2 엔티티 생성 — `entities_create`

`{"entities":[{…},…]}` — 커밋 전 전체 항목을 검증하는 타입 지정 엔티티 배치로, 단일 Undo 단계로 기록되며 없는 레이어는 자동 생성되어 `result.layers_created`에 보고됩니다. 모든 정의는 공통으로 `layer`와 `color`(인덱스)를 허용하며 선언되지 않은 필드는 `unknown_entity_field`로 거부됩니다.

| 타입 | 필드 |
|---|---|
| `Line` | `start`, `end`, 선택적 `thickness` |
| `Circle` | `center`, `radius` (≥ 0) |
| `Arc` | `center`, `radius` (> 0), `start_angle_deg`, `end_angle_deg` |
| `Spline` | `control_points`(`degree` 초과 개수) 또는 `fit_points`(≥ 2), 선택적 `degree`(1–10, 기본값 3), `knots`(제어점 수 + 차수 + 1, 비감소), `weights`(제어점당 양수 1개), `closed`, `periodic`, `rational`, `planar`, `linear` |
| `LwPolyline` | `vertices` (≥ 2), `closed`, 선택적 `constant_width` |
| `Point` | `location` |
| `Text` | `value`, `position`, 선택적 `height`(기본값 2.5), `rotation_deg`, `style` |
| `MText` | `value`, `position`, 선택적 `height`, `width`, `rotation_deg`, `style` |
| `Insert` | `block`(존재해야 함), `position`, 선택적 `scale`(숫자 또는 `[x,y,z]`, 0 불가), `rotation_deg`, `attributes`(`{"TAG":"value"}`; 대소문자 무관, 생략 태그는 기본값 유지, 미정의/상수 태그 거부) |
| `Solid` | `corners` (3개 또는 4개의 `[x,y,z]`) |
| `Hatch` | `boundary`(3개 이상의 점, 닫힌 루프), `solid` 또는 `pattern`(카탈로그 이름, 기본값 `ANSI31`), `pattern_scale`, `pattern_angle_deg` |

`state.block_editor`에 열린 블록 정의가 있을 때는 `run`과 마찬가지로 배치 전체가 블록 편집기의 자체 Undo 스택 위에서 해당 블록 정의 내부에 작도되며, 열린 정의 자기 자신을 중첩 삽입하려는 `Insert`는 커밋 전에 `block_cycle`로 거부됩니다.

결과: `{"handles":[…],"created":N,"layers_created":[…]}` → HTTP `201`.

### 6.3 엔티티 수정

| 오퍼레이션 | 필드 | 비고 |
|---|---|---|
| `entities_set` | `handles` 및 `layer`, `color`, `linetype`, `linetype_scale`, `invisible` 중 하나 이상, 선택적 `label` | 모든 고유 핸들에 검증된 단일 플랫 패치를 단일 Undo 단계로 적용. 대소문자 무관 기존 레이어/선종류; 색상은 `ByLayer`/`ByBlock`, ACI `0..256`, `{Index:N}`, `{Rgb:{r,g,b}}`, `{rgb:[r,g,b]}`. 결과 `{requested,written,unchanged}`; 변경 없는 쓰기는 히스토리 미생성. 알 수 없는 필드, 누락/잠금/비네이티브 대상, 잘못된 값은 원자적 거부. |
| `entities_delete` | `handles` | 모든 핸들이 존재해야 하며 하나라도 없으면 아무것도 지우지 않음(`entity_absent`에 누락 핸들 명시). 결과는 `erased`(삭제 수) 및 `skipped`(`handle`, `reason`: `locked`, `not_editable`, `sheet_viewport`). |
| `clip` | `boundary`, 선택적 `keep`, `handles`, `keep_type`, `include_invisible`, `strict` | `boundary`: `{rectangle:[x1,y1,x2,y2]}`, `{polygon:[[x,y],…]}`, 또는 `{handle}`; `keep`: `inside`(기본값), `outside`, `both`. 결과: `applied`, `cut`(`pieces` 포함), `erased`, `unchanged`, `failed`(사유 포함). |
| `entities_transform` | `handles`, `action`, 액션별 파라미터 | `move`/`copy`: `vector:[dx,dy(,dz)]`(복사는 `result.created`에 새 핸들 반환); `rotate`: `center`, `angle_deg`; `scale`: `center`, `factor`(≠ 0); `mirror`: `axis:[[x1,y1],[x2,y2]]`, 선택적 `copy:true`; `array`: `rows`, `columns`, `row_spacing`, `column_spacing`. |
| `entities_copy_to` | `handles`, `document_id` (대상 문서) | 문서 간 복제; 대화형 복사가 동반하는 종속 항목(레이어, 선종류, 스타일, 복사된 참조의 블록 정의)이 함께 이전됨; 결과 `created[]` + `count`. |

### 6.3a 노드 그래프 — `node_graph`

`{"op":"node_graph","action":…}`는 활성 도면의 노드 그래프를 제어하며, 모든 액션은 최신 그래프 상태(`sections`, 포트, 값, `params`, `outputs`, 소유 `handles`를 담은 `nodes`; `links`; `visible`)로 응답합니다.

| 액션 | 필드 | 비고 |
|---|---|---|
| `library` | — | 노드 타입 목록: `objects`(도면 객체 노드; 임의 연결 객체를 받는 `Object`는 `creates:false`) 및 `operations`(`type`, `category`, `inputs`, `outputs`) |
| `state` | — | 기본 액션 (현재 그래프 상태 조회) |
| `show` / `hide` | — | 패널 표시/숨김 전환 |
| `add` | `type`, 선택적 `kind`(`Point`처럼 양쪽에 모두 있는 이름일 때 `object`/`operation` 구분), 선택적 `position:[x,y]` | `result.node`에 새 노드 ID 반환 |
| `remove` | `node` | 객체 노드가 생성했던 엔티티도 함께 삭제 |
| `connect` | `from:{node,field}`, `to:{node,field}` | 루프가 형성되면 `graph_cycle`, 해당 포트가 없으면 `unknown_port` |
| `disconnect` | `to:{node,field}` | 연결 해제 |
| `set` | `node`, `field`, `value` | 입력 포트의 자체 값 설정. 객체 노드에서는 매 평가 시 엔티티에 기록됨 |
| `toggle` | `node`, `field` | 섹션(제목 또는 `section:` 포트)이나 좌표 그룹 접기/펼치기 |
| `clear` / `run` | — | `clear`는 빈 그래프로 초기화, `run`은 재평가 실행 |
| `save` / `load` | `path` | `.ocg` 파일 저장 및 불러오기 |

객체 노드 포트: 각 특성(Properties) 행 필드, 각 좌표 그룹(`start_x|start_y|start_z`, 점 `{x,y,z}`), 각 섹션 헤더(`section:<첫 필드>`, 필드 값 객체)가 포트로 노출되며 두 그룹이나 두 섹션 포트를 연결하면 내부 모든 값이 복사됩니다.

### 6.4 쿼리 및 공간 필터 — `query`

파라미터(모두 선택 사항, 자유롭게 조합 가능 — AND 결합):

| 파라미터 | 의미 |
|---|---|
| `type`, `layer` | 엔티티 타입명 / 레이어명 |
| `handles` | 조회할 정확한 핸들 목록 |
| `detail` | `summary`(식별자 + 공통 속성), `geometry`(+ 형상 필드), `full`(+ `bounds`를 포함한 전체 직렬화 속성) |
| `offset`, `limit` | 페이지네이션 (`limit ≤ 10000`) |
| `fields` | 프로젝션할 속성 경로 목록 |
| `bounds` | `[x0,y0,x1,y1]` 월드 윈도우 필터 (상자와 교차하는 엔티티) — '완전히 내부에 포함' 조건은 각 엔티티의 `bounds`로 클라이언트 측에서 판별 |
| `near` | `[x,y(,z)]` — 기하 커널이 계산한 최근접 거리순 정렬 |
| `contains_point` | `[x,y]` — 해당 점을 내부에 포함하는 닫힌 곡선 검출 (커널 레이 테스트) |
| `intersections` | `[h1,h2]` — 두 평면 곡선의 정확한 교차점 좌표 계산 (커널) |
| `where` | 직렬화된 엔티티에 대한 속성 필터 배열 (아래 참고) |

`where` 필터는 반환되는 엔티티 JSON에 대한 JSON Pointer 경로를 사용합니다: 모든 `detail`에서 `/layer`, `detail:"geometry"`에서 `/radius` 등의 기하 필드, `detail:"full"`에서 `/properties/common/color/Index`를 지정할 수 있습니다(`/common/layer` 같은 레거시 원시 속성 경로도 폴백 지원). 연산자는 `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `contains`, `starts_with`, `ends_with`, `in`, `exists`, `not_exists`이며 실행 전 사전 검증됩니다. REST에서는 `GET /entities?where=<json-encoded>`를 사용합니다.

문자 엔티티는 원본 문자열 `value`와 서식이 제거된 `text`를 함께 반환하며, 퇴화된 폭의 문자 경계 상자는 영역 필터가 정상 동작하도록 `높이 × 0.8 × 글자 수` 추정치로 확장됩니다.

`summary`를 포함한 모든 상세도의 반환 엔티티에는 `owner`(소유 블록 레코드의 대문자 16진수 핸들, 비소유 시 `0`)와 `space`(해당 블록 레코드 이름: 모델 도면 기하는 `*Model_Space`, 시트는 배치 레코드명, 블록 정의 자식은 `*U1` 등의 정의명)가 항상 포함되므로 도면 결과에서 블록 정의 내부 기하를 손쉽게 구분할 수 있습니다. 캡처의 `visible_entities` / `annotations` 레코드에도 동일한 두 필드가 포함됩니다.

`summary`보다 높은 상세도의 모든 엔티티에는 솔버가 보유한 구속조건 배열 `constraints`도 포함됩니다: 각 항목은 `kind`(구속 명령과 보고서가 공유하는 정규 종류명), `participants`(참조 순서대로 나열된 관련 고유 엔티티 핸들들), `enabled`(보관 중이나 풀이에서 제외된 경우 `false`), `conflict`(정상 시 `null`, 다른 구속에 의해 이미 함의된 중복이면 `Redundant`, 제거해야 나머지가 풀리는 상충 상태면 `Conflicting`), `form`(치수 구속조건 치수인 경우 `Dynamic` 또는 `Annotational`, 기하 구속이나 미해석 치수는 `null`)을 담습니다. 구속조건이 없으면 빈 배열이며, `fields` 프로젝션에 `constraints`를 포함하지 않으면 다른 속성과 마찬가지로 제외됩니다. 동일한 배열이 `records`의 `entities` 행, `get_selection` 엔티티, `user_select` 결과(`summary` 제외), 캡처 후보에도 포함되어 어느 읽기 경로에서나 구속 관계를 열거할 수 있습니다.

연관 읽기 오퍼레이션: `entities`(`query` 별칭), `layers`, `layouts`, `xrefs`, `header`, `records`(페이지네이션·필터 가능한 DB 레코드), `record_schema`(쓰기 규칙을 포함한 타입 레지스트리), `properties`, `measure`(길이/면적/경계), `xdata_get`, `get_selection`(§6.12).

### 6.5 블록 (Blocks)

| 오퍼레이션 | 필드 | 의미론 |
|---|---|---|
| `block_define` | `name`, `base:[x,y,z]`, `handles`, 선택적 `insert_at`, 선택적 `"replace":true` | 원본 엔티티들을 새 정의로 이동(`base` = 블록 원점 평탄화)하고 `insert_at`(기본값 `base`)에 `Insert` 하나를 배치하여 외관을 유지합니다. `"replace":true`는 같은 Undo 단계 안에서 동명 기존 정의(자식, 마커, `Insert` 참조)를 먼저 제거한 뒤 새로 생성합니다(멱등 재가져오기). 결과: `{"block":name,"insert":"<handle>"}`. 이름은 고유해야 하며 `*`는 예약되어 있습니다. |
| `block_delete` | `name`, 선택적 `"force":true` | 자식 엔티티, 블록 마커, 심볼 테이블 레코드를 단일 Undo 단계(`Delete block <name>`)로 완전 제거합니다. 참조 중인 블록은 `block_referenced`로 거부되나 `"force":true` 지정 시 참조 `INSERT`들을 함께 지우고 `result.references`를 보고합니다. 결과는 `erased`. 미존재 → `block_missing`; 배치/익명/Xref/동적 레코드 → `block_protected`; 열린 `BEDIT` 세션 → `block_in_edit`; 잘못된/중복 이름 → `block_invalid_name` / `block_exists`. |
| `wblock` | `path`, `handles` *또는* `block`; 선택적 `"template":"<file>"`(해당 파일의 테이블/스타일 상속), 선택적 `"normalize":true`(전체 경계 최솟값이 원점에 놓이도록 평행이동), 선택적 `"overwrite":true`(미지정 시 기존 파일 덮어쓰기 거부) | 독립된 DWG/DXF 파일을 기록합니다(확장자로 결정). 원본 문서는 변경되지 않습니다. 결과: `{path, entities, normalized}`. |

REST: `POST /blocks`, `DELETE /blocks/{name}`(참조 `INSERT`까지 함께 삭제하려면 `?force=true` 추가), `POST /wblock`.

### 6.6 배치 및 플롯 출력 (Layouts and plotting)

| 오퍼레이션 | 요청 필드 | 결과 및 의미론 |
|---|---|---|
| `layouts` (읽기) | 없음 | `{current,count,layouts[]}`; 각 항목에 `name`, `handle`, `current`, `model`, `tab_order` 포함 (Model 및 도면 공간 배치 전체). |
| `layout_create` | `name` | 기본 페이지 설정과 시트 뷰포트, 그리고 `LAYOUTCREATEVIEWPORT` 활성 시 표준 초기 모델 뷰포트를 추가합니다. 결과는 `layout`과 전체 배치 이름 목록을 담습니다. 새 배치를 **자동 활성화하지 않습니다**. |
| `layout_rename` | `name`, `new_name` | 도면 공간 배치의 이름을 변경합니다. 결과에 정규 `name`, `new_name`, `current`, `layouts` 포함. 단일 Undo 단계. |
| `layout_activate` | `name` | Model 또는 도면 공간 배치를 현재 활성 배치로 전환합니다. 결과에 정규 `layout`, `current` 포함. 비-Undo 뷰 상태. |
| `layout_delete` | `name` | 도면 공간 배치를 삭제합니다. 결과에 정규 `deleted`, `current`, `layouts` 포함. 현재 배치를 삭제하면 `Model`로 전환됩니다. 단일 Undo 단계. |
| `page_setup_get` (읽기) | `layout` | 정규 `layout` 이름과 저장된 아래 `page_setup` 필드를 반환합니다(`Model` 포함). |
| `page_setup_set` | `layout` 및 아래 선택 필드 | 저장된 페이지 설정을 갱신하고 정규 배치, 용지, 축척, 플롯 스타일을 반환합니다. 단일 Undo 단계. |
| `plot` | `path`(`.pdf` 또는 `.svg`), `layout`(기본값 `"Model"`, 배치명, 또는 `"all"`), `area`(기본값 `"extents"`, `"display"`, `"limits"`, `"window"` + `window:[…]`, `"layout"`), `paper`, `orientation`, `shade`, `fit`/`scale`, `center`, `offset_x/offset_y`, `upside_down`, `plot_style`(CTB/STB), 출력 토글 `apply_plot_styles`, `transparency`, `lineweights`, `scale_lineweights`, `paperspace_last`, `vector_edges`(기본값 `false`; 켜면 래스터로 출력되는 음영 뷰포트 위에 솔리드 가시 모서리를 벡터로 중첩 출력), `merge_lines`, `stamp`, SVG 전용 `non_scaling_stroke`, `text_as_outlines`, `layer_attributes`(모두 기본값 `false`; 윤곽선은 검색 가능 텍스트를 글리프 패스로 대체, 레이어 속성은 그려진 각 항목을 `data-layer` 그룹으로 태깅), 그리고 `"per_page":true`(`layout:"all"`과 함께 지정 시 **배치당 개별 출력 파일 하나씩** 기록하고 `result.files` 반환) | 장치 대화상자 없이 동기적으로 PDF 또는 SVG를 기록합니다. 결과는 밀리미터 단위의 `{path,pages,page_sizes}`를 보고합니다. |

`page_setup` 읽기 객체는 `initialized`, `paper`, `paper_width_mm`, `paper_height_mm`, `rotation`(0/90/180/270도), `orientation`, `scale:{numerator,denominator,fit}`, `center`, `plot_style`, `transparency`, `area`, `view`, `window`, `offset_x`, `offset_y`를 담습니다(`window`는 윈도우 플롯일 때 `[x0,y0,x1,y1]`, 그 외에는 `null`).

`page_setup_set`은 호환되는 요청 형태를 유지합니다: `layout`, `paper`(카탈로그 이름), `orientation`(`portrait`/`landscape`), `fit:true` 또는 `scale:"1:100"`, `center`, `offset_x`/`offset_y`(유한 밀리미터 값), `area`(`extents`/`display`/`limits`/`layout`/`window`), `window:[x0,y0,x1,y1]`, `plot_style`, `transparency`. 명시된 필드만 반영되고 생략된 필드는 기존 저장 값을 유지하므로 방향만 변경해도 용지·축척·오프셋·영역이 보존됩니다. 방향은 실제 유효 시트 방향을 뜻합니다(기본이 가로형인 용지는 가로 출력에 회전 0, 세로 출력에 90도 회전 적용). `area:"window"`는 모든 전송 계층에서 유한하고 양수 크기를 가진 `window`를 요구합니다. 생성 및 페이지 설정 쓰기는 초기 뷰포트 생성까지 자신의 Undo 단계에 포함하므로 활성화(`layout_activate`)는 절대 엔티티를 만들지 않습니다. 저장된 페이지 설정은 `plot` 요청에서 필드를 생략했을 때 기본값으로 소비됩니다.

이름은 대소문자 구분 없이 매칭되며 응답은 정규 철자를 반환합니다. 생성 이름과 `new_name`은 앞뒤 공백 제거 후 255자로 제한됩니다(빈 값은 `name_required`, 제어 문자·예약 문장부호·길이 초과는 `invalid_layout_name`). 없는 이름은 `layout_missing`, 중복은 `layout_exists`, `Model`의 이름 변경·삭제는 `layout_protected`를 반환합니다.

`-LAYOUT` 명령 스크립팅 대신 구조화된 오퍼레이션을 사용하세요. 생성과 활성화가 분리되어 있으므로 현재 뷰를 전환할지 여부를 호출자가 명확히 선택할 수 있습니다:

```json
{"op":"layouts"}
{"protocol":1,"op":"layout_create","request_id":"lc-1","document_id":1,"name":"PLAN"}
{"protocol":1,"op":"layout_activate","request_id":"la-1","document_id":1,"name":"plan"}
{"protocol":1,"op":"page_setup_set","request_id":"ps-1","document_id":1,"layout":"PLAN",
 "paper":"ISO_A4_(210.00_x_297.00_MM)","orientation":"landscape","scale":"1:50",
 "offset_x":12.5,"offset_y":-4,"area":"window","window":[0,0,210,297]}
{"op":"page_setup_get","layout":"PLAN"}
{"protocol":1,"op":"layout_rename","request_id":"lr-1","document_id":1,"name":"PLAN","new_name":"Floor Plan"}
{"protocol":1,"op":"layout_delete","request_id":"ld-1","document_id":1,"name":"floor plan"}
```

MCP에서는 `ocs_read`가 `layouts` 및 `page_setup_get`(`parameters.layout`)을, `ocs_execute`가 `layout_create`, `layout_rename`, `layout_activate`, `layout_delete`, `page_setup_set`을 지원합니다.

REST는 `GET /api/v1/layouts`, `POST /api/v1/layouts`, `PATCH /api/v1/layouts/{name}`, `DELETE /api/v1/layouts/{name}`, `POST /api/v1/layouts/{name}/activate`, `GET /api/v1/layouts/{name}/page-setup`, `PUT /api/v1/layouts/{name}/page-setup`을 노출합니다. 각 `{name}` 경로 세그먼트는 퍼센트 인코딩하세요(`Floor Plan` → `Floor%20Plan`). `GET` 라우트는 읽기 객체를 직접 반환하고 변경 라우트는 표준 REST `{ok,status,result,…}` 엔벨로프를 사용합니다.

### 6.7 메타데이터 및 시스템 변수

**확장 데이터 (`xdata_set` / `xdata_get`)** — 모든 엔티티에 애플리케이션 이름 단위로 부착하는 타입 지정 키-값 레코드이며, 쓰기 시 `APPID` 테이블 항목이 자동 등록됩니다. 빈 `data` 목록(또는 생략)을 전달하면 레코드가 삭제됩니다:

```json
{"op":"xdata_set","handles":["65"],"app":"SPEC","data":[{"code":1000,"value":"PAGE-01"},{"code":1070,"value":3}]}
```

| 그룹 코드 | 값 타입 |
|---|---|
| `1000` | 문자열 (string) |
| `1003` | 레이어 이름 |
| `1004` | 16진수 바이트 문자열 |
| `1005` | 16진수 핸들 |
| `1010`–`1013` | `[x,y,z]` 점 / 위치 / 변위 / 방향 벡터 |
| `1040` / `1041` / `1042` | 실수 (real) |
| `1070` / `1071` | 16비트 / 32비트 정수 |

**시스템 변수 (`sysvar`)** — 고정 레지스트리에 대한 원자적 조회/설정:

| 변수 | 의미 | 쓰기 가능 |
|---|---|---|
| `ltscale`, `celtscale` | 전역 / 현재 엔티티 선종류 축척 | ✓ |
| `clayer`, `ctextstyle` | 현재 레이어 / 문자 스타일 (존재해야 함) | ✓ |
| `textsize`, `filletrad`, `pdmode`, `pdsize` | 신규 엔티티 생성 기본값 | ✓ |
| `mirrtext` (`0`/`1`), `insunits`, `osmode` | 동작 플래그 및 비트마스크 | ✓ |
| `extmin`, `extmax` | 모델 공간 범위 `[x,y,z]` | 읽기 전용 |
| `constraintstatus` | 활성 공간의 구속 상태: `{scope, constraint_count, enabled_count, dof}` — `scope`는 적용 중인 블록 레코드 이름(편집기 외부에서는 `*Model_Space`), 두 카운트는 전체 및 활성 구속 수, `dof`는 솔버의 잔여 자유도(풀이 전에는 `null`) | 읽기 전용 |

`{"op":"sysvar","set":{"ltscale":2.5}}`는 객체 전체를 원자적으로 적용하며(`unknown_sysvar` / `invalid_sysvar_value` 시 전체 거부), `{"op":"sysvar","get":["ltscale"]}`은 `result.values`를 반환합니다(`get` 생략 시 읽을 수 있는 모든 변수 반환).

**레코드 편집 (`set_properties`)** — JSON Pointer 경로와 Compare-and-Set을 지원하는 데이터베이스 레코드 속성 쓰기이며, `records`/`record_schema`가 편집 가능한 모든 필드를 기술합니다.

### 6.8 그룹 및 선택 세트

| 오퍼레이션 | 필드 | 비고 |
|---|---|---|
| `group_create` | `name`, `handles` | 기존 엔티티들에 대한 명명된 그룹 생성; 결과에 그룹 자체 객체 `handle` 포함 |
| `selection_set_save` | `name`, `handles` | 도면 내부에 명명된 선택 세트 저장 (`NAMEDSEL` 세트와 동일), 단일 Undo 단계 |
| `selection_set_load` | `name`, 선택적 `"select":true` (기본값) | 세트 불러오기; `select`가 켜져 있으면 현재 선택 집합으로도 반영 (`result.selected`) |

REST: `POST /groups`, `POST /selection-sets`, `GET /selection-sets/{name}[?select=true]`.

### 6.9 이미지 — `embed_image`

`{"path":"<png/jpg>","at":[x,y],"width":<도면 단위>,…}`

| 모드 | 동작 |
|---|---|
| **내장 (Embedded, 기본값)** | 이미지 바이트가 독립된 프레임 엔티티로 도면 내부에 직접 저장됩니다. 외부 경로가 없으므로 원본 파일이 이동·삭제되어도 깨지지 않으며 블록 정의, 복제, 내보내기에서도 일반 엔티티처럼 함께 따라갑니다. 트레이드오프: 이미지 용량만큼 DWG 크기가 커지고 원본 파일이 바뀌어도 자동 갱신되지 않습니다. 바코드/QR 및 납품 산출물의 일부인 모든 이미지에 이 기본 모드를 사용하세요. |
| `"linked":true` | 경로 참조 이미지를 저장합니다. 도면과 함께 이미지 파일이 이동해야 하며 경로가 어긋나면 깨질 수 있습니다. 도면 수정 없이 외부 이미지만 교체해야 하는 경우에만 사용하세요. |

외부에서 작성된 도면의 깨진 링크 이미지를 별도 전용 오퍼레이션 없이 복구하는 3단계 절차:

1. `type:"RasterImage"`, `detail:"full"`로 `query` — 엔티티의 `file_path`와 월드 `bounds` 확인.
2. 깨진 참조를 핸들로 `entities_delete`.
3. 이전 `bounds`에서 구한 동일한 `at`/`width`에 대체 이미지를 내장 모드 `embed_image`로 배치(다시는 깨지지 않음).

### 6.9a DGN 가져오기 — `dgn_import`

`{path,model?,units?,mapping?,codepage?}`는 프롬프트 재생 없이 `-DGNIMPORT`와 동일한 변환/배치 경로로 가져옵니다. 읽기, 변환, 새 도면 빌드는 UI 스레드 밖에서 실행되며 배치가 완료될 때 확정됩니다(그전까지는 `accepted`/`running`). 빌드가 완료되기 전에 대상 새 도면이 편집·저장·닫히면 다른 새 도면에 가져오기를 열고 `state.document_id`가 그 도면을 가리키며, 빌드 중 `cancel` 시 가져오기를 폐기하고 새 도면을 비워 둡니다. 모델 조회는 대소문자 무관(기본값 첫 디자인 모델), 단위는 `Master`/`Sub`, 매핑은 `Standard`(선택적 `;codepage=N` 허용, 숫자 `codepage`가 우선하며 `0`/`1252`가 기본값)입니다. `result.entities`는 블록 멤버와 후속 참조 부착을 제외한 최상위 변환 모델 엔티티 수를 세며, 오류 코드는 `model_missing`(`available_models` 포함), `invalid_units`, `invalid_mapping`, `invalid_codepage`, `empty_dgn_model`을 유지합니다. REST는 `POST /api/v1/dgn_import`, MCP는 `ocs_execute`를 사용합니다.

### 6.9b 외부 참조 — `xrefs` 및 `xref_*`

수동적 읽기인 `xrefs`는 참조 관리자(Reference Manager)와 동일한 모델로부터 최신 `{count,xrefs[]}` 보고서를 반환합니다. 각 행은 `id`, `name`, `kind`(`dwg_xref`, `image`, `underlay`, `point_cloud`), `format`, `reference_type`(`attach` 또는 `overlay`), `status`, 원본 `saved_path`, `resolved_path`, `parent_id`, `nested`, `size_bytes`, `modified_unix_ms`를 담습니다. 직접 참조 행은 `parent_id:null`, `nested:false`이며 중첩 행은 직접 상위 호스트를 `parent_id`에 표시합니다. 내장 이미지는 제외됩니다.

모든 변경 오퍼레이션은 16진수 `id`로 직접 참조 행 하나를 지정하며 실제 변경이 있을 때 단일 Undo 단계를 생성합니다:

| 오퍼레이션 | 요청 필드 (엔벨로프 외) | 결과 및 의미론 |
|---|---|---|
| `xref_reload` | `id` | 직접 부착된 DWG/DXF Xref, 언더레이, 포인트 클라우드를 다시 로드합니다. 실패 시 이전 콘텐츠를 유지하고 진단 정보를 반환하며 이미지 다시 로드는 지원하지 않습니다. |
| `xref_unload` | `id` | 정의를 삭제하지 않고 언로드합니다. 결과에 `session_only` 및 `unchanged` 포함(이미 언로드된 행 반복 호출 시 히스토리 미생성). |
| `xref_detach` | `id` | 정의, 삽입 참조, 소유 종속 레코드를 모두 분리(제거)합니다. 결과에 `detached`, `id`, `name` 포함. |
| `xref_bind` | `id` | 직접 부착된 DWG/DXF Xref를 로컬 블록으로 바인드 변환합니다. 결과에 `block` 및 `unremapped` 포함(타 종류는 거부). |
| `xref_set_path` | `id` 및 `path` 또는 `path_type`(`full`, `relative`, `none`) 중 정확히 하나 | 암묵적 다시 로드 없이 저장 경로를 갱신합니다. 결과에 `old_path`, `saved_path`, `reload_required`, `unchanged`, 최신 `reference` 포함. |
| `xref_set_type` | `id`, `reference_type`(`attach` 또는 `overlay`) | 직접 부착된 DWG/DXF Xref를 부착(`attach`)과 중첩(`overlay`) 사이에서 전환합니다. 결과에 `reference`, `unchanged` 포함. |

없는 ID는 `xref_missing`, 중첩 행은 `xref_nested_read_only`, 미지원 종류/액션 조합은 `xref_kind_unsupported`, 알 수 없는 필드는 `unknown_xref_field`(MCP 사전 검증에서는 도구 검증 오류), 원본 및 변환 실패는 `xref_source_missing`, `xref_load_failed`, `xref_path_across_drives`, `xref_path_unsaved_host`를 반환합니다. 신규 참조 부착은 `XATTACH` 명령을 사용한 뒤 위 오퍼레이션들로 관리하세요.

### 6.10 명령, 배치 및 이벤트

| 오퍼레이션 | 목적 |
|---|---|
| `run` | 명령줄 한 줄을 헤드리스로 실행합니다(`"cmd":"LINE 0,0 10,10"` — 명령 이름 + 공백 구분 프롬프트 응답; 점 `x,y[,z]`, 옵션은 표시된 토큰). 응답 `status`는 `completed` 또는 `waiting_input`이며 `document_id`가 필요합니다. 단발성 명령이 남긴 단어는 기본적으로 다음 명령을 이어 시작하며(`REGEN CIRCLE 0,0 5`), `"chain": false`를 주면 첫 명령만 실행하고 나머지를 `unconsumed`에 보고합니다. |
| `start` / `input` | 대화형 명령 구동: `start`가 명령을 시작하면 `state.command.accepts`가 허용 입력 종류(`text`, `token`, `point`, `entity`, `structure`, `selection`, `enter`)를 나열하고 `input`으로 한 단계씩 전달합니다. |
| `cancel` | 실행 중인 명령을 중단하거나 현재 클라이언트가 걸어 둔 대기 중 픽(§6.12)을 철회합니다. 다른 클라이언트가 잡고 있는 명령은 `"force":true` 없이는 `command_busy`로 거부됩니다(`state.command_owner_client_id`가 소유자 표시, 사용자 소유 시 `null`). |
| `batch` | `steps[]` — 각 단계가 직전 단계 상태를 이어받는 순차 오퍼레이션 배열(최대 64단계). 첫 실패 시 중단하고 `completed_steps` / `next_step`을 보고합니다. `"atomic":true`(선택적 `"label"`) 지정 시 단일 유지형 트랜잭션 안에서 실행되어 성공 시 단일 Undo 단계로 커밋되고 단계·어설션 실패 시 흔적 없이 롤백됩니다(`rolled_back`, 커밋 결과는 `transaction` 아래). `"require"`는 첫 단계 전, `"expect"`는 완료(커밋) 전 및 개별 단계 직후 조건을 검증합니다([종속 배치 단계 가이드](batch-bindings.md) 참고). |
| `tx_begin` / `tx_commit` / `tx_rollback` | 활성 문서에 대한 유지형 트랜잭션: `begin`과 `commit` 사이의 편집을 단일 Undo 단계로 묶고, `rollback`은 Undo 항목 없이 시작 상태로 되돌립니다. 동시 1개 제한(`transaction_busy`), ID는 `tx_begin`의 `request_id`(`transaction_mismatch`), 10분 경과 또는 화면 사용자 조작 시 자동 롤백. |
| `checkpoint_save` / `checkpoint_restore` / `checkpoint_discard` / `checkpoint_list` | 활성 문서 Undo 스트림 위의 명명된 표식(최대 32개): `restore`는 Undo/Redo를 따라 표식 위치로 이동하며 절삭·분기된 경우 `stale_checkpoint`로 실패합니다. `checkpoint_list`는 Undo/Redo 깊이와 열린 트랜잭션도 함께 보고합니다. |
| `select` | 현재 선택 집합 변경 (`handles`, `clear`, 필터). |
| `events` | 커서 기반 페이지네이션 이벤트 스트림 (명령 수명주기, 문서 및 선택 변경, 128개 이벤트 링 버퍼, `resync` 플래그). 폴링 방식. |
| `history` | 명령행 히스토리 조회 (클라이언트가 수행한 작업에 대한 사용자의 감사 로그 역할 겸임 — §6.12 참고). |
| `capture` | 뷰포트 또는 전체 창의 PNG 스냅샷 (`scope`, `max_dimension`). |
| `view_focus` | 지정 핸들 범위 맞춤 줌 + 하이라이트 (GUI 세션 전용; 헤드리스는 `gui_required`). |
| `action` | 이름 기반 UI 토글(그리드, 직교 등) 및 열린 대화상자 필드 조작(호출당 하나의 `name`과 `value="key=value"`). |
| `action` + `dgn_import_dialog` | 열려 있는 DGN 가져오기 창 제어: `path=<file>`, `model=<index>`, `target=new\|current`, `conflict=prefix\|ignore`, `units=master\|sub`, `explode=on\|off`, `code_page=<n>`(`1252`/`default`, `1250`, `1251`, `1253`–`1258`, `874`, `932`, `936`, `949`, `950`, `65001`), `references=translate\|ignore\|underlay`, `existing=prompt\|overwrite\|keep`, `mapping=layer\|linetype\|lineweight\|color` 설정 후 `ok` 또는 `cancel`. |

### 6.11 전체 REST 엔드포인트 요약표 (`prefix: /api/v1`)

| 메서드 및 경로 | 목적 |
|---|---|
| `GET /ready` · `/state` · `/capabilities` · `/openapi` | 준비 확인 · 전체 상태 · 기능 광고 · OpenAPI 3 문서 |
| `GET /documents` · `POST /documents` · `DELETE /documents/{id}?discard=` | 목록 · 열기/템플릿/새 문서 · 닫기 |
| `GET /sysvars?names=` · `POST /sysvars` | 시스템 변수 읽기 · 설정 |
| `GET /layouts` · `POST /layouts` | 구조화된 배치 목록 · 비활성 상태로 생성 |
| `PATCH /layouts/{name}` · `DELETE /layouts/{name}` · `POST /layouts/{name}/activate` | 이름 변경 · 삭제 · 활성화 (`{name}` 퍼센트 인코딩) |
| `GET /layouts/{name}/page-setup` · `PUT /layouts/{name}/page-setup` | 플롯 페이지 설정 읽기 · 쓰기 (`{name}` 퍼센트 인코딩) |
| `GET /xrefs` · `POST /xref_{reload,unload,detach,bind,set_path,set_type}` | 최신 외부 참조 보고서 · 직접 참조 수명주기 변경 |
| `GET /entities` · `GET /entities/{h}` · `POST /entities` · `DELETE /entities?handles=` | 쿼리(`where` 포함) · 단일 엔티티 · 생성 · 삭제 |
| `POST /entities/transform` · `POST /entities/copy-to` | 기하 변환 · 문서 간 복사 |
| `GET/PUT/DELETE /entities/{h}/xdata[/{app}]` | 확장 데이터 (XData) |
| `POST /blocks` · `DELETE /blocks/{name}` | 블록 정의(+`replace`) · 삭제 |
| `POST /groups` · `POST /selection-sets` · `GET /selection-sets/{name}` | 그룹 · 명명된 선택 세트 |
| `POST /getpoint` · `POST /user_select` | 사용자 참여형 픽 (§6.12; 응답까지 연결 대기) |
| `POST /plot` · `/wblock` · `/images` · `/commands` · `/undo` · `/redo` · `/save` | 출력, 내보내기, 명령행, 수명주기 |
| `GET /layers` · `/header` · `/records` | 데이터베이스 읽기 |
| `POST /file-identity` | 도면 고정 GUID |
| `POST /{op}` | `cancel`, `history` 등 모든 엔벨로프 오퍼레이션 범용 패스스루 |

### 6.12 사용자 참여형 픽 (Human-in-the-loop picks) — `user_select` 및 `getpoint`

이 두 오퍼레이션은 책상 앞 사용자에게 화면 조작을 넘깁니다. 실제 사용자가 있는 환경(§3.2의 GUI 호스팅 채널 또는 데스크톱 빌드에 연결된 MCP 세션)에서만 응답할 수 있으며 헤드리스 세션에서는 `gui_required`를 반환합니다. 두 오퍼레이션 모두 사용자가 응답할 때까지 대기 상태(폴링 시 `running`)로 유지되며 `{"op":"cancel","request_id":"<새 ID>"}`로 프로그래밍 방식 철회가 가능합니다.

**`user_select`** — 대화형 선택 샘플링. 사용자가 일반 제스처(클릭, 윈도우, 크로싱)로 엔티티를 고르고 **Enter**로 확정, **Escape**로 취소합니다:

```json
{"protocol":1,"op":"user_select","request_id":"sample-1","document_id":1,
 "type":"INSERT","layer":"TITLE","prompt":"속성을 추출할 블록들을 선택하세요",
 "detail":"full","clear":true}
```

| 필드 | 의미 |
|---|---|
| `type`, `layer` | 선택 인정 대상에 대한 선택적 필터; 표시 이름(`"Block Reference"`)과 DXF 이름(`"INSERT"`) 모두 대소문자 구분 없이 매칭됨 |
| `prompt` | 선택 사항; 명령행 기본 안내 문구 대체 |
| `detail` | `summary` / `geometry` / `full`(기본값) — `full`은 각 엔티티의 전체 직렬화 속성을 반환 |
| `clear` | 기본값 `true`(빈 선택에서 새로 시작); `false`는 기존 선택을 유지한 채 시작 |

확정 시 응답 예시:

```json
{"ok":true,"status":"completed","result":{
  "cancelled":false,"count":1,"ignored":1,
  "handles":["6F"],
  "entities":[{"handle":"6F","type":"Block Reference","block":"ANCHOR_A",
               "position":[0,0,0],"properties":{…}}]}}
```

`ignored`는 확정 시점에 `type`/`layer` 필터가 제외시킨 선택 개수입니다(사용자의 클릭 제스처 자체는 막지 않고 최종 응답만 필터링함). Escape, `cancel` 철회, 문서 닫기는 `status:"cancelled"` 및 `{"cancelled":true,"count":0}`으로 귀결됩니다. 이미 다른 명령이나 대화상자가 활성화된 상태에서 픽을 시작하면 `user_input_busy`로, 다른 픽이 대기 중일 때 두 번째 픽을 보내면 `interactive_pending`으로 거부됩니다.

**`getpoint`** — 다음 왼쪽 클릭에서 스냅이 적용된 월드 좌표 점 하나를 받습니다:

```json
{"protocol":1,"op":"getpoint","request_id":"qr-spot","document_id":1,
 "prompt":"QR 코드를 배치할 위치를 클릭하세요"}
→ {"ok":true,"status":"completed","result":{"point":[125.5,64.25,0.0]}}
```

Escape 취소 시 `{"cancelled":true}`를 반환하며 `detail`은 적용되지 않습니다.

**픽이 대기 중인 동안 사용자 화면에 표시되는 시각 신호:**

- 명령행에 사라지지 않는 고정 요청 줄이 표시됩니다:
  `[user_select · sample-1] 속성을 추출할 블록들을 선택하세요  (Enter confirms, Esc cancels)`
- 명령행의 자동화 상태 알약(pill) 배지가 파란색으로 바뀝니다: *"MCP is waiting for you to pick — Enter confirms, Esc cancels"*
- 뷰포트 십자선 커서가 파란색 픽박스로 전환됩니다.
- 완료되면 동일한 식별자로 결과 메시지가 출력되며(`user_select sample-1: handed 1 object(s) to the client.`), 실패를 포함한 모든 클라이언트 오퍼레이션 내역이 명령행 히스토리에 남아 투명하게 검토할 수 있습니다.

GUI 호스팅 HTTP 채널(§3.2)에서는 전체 교환이 대기 중인 단일 연결 위에서 처리되므로(최대 30분 대기 후 `response_timeout`) 별도 폴링 루프가 필요 없습니다. 폴링 방식을 선호하는 호출자는 `accepted` 응답을 받은 뒤 `{"op":"operation","request_id":…}` 읽기로 추적할 수 있으며, 연결이 끊긴 대기 픽은 자동 철회되고 모든 상태 전이가 `stderr`에 `[pick] <op> <request_id>: …` 줄로 기록됩니다.

---

## 7. 실전 종합 예제 (Worked examples)

### 7.1 작도, 검증 및 배포 출력 (REST)

```sh
# 엔티티 생성 (없는 레이어 자동 생성; 원자적 배치 커밋).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/entities -H "Content-Type: application/json" -d '{
  "entities":[
    {"type":"Line","start":[0,0],"end":[100,0],"layer":"FRAME"},
    {"type":"Text","value":"PAGE-01","position":[10,50],"height":3.0}
  ]}'
# → 201 {"result":{"handles":["63","64"],"created":2,"layers_created":["FRAME"]}}

# 속성 필터 조회.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" "http://127.0.0.1:8090/api/v1/entities?type=Line&where=%5B%7B%22path%22%3A%22%2Flayer%22%2C%22op%22%3A%22eq%22%2C%22value%22%3A%22FRAME%22%7D%5D"

# XData 기록, 재사용 블록 생성, 전 시트 개별 플롯, 템플릿 저장.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X PUT http://127.0.0.1:8090/api/v1/entities/64/xdata/SPEC \
  -H "Content-Type: application/json" -d '[{"code":1000,"value":"PAGE-01"}]'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/blocks \
  -H "Content-Type: application/json" -d '{"name":"MARK","base":[0,0,0],"handles":["63","64"]}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/plot \
  -H "Content-Type: application/json" -d '{"path":"C:/out/pages.pdf","layout":"all","per_page":true}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/save \
  -H "Content-Type: application/json" -d '{"path":"C:/out/session.dwt"}'
```

### 7.2 화면 앞 사용자와 함께 샘플 엔티티 선택하기 (GUI 호스팅)

```sh
OpenCADStudio.exe "C:/drawings/plan.dwg" --http 8090   # 에디터는 대화형 상태 그대로 유지됨

# 사용자에게 블록 참조 선택을 요청; Enter(또는 Esc)를 누를 때까지 연결이 대기함 (폴링 루프 불필요).
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -m 1800 -X POST http://127.0.0.1:8090/api/v1/user_select \
  -H "Content-Type: application/json" \
  -d '{"request_id":"sample-1","type":"INSERT","detail":"full","prompt":"표제란 블록들을 선택하세요"}'
# → {"ok":true,"status":"completed","result":{"cancelled":false,"count":2,…}}

# 현재 선택을 다시 읽은 뒤 라이브 도면 편집 계속 수행.
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/get_selection -d '{}'
curl -s -H "Authorization: Bearer $OCS_API_TOKEN" -X POST http://127.0.0.1:8090/api/v1/entities/transform \
  -H "Content-Type: application/json" \
  -d '{"handles":["6F"],"action":"move","vector":[5,0]}'
```

### 7.3 영역을 원점 정규화된 새 도면으로 복제하기

```json
{"protocol":1,"op":"wblock","request_id":"clone-1","document_id":1,
 "handles":["63","64"],
 "template":"C:/tpl/base.dwt",
 "normalize":true,
 "path":"C:/out/page-01.dwg"}
```

내보낸 도면은 템플릿의 테이블과 스타일을 상속하고 전체 경계 최솟값이 원점에 놓이도록 평행이동됩니다. 이후 `{"op":"open","path":…}`로 열고 `query`로 검증할 수 있습니다.

### 7.4 고정 문서 ID 및 멱등 재시도

```json
{"protocol":1,"op":"file_identity","request_id":"fid-1","document_id":1}
→ {"ok":true,"result":{"identity":"5db78b90-ca0b-4a4f-ad68-8c860483a41f","created":true}}
{"protocol":1,"op":"file_identity","request_id":"fid-1","document_id":1}
→ 두 번 실행되지 않고 멱등성 캐시에서 동일한 응답이 즉시 반환됨
```

---

## 8. 기능 구성 현황 및 업스트림 매핑 (Surface status and upstreaming map)

본 명세서는 업스트림 `main`의 엄격한 상위 집합(superset)인 전체 자동화 인터페이스를 기술합니다. **Core** 행의 모든 항목은 현재 업스트림에 그대로 존재하며, 각 **Piece** 행은 독립적으로 리뷰 가능한 완결된 기능 단위입니다:

| 구분 | 포함 내용 | 명세서 섹션 |
|---|---|---|
| **Core (업스트림 `main`)** | 전송 계층 `--serve`(stdio JSONL), `--serve --port`(TCP), `--mcp`; 오퍼레이션 `new`, `open`, `save`, `activate`, `select`, `run`, `start`, `input`, `cancel`, `stop`, `action`, `property`, `set_properties`, `embed_image`, `capture`, `undo`, `redo`; 읽기 `state`, `hello`, `capabilities`, `query`/`entities`, `records`, `record_schema`, `layers`, `header`, `properties`, `measure`, `history`; 엔벨로프 규칙 및 코어 오류 코드 | §1–§5, §6.1, §6.4, §6.10 |
| Piece A — 엔티티 CRUD | `entities_create`, `entities_set`, `entities_delete`, `entities_transform`, `entities_copy_to` | §6.2, §6.3 |
| Piece B — 블록 및 내보내기 | `block_define`, `block_delete`, `wblock` | §6.5 |
| Piece C — 출판 및 플롯 | `layouts`, `layout_create`, `layout_rename`, `layout_activate`, `layout_delete`, `page_setup_get`/`page_setup_set`, `plot`(`per_page` 포함) | §6.6 |
| Piece D — 메타데이터 | `sysvar`, `xdata_set`/`xdata_get`, `file_identity` | §6.7 |
| Piece E — 컬렉션 | `group_create`, `selection_set_save`/`load` | §6.8 |
| Piece F — 제어 플레인 | `batch`, `events`, `view_focus`, `close`, `where` 필터 | §6.4 (`where`), §6.10 |
| Piece G — REST 전송 계층 | `--http` 헤드리스 서버, `/api/v1` 라우트, OpenAPI 3 문서 | §3.1, §6.11, §7.1 |
| Piece H — 사용자 참여형 픽 | GUI 호스팅 `--http` 채널, `user_select`, `getpoint`, 화면 대기 표시 신호 | §3.2, §6.12, §7.2 |
| Piece I — DGN 가져오기 | 공유 `-DGNIMPORT` 변환 파이프라인 기반 명명 옵션 `dgn_import` | §6.9a |
| Piece J — 외부 참조 | `xrefs`, `xref_reload`/`unload`/`detach`/`bind`/`set_path`/`set_type` | §6.9b |
| Piece K — HTTP MCP 및 관리 모드 | `--mcp --http [HOST:]PORT`, `OCS_MCP_TOKEN`/`OCS_MCP_HOSTS`/`OCS_MCP_ORIGINS`; `OPENAEC_BEHEERD`/`OPENAEC_MAP`; `"chain": false`를 지원하는 `run` | §3.6, §3.7, §6.10 |

§3.2/§6.12(Piece H)는 데스크톱 GUI 빌드가 추가로 필요하며, 헤드리스 세션에서도 문서화된 모든 요청이 정직하게 `gui_required`를 응답하므로 본 명세서에 맞춰 작성된 클라이언트는 양쪽 환경 모두에서 일관되게 동작합니다.

---

## 9. 버전 관리 및 호환성 (Versioning and compatibility)

- 와이어 프로토콜 버전은 **1**이며 모든 엔벨로프와 준비 인사말 줄에 선언됩니다. 기능 추가(신규 오퍼레이션, 신규 선택 필드, 신규 오류 코드)는 하위 호환성을 깨지 않으므로 클라이언트는 알 수 없는 필드를 무시하고 `capabilities`에 없는 오퍼레이션은 "현재 빌드에서 미지원"으로 처리해야 합니다.
- 기능 감지: 익숙하지 않은 작업을 수행하기 전에 `capabilities`를 먼저 읽으세요 — 현재 실행 중인 빌드가 지원하는 본 문서의 모든 오퍼레이션이 거기에 나열됩니다.
- 도면 파일 호환성: DWG 및 DXF 리더/라이터는 다중 버전을 지원하며, 템플릿(`*.dwt`)은 바이트 수준에서 호환되는 DWG 파일입니다.

*함께 볼 문서: 자동화 실습 및 MCP 설정 가이드([`README.md`](README.md)) 및 `GET /api/v1/openapi`에서 제공되는 OpenAPI 3 명세.*
