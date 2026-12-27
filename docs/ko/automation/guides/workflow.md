# CAD 자동화 표준 워크플로 (CAD automation workflow)

먼저 `ocs_sessions`를 호출한 뒤 반환된 `session_id`를 `ocs_read`, `ocs_execute`, `ocs_capture`에 `ocs_session_id`로 전달하세요(실행 중인 OpenCADStudio 세션이 하나뿐일 때는 `ocs_session_id`를 생략할 수 있습니다). 전체 CAD 자동화 지원 범위를 파악하려면 `capabilities`를 먼저 읽으세요. 익숙하지 않은 데이터를 편집하기 전에는 `record_schema`를 호출해 모든 레코드 타입, 속성 경로, JSON 타입, 열거형, 단위, 제약 조건 및 쓰기 규칙을 확인하세요. 직렬화 가능한 모든 엔티티, 비그래픽 객체, 심볼 테이블, 헤더, 문서 레코드를 검사하려면 `records`를 사용하고 RFC 6901 JSON Pointer 경로로 필터링하세요. 원자적이고 타입 검증이 적용되는 레코드 수정에는 `set_properties`를 사용하고 `document_id`와 `request_id`를 유지하세요.

명령 매니페스트를 확인하려면 `commands`에 `parameters.name`을 전달하세요. 여러 단계를 연속으로 수행할 때는 `batch`를 사용하고 결과 기하 정보가 필요하면 `changed_entities`를 요청하세요. 그리드, 일람표, 표제란처럼 대용량 페이로드를 다룰 때는 수백 개의 객체를 인라인 JSON으로 직접 넣는 대신 로컬 JSON 파일을 가리키는 `batch`의 `steps_file` 또는 `entities_create`의 `entities_file`을 전달하세요.

## 공간 고정(Space-Locked) 배치 지정 및 선언형 시트 오퍼레이션

- `layout`: `query`, `text_search`, `entities_create`, `entities_set`, `entities_transform`, `set_properties`, `embed_image`에 `"Model"` 또는 도면 공간(Paper Space) 배치 이름을 전달하면 사용자의 활성 탭을 전환하지 않고 특정 공간을 결정론적으로 읽거나 편집할 수 있습니다. `query`는 `layer`, `layer_prefix`, `layers: [...]`(정확한 이름 또는 와일드카드 글롭) 필터도 지원합니다.
- `entities_create`: `true_color: [r, g, b]`(또는 ACI `color`), `MText`의 `attachment`/`justify`(`\n`은 자동으로 CAD 문단 줄바꿈 `\P`로 변환), `LwPolyline` 정점 호 `bulge`(`{x, y, bulge}` 정점 객체 또는 병렬 `bulges` 배열), `Hatch`의 `scale`/`angle_deg` 별칭 및 선택적 `islands`(내부 빈 영역 루프), 네이티브 `Table` 생성(`rows`, `cols`, `column_widths`, `row_heights`, `cells`)을 지원합니다.
- `entities_delete`: 명시적 `handles` 배열뿐 아니라 `layer` / `layer_prefix`(선택적 `layout` 포함)를 받아 핸들을 페이지네이션할 필요 없이 단일 Undo 단계로 레이어 그룹 전체를 삭제할 수 있습니다.
- `records_create`: `serde` 역직렬화를 통해 모든 `document::EntityType` 레코드를 범용적으로 단일 원자적 Undo 단계 안에 생성합니다(기본값 위에 부분 `properties` 병합, 선택적 JSON Pointer `updates`, 대량 입력용 `records_file`, 선택적 `layout` 지정 지원). `entities_create`가 직접 다루지 않는 엔티티 타입은 `record_schema`로 필드를 조회한 뒤 이 오퍼레이션을 사용하세요.
- `command`: 등록된 모든 CAD 명령을 `name`으로 선언형 호출하며, 선택적 사전 선택 `handles`와 타입 지정 `args`(점 `[x,y]`/`[x,y,z]`, 숫자, 토큰, 구조화된 픽 객체)를 단일 병합 Undo 단계로 실행합니다.
- `script_run`: 여러 줄의 CAD 명령 스크립트(`lines`, `script`, 또는 `script_file`)를 단일 병합 Undo 단계로 동기 실행하고 생성된 `handles`, 삭제 개수(`deleted`), `output`, `errors`를 반환합니다.
- `viewport_create`: 도면 공간 뷰포트(`layout`, `center`/`width`/`height` 또는 `rect`, `model_center`, `scale`, `locked`, 레이어 이름 기반 `freeze_layers`)를 단일 오퍼레이션으로 선언형 생성합니다.
- `block_import`: 외부 `.dwg`/`.dxf` 파일에서 명명된 블록 정의를 직접 복사해 가져옵니다(`source_path`, `source_block`, 선택적 `target_block`).
- `page_setup_set`: `roll_width` 및 `roll_margin`을 통한 롤 플로터 자동 맞춤(배치 콘텐츠 범위로부터 사용자 정의 용지 길이를 자동 계산)을 지원합니다.
- `plot`: `layouts: ["00_COVER", "01_PLAN", ...]` 배열을 전달하면 지정한 순서대로 병합된 단일 다중 페이지 벡터 PDF를 네이티브로 내보냅니다.
- `takeoff` 및 `check_clearances`: 레이어·타입·블록별로 그룹화된 엔티티 개수, 선형 길이, 닫힌 영역/해치 면적 물량 산출에는 `ocs_read`의 `op: "takeoff"`를 사용하세요(`output_path`와 선택적 `format: "csv" | "json"`을 전달하면 대규모 산출표를 디스크에 직접 기록). `target_layers`와 `obstacle_layers` 간의 경계 상자/이격거리 간섭 검출에는 `op: "check_clearances"`를 사용하세요.
- `plugin_reload`: OpenCADStudio를 재시작하지 않고 새로 빌드된 네이티브 플러그인 DLL을 실시간으로 다시 로드합니다(네이티브 플러그인은 로드 시 섀도 복사됨).

