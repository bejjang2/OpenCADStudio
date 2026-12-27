# 아키텍처 목표 및 분할 로드맵 (Where the structure is going)

과거에는 루트 패키지가 전체 코드의 거의 전부(약 116만 줄의 Rust 코드, 워크스페이스의 93%)를 담고 있었습니다. 단일 크레이트로 빌드되면 작은 수정 하나에도 전체를 다시 컴파일해야 하고, 모든 테스트가 하나의 거대한 바이너리로 링크되며, 중앙 파일에서 병렬 풀 리퀘스트들이 충돌하게 됩니다. 우리의 목표는 [`RULES.md`](RULES.md)의 계층을 따르는 독립 크레이트 집합으로 분할하여 각 크레이트가 자신보다 상위 계층의 크레이트 없이도 단독으로 빌드되고 테스트되도록 만드는 것입니다.

이 문서는 전체 실행 계획과 진행 현황을 담고 있습니다. 현재 즉시 적용되는 강제 규칙은 [`RULES.md`](RULES.md)이며, CI의 `architecture` 잡이 이를 검증합니다.

## 목표 크레이트 구성

| 크레이트 | 계층 | 포함 내용 |
| --- | --- | --- |
| `ocs_base` | 0 | `par`, `perf`, `i18n`, `config`, `network`, `wildcard`, `xml_depth`, `schema_validation`, `sys`, `sysinfo`, `paths`, `icon_assets`, `text_match` |
| `ocs_geom`, `ocs_solid`, `ocs_constraints` | 0 | 현재 구성 그대로 유지 |
| `ocs_model` | 1 | `entities`, `display`, `text`, `parametric`, `filter`, `calc`, `catalog`, `media`: GUI나 GPU 타입을 전혀 포함하지 않는 순수 도면 모델과 동작, 표시 표현, 참조 라이브러리 및 파일 판독기 |
| `ocs_ifc` | 2 | `ifc_plan`: `open-bim-drawing`과 도면 문서(`document`)만 사용하는 헤드리스 IFC 평면 어댑터; 창 관리, GPU, 솔리드 모델링 없이 `cargo test -p ocs_ifc` 단독 실행 가능 |
| `ocs_io` | 2 | 파일 포맷 입출력; 렌더링이 아닌 도면 모델에만 의존 |
| `ocs_session` | 2 | 편집 중인 열린 도면 하나의 상태: 문서(`document`), 선택 집합, 실행 취소(Undo), 가시성 및 분리(Isolation), 그리고 기존에 `Scene`과 `app`이 들고 있던 문서 연산(복사·붙여넣기, 블록 정의 등) |
| `ocs_render` | 2 | 테셀레이션, 렌더 캐시, GPU 파이프라인; 세션을 읽기만 하고 직접 편집하지 않음 |
| `ocs_commands` | 3–4 | 명령 계약과 개별 CAD 명령어들; `app`에 직접 결합되는 대신 편집 컨텍스트를 통해 세션 위에서 동작함으로써 GUI, MCP, REST, 배치 실행이 단일 코드 경로를 공유 |
| `ocs_ui` | 5 | 위젯, 리본, 각종 대화상자 및 창 |
| `opencadstudio` | 6 | 애플리케이션 셸, 플러그인 호스트, 외부 진입점(`rest`, `cli`) |
| `ocs_mcp` | 6 | MCP 진입점(`mcp`, `mcp_intent`, `mcp_ops`) |