익숙하지 않은 엔티티를 생성하기 전에는 `ocs_read`를 `op: "entity_schema"` 및 `parameters.type`(예: `Circle`)으로 호출해 생성 필드, 필수 값, 단위, 기본값, 예제를 확인하세요(`type` 생략 시 전체 카탈로그 반환). `entity_schema`는 `entities_create`의 입력 스키마를 설명하며, 저장된 데이터베이스 레코드 구조는 `record_schema`가 설명합니다.

실행 전에 요청을 사전 검증(preflight)하려면 `ocs_read`에 `op: "validate"`와 제안된 실행 요청을 담은 `parameters.request`를 전달하세요. 이러한 로컬 오퍼레이션은 `ocs_session_id`를 생략할 수 있으며 GUI를 실행하거나 접촉하지 않습니다. 사전 검증에서는 `request_id`를 생략할 수 있지만 실제 실행 시에는 필수입니다. 정적 검증은 오퍼레이션 파라미터, 중첩 엔티티 및 인라인 데이터 정의, 배치 바인딩을 검사하며 실제 엔티티 생성자를 사용해 기하 유효성도 점검합니다. 결과에는 `valid`, `executed: false`, 경고, 미해석 바인딩, 실제 실행 시점에 확인이 필요한 검사 항목이 포함됩니다. 라이브 리비전, 핸들 존재 여부, 스타일, 파일 접근, 명령 런타임 동작은 정적 사전 검증만으로 보증되지 않습니다. 배치는 시뮬레이션되지 않으므로 후속 바인딩 값은 실제 실행 중 값이 확정될 때 완전히 검증됩니다. 잘못된 요청은 가능한 경우 문제 필드를 가리키는 JSON Pointer와 함께 도구 오류를 반환합니다. 알 수 없는 최상위 오퍼레이션 파라미터는 경고로 남지만, 알 수 없는 엔티티 필드와 잘못된 중첩 데이터는 디스패치 전에 거부됩니다.

대화형 작업에서는 `start`를 호출한 뒤 `state.command.accepts`, `options`, `input_example`을 따르세요. 화면 앞의 사용자에게 직접 엔티티를 선택해 달라고 요청하려면 `user_select`를 호출하고 완료될 때까지 폴링하세요(`running`은 아직 선택 중임을 의미). `run.cmd`에는 명령 이름 뒤에 공백으로 구분된 프롬프트 응답을 적으며, 점 좌표는 `x,y` 또는 `x,y,z` 형식을 사용합니다.

타임아웃이 발생한 뒤에는 기존 오퍼레이션 상태를 조회해야 하며, 절대 새로운 `request_id`로 변경 요청을 다시 재생(replay)하지 마세요. `revision`을 통한 낙관적 잠금(optimistic locking)은 `revision`을 명시적으로 전달했을 때만 강제됩니다. GUI 사용자와 협업 중일 때 동시 편집 시 `stale_state` 거부를 의도한 것이 아니라면 `revision`을 생략하세요. `stale_state`가 반환된 경우 아무 작업도 실행되지 않은 상태이므로 `state`를 다시 읽고 **동일한 `request_id`**와 갱신된 `revision`(또는 `revision` 생략)으로 한 번 재시도하세요. `waiting_input`과 `running`은 완료가 아닙니다. 기하 계산은 직접 추측하지 말고 OCS와 기하 커널에 맡기세요. 정확한 공간 관계 판정에는 `query`의 `near`, `contains_point`, `intersections`를 사용하세요.

최종 납품 전에는 의도한 `target_format` 및 `target_version`으로 `audit`을 호출하고, 명시적인 절대 경로와 함께 `save_verified`를 사용해 저장·재열기·해시 계산·시맨틱 매니페스트 비교를 수행하세요. 최초 연결 시 `ocs_sessions` 상태와 `hello`/`capabilities` 응답의 `bridge` 객체(OpenCADStudio 버전, `build_rev`, `tool_schema` 다이제스트)를 통해 현재 작업 중인 빌드 정보를 사용자에게 알리고, 이후 핸드셰이크에서 다른 빌드가 감지되면 다시 알리세요.

종속 배치 단계 작성법은 `cad://guides/batch-bindings`([batch-bindings.md](../batch-bindings.md))를 참고하세요. 배치 출력을 줄이려면 `response_detail: "summary"`를 사용하고, 같은 MCP 연결 안에서 보관된 세부 결과가 필요할 때는 `ocs_read`의 `op: "batch_result"`에 `parameters.request_id`를 전달해 조회하세요.