`scripts/arch_check.py`의 `CRATES`가 이 표를 데이터로 보유합니다. 각 크레이트의 테스트는 순환을 만들지 않는 `dev-dependencies`로서 `TEST_MAY_USE`에 정의된 동일 계층 크레이트를 추가로 사용할 수 있습니다(예: 렌더러 테스트는 렌더러를 전혀 참조하지 않는 `ocs_io`를 통해 도면을 저장하고 다시 엽니다). 표에 별도로 적히지 않은 모듈은 해당 계층의 크레이트에 속합니다. 계층 2에는 네 개의 크레이트가 있습니다: `io`는 `ocs_io`에, `ifc_plan`은 `ocs_ifc`(`ocs_io`가 재노출함)에, `scene`·`gpu_backend`·`snap`은 `ocs_render`에 있으며, `catalog`는 계층 1(`ocs_model`)에 위치합니다. `python3 scripts/arch_check.py readiness`는 각 크레이트가 단독 빌드되는 것을 막는 잔여 요소를 나열하며, [Code Health](https://github.com/HakanSeven12/OpenCADStudio/wiki/Code-Health) 위키 페이지에서 릴리스별 현황을 볼 수 있습니다.

## 작업 순서 및 진행 현황

각 단계는 단독으로 빌드되고 테스트를 통과하며 그 자체로 `main`에 머지됩니다. 코드를 이동하는 단계에서는 동작을 바꾸지 않고 Git 이력을 보존(`git mv`)하며, 기존 경로에서 이동된 항목을 재노출(`pub use`)하여 호출자 코드를 같은 커밋에서 한꺼번에 고치지 않아도 되도록 합니다.

1. **새로운 상위 계층 의존성 차단.** *완료:* 상위 계층 의존성을 새로 추가하거나 계층이 지정되지 않은 모듈을 추가하면 `architecture` CI 잡이 실패합니다.

2. **기존 상위 계층 의존성 제거.** *완료:* 어떤 모듈도 자신보다 상위 계층의 모듈을 사용하지 않으며 `scene`도 더 이상 `io`를 사용하지 않습니다. 뷰는 표시할 메시지 페이로드, 상태, 환경설정을 `ui`(`ui::messages`, `ui::prefs`, 각 창 모듈)에서 받아 사용하며 애플리케이션이 이를 재노출합니다. 노드 라이브러리는 `modules::node_graph`로 이동했고 애플리케이션은 호스트 전용 노드만 보유합니다. `python3 scripts/arch_check.py readiness`로 계획된 크레이트별 단독 빌드 잔여 방해 요소를(테스트 코드 포함) 확인할 수 있습니다.

3. **프로세스 전역 상태를 세션으로 이전.** 과거 약 180개의 가변 정적 변수(원자적 변수, 뮤텍스, `OnceLock`)와 66개의 `thread_local!` 블록이 명령의 마지막 사용 값 같은 세션별 상태를 프로세스 전역으로 들고 있었습니다. 스위치가 프로세스 전역이면 이를 건드리는 테스트들은 병렬로 돌지 못하고 직렬 실행되어야 합니다. 이들을 원래 속해야 할 세션 또는 앱 상태로 옮깁니다.
   - *진행 현황:* 렌더러가 읽는 프로필 설정(`SELECTIONANNODISPLAY`, `ANNOMONITOR`, `PICKLOCKED`, `LAYOUTCREATEVIEWPORT`)은 프로세스 전역 원자 변수에서 각 씬의 필드(`display_settings`, `layout_setup`)로 옮겨져 애플리케이션이 자신의 사본으로부터 설정하며, `PICKLOCKED`의 스레드별 테스트 사본도 함께 제거되었습니다.
   - 애플리케이션과 리본만 읽는 `SURFACEASSOCIATIVITY`는 애플리케이션 필드가 되었습니다.
   - 세 가지 페이드 비율(`LAYLOCKFADECTL`, `XDWGFADECTL`, `XFADECTL`)과 `FIELDDISPLAY`는 `display_settings.display_options`(`DisplayOptions`)에 들어가 배경색과 함께 테셀레이션 단계로 전달되며, MTEXT 편집기 뷰에도 `FIELDDISPLAY`가 전달됩니다.
   - UI 스레드에서만 읽는 `MATCHPROP` 설정, `REVCLOUD` 설정, `PROFILEIMAGEFRAME`은 스레드 로컬 값으로 전환되었고 `OLEHIDE`와 `VSEDGESMOOTH`는 씬으로 이동했습니다: `OLEHIDE`는 뷰와 테셀레이션이 이미 받는 `DisplayOptions`(`ole_hide`)에 들어가 OLE 객체를 설정값과 무관하게 디코딩하되 그리는 단계에서만 생략하며, `VSEDGESMOOTH`는 `display_settings.edge_smooth`로서 메시 빌더(`tessellate_volume`, `crease_edges`)에 전달되어 워커 스레드에서 열린 도면이 기본 각도로 메시를 만든 뒤 다른 각도를 가진 씬이 받을 때 `Scene::set_edge_smooth`로 다시 빌드합니다.
   - `TEXTFILL`은 `prefs`에 보관되며 모든 도면이 공유하는 글리프 아틀라스가 베이크하는 글리프용으로 자체 사본을 유지합니다.
   - 나머지 설정들의 공통 패턴도 동일합니다: 애플리케이션이 원본 설정을 보유하고, 이를 읽는 하위 계층은 자신이 이미 가진 상태(씬, 명령 컨텍스트) 안에 사본을 전달받습니다.
   - 명령어들의 마지막 사용 값(`OFFSET` 간격 유형, `TRIM` 빠른 모드, `PEDIT` 결합 설정, 가져오기 대화상자 설정, `MLEADER` 및 `DIM` 옵션 등)은 실행 중인 애플리케이션 스레드에 속하므로 `draw::defaults`와 마찬가지로 43개의 프로세스 전역 원자 변수와 뮤텍스가 스레드별 값(`thread_local!`, 그리고 기존 `lock()` 호출을 유지하는 뮤텍스용 `ocs_base::per_thread!`)으로 전환되어 각 테스트 스레드가 독립된 사본을 갖게 되었습니다. MTEXT 편집기 설정과 여러 줄 편집기가 속성·다중지시선 스타일 대화상자에 돌려주는 텍스트도 동일한 방식으로 UI 스레드 소유가 되었습니다.
   - 프로세스 전역으로 남은 것은 워커 스레드와 실제로 공유해야 하는 항목(인쇄 스풀러와 미리보기 페이지, 포인트 클라우드 추출 작업, DGN 가져오기 설정 소유자)과 고유 ID 카운터뿐입니다.
   - *잔여 항목 분류(2026-12-01 기준):* 정적 변수 중 133개는 `OnceLock` 캐시/테이블이고 약 100개는 상수 데이터(내장 바이트, 오퍼레이션 테이블)로 둘 다 세션 상태가 아닙니다. 가변 정적 변수(약 150개)는 유지되는 범주들로 나뉩니다: 스레드별 값(`per_thread!`: 명령 마지막 사용 값 및 대화상자 편집 텍스트 핸드오프), ID·시리얼·예산 카운터, 성능 프로브 및 GPU 상태, 웹·호스트 브리지 큐와 단일 인스턴스 리스너, UI 언어, 무상태 이벤트 분류기가 읽는 키보드·키팁 상태, 그리고 앱 상태에 접근할 수 없는 하위 계층에 전달되는 사본(`FILEDIA`, 명령행 색상, UI 배율, 폰트 폴더 — 저장 원본은 `prefs`에 위치).

4. **단일 테이블 기반 시스템 변수 관리.** 이름, 타입, 기본값, 저장 위치(도면 헤더 또는 사용자 프로필), 읽기·쓰기 방법을 하나의 테이블 구조로 통합하여 `SETVAR`, 변수 이름 목록, 설정 파일, 명령 레퍼런스가 여러 파일에 중복 편집되지 않고 테이블로부터 자동 파생되게 합니다.
   - *진행 현황:* `entities::header_vars`가 도면 헤더 변수(이름, 종류, 필드, 범위 제한)를 보유하고, `app::sysvars`가 애플리케이션 설정에 보관되는 변수(`APP_VARS`)와 전용 핸들러를 가진 변수(`COMMAND_VARS`)를 보유합니다. `SETVAR`는 이 테이블들에서 이름을 조회하고 목록을 출력합니다.
   - 프레임 변수, 중심 표식 설정, 사용자 레지스터, `REVCLOUD`, 포인트 클라우드 및 `TXT2MTXT` 설정, `PELLIPSE`, `TEXTFILL`, `ANGBASE`, 스케치 및 다중선 변수까지 모두 테이블 행으로 편입되어 `SETVAR` 자체 코드가 테이블 밖에서 별도로 응답하는 변수는 더 이상 없으며, 변수 목록도 테이블에서 파생됩니다.
   - 전용 모듈이 응답하는 변수군(`plotvars`, `blockvars`, `block_editor_vars`, `ucsfollow`)도 테이블 행을 가지며 `SETVAR ?`는 테이블들로부터 통합 목록을 출력합니다. 단독 입력 시 `SETVAR`로 라우팅되는 변수(`sysvars::typed_bare`, 동명 명령어를 실행하는 소수 예외만 별도 분리), 뷰·그리드 변수, 치수 변수(`dim_override`), `COLORSCHEME`, Mesh 탭 변수도 모두 테이블에서 조회됩니다.
   - 명령 레지스트리(`HELP` 및 `VAR` 배지) 역시 `modules::registry::VariableNames`와 각 모듈 핸들러 옆 등록을 통해 테이블에서 변수 이름을 가져오므로 별도 목록을 중복 유지하지 않습니다.
   - 문서화도 코드와 동기화됩니다: 위키 빌더(`tools/wiki/build.py`)가 `docs/wiki/sysvars`의 파일마다 페이지를 생성하고, 단위 테스트(`src/commands_tests/variable_pages.rs`)가 해당 문서 집합과 레지스트리 등록 변수 집합(423개 전체)이 정확히 일치하는지 검증합니다.
   - 설정 파일(`UserSettings`) 통합: 과거 애플리케이션이 별도 필드로 들고 있으면서 저장·로드 시마다 `UserSettings`와 상호 복사하던 107개 설정(`polar_mode`, `spell_prefs`, 쿼드 메뉴 스위치 등)과 `OLEQUALITY`, `GROUPDISPLAYMODE`, `MTEXTTOOLBAR`, `HYPERLINKOPTIONS`, 범위 제한 설정, `UCSORTHO`, 하위 계층 참조 설정(`OFFSETGAPTYPE`, `MATCHMODE`, `REVCLOUDARCVARIANCE`, `REVCLOUDGRIPS`, `UCSVIEW`, `SCALEPICKMODE`, `FILEDIA`, `TEXTFILL`, 숫자 패드 소수점, 로그 모드/폴더, 폰트·지원·플롯 스타일 폴더, DGN 가져오기 설정, `SNAPUNIT` 간격), `PDFSHXTEXT`(`_PDFSHXTEXTSAVE`), 명령 실행 중 변경되는 기본값(`absorb_command_settings`), `IMAGEFRAME`·`FIELDDISPLAY`·`XDWGFADECTL`·`LAYLOCKFADECTL`·`XFADECTL`(`sync_display_options`), `ATTACH` 마지막 파일 형식, `QUADWIDTH`·쿼드 호버 지연·인터페이스 언어까지 모두 `prefs`를 직접 읽고 쓰도록 일원화되어 저장 시에는 단순 `clone`, 로드 시에는 대입만으로 처리됩니다.
   - `current_settings`와 `apply_settings`가 여전히 변환하는 항목은 의도된 설계입니다: `ocs_prefs`보다 하위 계층인 `ocs_ui`나 `ocs_render`의 패널·스내퍼가 직접 소유하고 변경하는 상태(해치·블록·파일·도구 팔레트, 개수 산출 및 QuickCalc 패널, 명령행 폰트·투명도·히스토리 높이, 스내퍼 조리개·객체 스냅 모드·OTRACK)는 저장 시 사본을 떠 오며, 구버전 저장 형식을 가진 값(픽 드래그 및 선택 순환 모드, 레이어 열, 비활성화된 플러그인)은 로드 시 마이그레이션됩니다.

5. **하위 계층부터 상향식 크레이트 분할 (Bottom-up crate split).**
   - `ocs_base`(`crates/ocs_base` 완료), `ocs_model`(`crates/ocs_model` 완료), `ocs_io`(`crates/ocs_io` 완료), `ocs_render`(`crates/ocs_render` 완료 — 씬 포함; 명령이나 도구를 구동하는 씬 테스트는 `src/scene_tests`에 위치), `ocs_session`(`crates/ocs_session` 완료 — 6단계 참고), `ocs_commands`(`crates/ocs_commands` 완료 — `command`, `modules`, `entity_creation`, `plugin_catalog`, 그리고 도면을 씬으로 열고 내보내는 `loader`와 `output` 포함; `build.rs`가 위키 페이지에서 명령행 요약을 생성), `ocs_ui`(`crates/ocs_ui` 완료 — `ui` 및 `input`; `build.rs`가 32px 아이콘과 16px 도면을 매칭하고 About 창은 `BuildInfo`를 인자로 받으며, 전체 앱이나 명령 레지스트리가 필요한 UI 테스트는 `src/ui_tests`에 위치), `ocs_prefs`(`crates/ocs_prefs` 완료 — `ocs_ui` 위, 앱 아래에서 `UserSettings`, `AppConfig`, MTEXT 편집기 설정, 기본 키 바인딩 보유; `test-hooks` 피처가 테스트 빌드에서 실제 사용자 설정 파일 덮어쓰기 방지)까지 분리가 완료되었습니다.
   - 이제 루트 패키지에 남은 것은 애플리케이션 셸(`app`)과 외부 진입점(REST, CLI, 플러그인)뿐이며, MCP는 `ocs_mcp`로 분리되었습니다.
   - 애플리케이션 테스트는 `test-isolation` 피처가 켜진 `ocs_base`(사용자 설정 폴더·시스템 언어·클립보드 격리)와 `test-hooks` 피처가 켜진 `ocs_model`, `ocs_io`, `ocs_session`, `ocs_render`, `ocs_commands`, `ocs_ui`(공유 카운터, 락, 픽스처, 테스트 헬퍼 활성화)에 의존합니다.
   - 분리된 크레이트의 타입에 대한 메서드는 해당 크레이트에 위치하며, 상위 계층(예: GPU 버텍스 레이아웃)이 필요한 동작은 상위 크레이트의 자유 함수(free function)로 작성합니다. 코드 건전성 보고서는 분리된 크레이트들의 소스를 `src/`와 함께 측정합니다.

6. **`Scene`을 세션, 뷰 상태(카메라·페인), 렌더 캐시 및 프리뷰로 분할한 뒤 `ocs_session`과 `ocs_render`로 분리.**
   - *진행 현황:* `Scene`의 222개 필드 중 209개가 17개 하위 구조체(`caches`, `tessellation`, `epochs`, `models`, `view_state`, `display_settings`, `previews`, `highlights`, `selection_set`, `visibility`, `parametrics`, `content_hints`, `raster_refresh`, `table_edit`, `block_edit`, `annotation_edits`, `layout_setup`)로 구조화되었습니다.
   - 세션의 핵심은 `crates/ocs_session`의 `Session`(문서, 현재 배치, 진입한 뷰포트, 레이어 테이블 플래그, 선택 집합, Undo 기록기, 파라메트릭 구속 집합, 명명된 매개변수, 그리고 분리·`LAYWALK`·참조 전용 지정·블록 가시성 상태·`REFEDIT`를 담는 `visibility`)이며, `Scene`은 이를 `session` 필드(`scene.session.document`)로 보유합니다.
   - 세션만 읽고 쓰던 59개 메서드가 `Scene`에서 `Session`(`crates/ocs_session/src/*_ops.rs`)으로 이전되었습니다(델타 Undo 기록 대부분, 배치 상태 및 뷰포트 쿼리, 레이어 워크, 참조 전용 멤버십, 축척 목록, 중심선 상태, 그룹, 선택 쿼리).
   - 블록 정의(`add_block_record`, `add_block_member`, `close_block_definition`, `define_block_raw`, 공유 이미지 정의 `ensure_image_definition`), 도면 간 복사·붙여넣기(`ocs_session::clipboard`의 `ClipboardDeps`, `copy_fixups`, 속성 ID, 블록 저작 그래프, 주석 축척, 표 필드, 블록 메타데이터), 그리고 `COPY` 명령의 문서 레코드 복사(`ocs_session::copy_entities::Session::copy_entity_records`)까지 모두 세션 계층이 담당하며, `Scene`은 잠긴 레이어/지시선 확장 판정과 해치·이미지·솔리드 모델 및 캐시 갱신만 수행합니다. 도면별 메모(SDF 텍스트 런, 해치 호스트, 플롯 스타일 등)는 `memos`(`DrawingMemos`)로 묶였습니다.

7. **명령 계층 (The command layer) 개편:**
   - **거대한 이름 매치문 대신 레지스트리 도입.** *진행 현황:* 이름만으로 시작되는 명령은 자신의 타입 옆에 `CommandStart`를 등록하고, 애플리케이션 상태(패널 새로고침, Undo 스텝 시작, 대화상자 상태 등)가 필요한 명령은 핸들러 옆에 `AppCommandStart`(508개)를 등록합니다. 인자를 같은 줄에 받는 명령(`VSCURRENT FLAT`, `DRAWORDER FRONT` 등)은 최장 접두사 우선 매칭인 `AppCommandPrefix`(206개)를 등록하고, 자체 판별식이 필요한 명령(토목 점 명령의 `Kind::of`, 대소문자 무관 스크립트 명령 등)은 `AppCommandMatch`를 등록합니다. 이제 디스패처에는 하드코딩된 이름이나 패밀리 목록이 남아 있지 않으며, 등록된 이름·접두사·매처 이후에는 각 코드 옆에 등록된 `AppCommandFamily`들을 `order` 순서대로 시도하고 시스템 변수(`dispatch_system_variable`, order 420)를 마지막에 처리합니다.
   - **168개 메서드를 가진 단일 `CadCommand` 트레이트를 소규모 코어 + 선택적 기능(Capability) 트레이트로 분리.** *진행 현황:* 일부 명령만 구현하는 메서드들은 기본값 `None`을 반환하는 접근자(`fn dynamic_input(&self) -> Option<&dyn DynamicInput>` 등)를 통해 개별 트레이트(`DynamicInput`, `AttributeRequest`, `HatchPanel`, `PluginCommand`, `BlockParameterTest`, `StretchEdit`, `Presspull`, `DimensionInput`, `SelectionMarkers`, `MeasurementReadout`, `ObjectPointPick`, `XrefAttach`, `AttributeEdit`, `NestedCopy`, `ImportRead`, `SelectionOptions`, `DragSelection`, `TextEditing`, `InsertPlacement`, `ConstraintPick`, `CommandSettings`, `EntityPickOptions`, `HoverEntity`, `DialogCommand`, `CommitPreferences`, `DocumentFeedback`, `ScenePlacement`, `CursorConstraint`, `PreviewExtras`, `TangentInput`, `CommandLineAssist`, `HostDisplay`, `PointerPath`, `ModifierKeys`, `SelectionEntities`, `PickInjection`, `SelectionGathering`, `PointStepDetails`)로 분리되었습니다. 아무 명령도 구현하지 않던 메서드 5개는 제거되어 트레이트는 총 89개 메서드(코어 스텝 메서드 27개 + 기능 접근자 62개; 기존 176개)로 축소되었습니다.
   - **`CmdResult`를 문서 편집과 GUI 호스트 요청으로 분리.** *완료:* `CmdResult`는 명령 흐름(다음 프롬프트, 프리뷰, 종료, 취소, 메시지, 디스패치)만 직접 유지하고, 나머지는 도면에 가하는 124종의 편집인 `CmdResult::Edit(DocumentEdit::..)`과 주변 애플리케이션에 요청하는 37종의 동작(대화상자, 편집기, 파일 읽기, 뷰, 클립보드)인 `CmdResult::Request(HostRequest::..)`으로 명확히 분리되었습니다(`command::result`).

8. **기능(Feature) 단위 `app` 및 `Message` 분할.**
   - 각 기능이 자신의 상태, 메시지(`Message::Layers(layers::Msg)`), 뷰를 소유하도록 분할한 뒤 `ocs_ui`를 분리합니다.
   - *진행 현황:* `Message`(`crates/ocs_ui`의 `ui::message::Message`)의 180개 배리언트 중 169개가 기능별 자체 열거형(`WblockMsg`, `MTextMsg`, `ViewportMsg`, 66개 설정을 담은 `OptionsMsg`, `CommandLineMsg`, `HistoryMsg`, `ClipboardMsg`, `BackgroundMsg` 등)을 감싸며, 최상위 코어 배리언트는 11개(프레임 틱, 자동 저장, 명령 실행, 모달 닫기, 도구 창 메시지, 종료, No-op, 파라메트릭 충돌 단계)만 남았습니다. 각 기능은 `src/app/update` 아래 영역별로 그룹화된 161개의 `update_<feature>` 핸들러에서 자신의 메시지를 처리하며, 덕분에 `dispatch.rs`는 9,200줄에서 930줄로 줄어들었습니다.
   - 애플리케이션 상태 역시 동일하게 그룹화되었습니다: `OpenCADStudio` 구조체의 762개 필드 중 587개가 78개 기능별 하위 구조체(`plugins`, `dock_ui`, `quad_menu`, `space_mouse`, `grip_edit`, `layer_manager`, `plot_ui`, `snap_ui`, `xref_ui`, `hatch_ui` 및 각 대화상자 작업 사본 등)에 배치되고 107개 설정은 `prefs`에 위치하여, 최상위 단순 필드는 35개(탭, 활성 탭, 명령행, 리본, 상태 표시줄, 스내퍼, 창/뷰포트 크기, MTEXT 편집기 등 핵심 요소)만 남았습니다.
   - 또한 `QuickCalcPalette::update` → `QuickCalcEffect`, `AliasEditor` → `AliasEffect`, `ShortcutEditor` → `ShortcutEffect`, `ToolPalettesEffect`, `DraftingSettingsState::edit`, `LayerStateEditor`, `LinetypeManager`, `dimstyle::Dialog`, `mleaderstyle::Dialog`, `TableStyleDialog`, `UserSettings::apply_option`, `WblockState`, `anno_object_scale::State`, `Ribbon::edit`, `BlockPalette`, `FilesPalette`, 플러그인 도킹 패널/대화상자, `quick_select::edit`, 데이터 추출 마법사, `SheetSetManager`, `TableStyleManager`, `PrintAll`, 문자 스타일 카드, `MTextEditorState` 등 수많은 UI 상태 변경 로직이 `ocs_ui` 및 `ocs_prefs` 내 해당 타입 옆으로 이전되어 애플리케이션은 반환된 효과(Effect)나 도면 반영이 필요한 동작만 수행합니다.

거대한 파일은 별도의 일괄 패스가 아니라 해당 파일을 건드리는 작업 단계에서 자연스럽게 함께 분할합니다.

## 기여자를 위한 안내

- 소규모 상위 계층 의존성 제거(모듈 쌍 하나, 파일 하나 단위) 풀 리퀘스트는 언제나 환영합니다. PR 설명에 어떤 의존 쌍을 제거했는지 적어 주세요.
- 폴더 전체 이동이나 크레이트 분할은 열려 있는 모든 풀 리퀘스트에 영향을 주므로 한산한 시점에 사전 공지 후 진행합니다.
- 이 리팩터링 단계들은 파일 포맷(DWG/DXF 구조 및 코덱)이나 플러그인 API의 와이어 포맷을 변경하지 않습니다.
