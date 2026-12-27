# 모듈 계층 규칙 (Module layers)

크레이트의 최상위 모듈들은 계층(Layer) 구조로 배치됩니다. 코드는 자신이 속한 계층이나 더 낮은 하위 계층의 모듈만 사용할 수 있습니다. 하위 계층에서 상위 계층을 참조하는 것을 *상위 계층 의존성(upward dependency)*이라 부릅니다. 이는 수많은 코드가 의존하는 기반 코드를 자주 변경되는 상위 코드에 묶어 버려, 두 쪽 모두 단독으로 수정하거나 테스트하기 어렵게 만듭니다.

계층 구조의 향후 목표(크레이트 분할 구조 및 작업 순서)는 [`TARGET.md`](TARGET.md)에 정리되어 있습니다.

`scripts/arch_check.py`는 상위 계층 의존성을 측정합니다. CI는 모든 풀 리퀘스트와 `main` 푸시마다 이 스크립트를 실행해 추가되거나 제거된 의존성을 보고합니다. **새로운 상위 계층 의존성을 추가하는 변경은 `architecture` CI 잡에서 실패합니다.** 기존에 남아 있던 의존성은 새 변경의 실패 원인으로 계산되지 않으며 점진적으로 제거됩니다(제거한 경우 보고서에 명시됩니다).

## 계층 구조

| 계층 | 모듈 | 역할 및 포함 대상 |
| --- | --- | --- |
| 0 기반 (foundations) | `par`, `perf`, `sys`, `sysinfo`, `i18n`, `config`, `network`, `schema_validation`, `xml_depth`, `wildcard`, `paths`, `icon_assets`, `text_match` | CAD나 애플리케이션에 대한 지식이 전혀 없는 공통 헬퍼 |
| 1 도면 모델 (drawing model) | `entities`, `display`, `text`, `parametric`, `filter`, `calc`, `catalog`, `media` | 도면 엔티티와 기하학적 동작 |
| 2 파일 및 렌더링 (files and rendering) | `io`, `scene`, `snap`, `gpu_backend`, `ifc_plan` | 파일 읽기·쓰기 및 모델을 화면 그래픽으로 변환 |
| 3 도구 계약 및 출력 (tool contract and output) | `command`, `plugin_catalog`, `output`, `loader` | 명령 또는 애드온 패키지의 계약 정의, 렌더러를 통한 도면 출력(플롯, 인쇄, PDF·SVG·DWF 내보내기), 도면을 씬으로 열기 |
| 4 도구 (tools) | `modules`, `entity_creation` | 개별 CAD 명령어와 리본 탭 구현 |
| 5 표현 (presentation) | `ui`, `input` | 창, 위젯, 사용자 입력 처리 |
| 6 앱 셸 (app shell) | `app`, `plugin`, `mcp`, `mcp_http`, `mcp_intent`, `mcp_ops`, `rest`, `cli`, `discussions`, `patreon`, `videos`, `model_tests`, `io_tests`, `scene_tests`, `commands_tests`, `ui_tests` | 애플리케이션 본체와 외부 진입점들; 씬이 필요한 도면 모델·파일 코드 테스트, 명령이나 도구를 구동하는 씬 테스트, 전체 레지스트리가 필요한 명령 테스트, 애플리케이션을 구동하는 UI 테스트 |

기본 원칙: 많은 코드가 의존하는 코드는 낮은 계층에 두고 드물게 변경하며, 자주 변경되는 코드는 높은 계층에 두고 어떤 하위 코드도 이에 의존하지 않게 합니다.

## 크레이트 계층

각 워크스페이스 크레이트에도 계층 번호가 부여됩니다. 크레이트는 자신보다 낮은 계층의 크레이트에만 의존할 수 있습니다. 동일 계층의 크레이트에 의존하는 것은 `MAY_USE`에 등록된 쌍만 허용되며, `dev-dependencies`(개발·테스트 의존성)는 `TEST_MAY_USE`에 등록된 쌍도 추가로 사용할 수 있습니다. 루트 패키지(`OpenCADStudio`, 계층 6)는 모든 크레이트에 의존할 수 있습니다. Cargo 자체는 순환 의존성만 금지하므로 나머지 계층 규칙은 `scripts/arch_check.py`가 검사합니다.

| 계층 | 크레이트 |
| --- | --- |
| 0 | `ocs_base`, `ocs_plugin_api`, `ocs_geom`, `ocs_solid`, `ocs_constraints`, `ocs_expr`, `ocs_save`, `ocs_survey`, `ocs_tin`, `ocs_corridor`, `step-export`, `dwg-thumbnailer`, `rfd_android` |
| 1 | `ocs_model` |
| 2 | `ocs_ifc`, `ocs_io`, `ocs_session`, `ocs_render` |
| 3 | `ocs_commands` |
| 5 | `ocs_ui` |
| 6 | `ocs_prefs`, `ocs_web_worker`, `dwg-thumbnailer-win`, `ocs_mcp`, `ocs-android` |

[`TARGET.md`](TARGET.md)에서 계획한 핵심 크레이트는 `CRATES`에, 그 외 크레이트는 `OTHER_CRATES`에 정의됩니다. 허용된 동일 계층 의존 쌍은 다음과 같습니다:

- `ocs_render` → `ocs_session`: 렌더링 계층은 세션을 읽습니다.
- `ocs_io` → `ocs_session`: 소스 가져오기 시 인스턴스 클립 그래프를 재매핑하기 위해 문서 전용 소유 객체 복사 커널을 재사용합니다. 세션 자체는 파일 IO, 렌더링, 명령, UI로부터 독립을 유지합니다.
- `ocs_io` → `ocs_ifc`: 헤드리스 IFC 평면 어댑터를 `ifc_plan`으로 재노출(re-export)하고 그 위에 IFC 외부 참조(XREF)를 구축합니다.
- `ocs_base` → `ocs_plugin_api`: 기반 계층에서 플러그인 프로세스의 언어를 설정합니다.
- `ocs_base` → `rfd_android`: Android 백엔드가 없는 `rfd`를 Android에서 대체합니다.
- `ocs_solid` → `ocs_geom`: 솔리드는 기하 크레이트 위에 구축됩니다.
- 테스트 전용으로 `ocs_render` → `ocs_io`: 렌더러 테스트에서 도면을 저장하고 다시 엽니다.

모듈 계층 검사는 `CRATES`에 속한 각 크레이트의 `src/` 내부에서도 실행됩니다. 이때 `LAYERS` 테이블에 별도로 명시되지 않은 모듈은 해당 크레이트의 계층을 따릅니다.

## 예외 및 설계상 결정

- **메시지 타입은 `ui`에 속합니다.** `iced` 뷰는 애플리케이션 메시지를 반환하므로 `Message`와 그 배리언트가 담는 데이터는 `ui::message` 및 `ui::messages`에 위치하고, 처리는 `app`이 담당합니다. `scripts/arch_check.py`의 `ALLOWED` 목록은 현재 비어 있습니다.
- **`scene`과 `io`는 둘 다 계층 2이지만 `scene`은 `io`를 사용해서는 안 됩니다.** 렌더링이 파일 포맷에 의존하면 결국 순환 의존성으로 자라나기 때문입니다. 양쪽 모두 읽어야 하는 공통 라이브러리(선종류, 해치 패턴, 플롯 스타일, 용지 크기, 비주얼 스타일, 좌표계)는 계층 1의 `catalog`에 두고 양쪽에서 참조합니다.
- **`network`, `schema_validation`, `xml_depth`, `gpu_backend`는 낮은 계층에 위치합니다.** 거의 아무것에도 의존하지 않기 때문입니다. `network`는 공유 HTTP 에이전트, `schema_validation`은 경량 검증기, `xml_depth`는 `io`·`scene`·`ui`의 XML 리더들이 파싱 전에 수행하는 중첩 깊이 검사기이며, `gpu_backend`는 `sys`와 `config`에만 의존합니다.
- **`plugin`은 앱 셸의 일부입니다.** 플러그인 호스트(`app::plugin_host`)가 애플리케이션을 구동하고 플러그인 탭을 코어 탭과 병합하므로 `app`과 같은 계층에 위치합니다. 외부 플러그인이 호출할 수 있는 인터페이스는 `ocs_plugin_api`입니다.
- **`entity_creation`은 도구 계층에 위치합니다.** MCP와 자동화 API가 보내는 생성 계약으로부터 명령어 자체 빌더를 사용해 엔티티를 생성하며, 최상위 진입점(front doors)만 이를 사용합니다.
- **`snap`은 `scene`과 함께 위치합니다.** 객체 스냅은 씬이 테셀레이션한 와이어와 화면 좌표 위에서 동작하며, 도면 모델의 어떤 코드도 이를 사용하지 않습니다.
- **`sys`는 웹 빌드용 플랫폼 글루 코드를 담고 있더라도 기반 모듈로 유지됩니다.** `sys`에서 `io` 및 `scene`으로 향하는 호출은 재구조화될 때까지 상위 계층 의존성으로 집계됩니다.

## 집계 기준

- 한 파일이 상위 모듈을 여러 번 참조하더라도 해당 모듈 쌍에 대해서는 1회로 집계됩니다. 크레이트 간 의존성은 `Cargo.toml`의 의존성 선언 줄과 함께 1회로 집계됩니다.
- 크레이트 의존성은 `cargo metadata --no-deps`로 읽으므로 검사 실행에는 `cargo`가 필요합니다.
- 테스트 코드는 건너뜁니다: `tests.rs`, `test_support.rs`, `*_tests.rs` 파일, `tests/` 또는 `*_tests/` 폴더 아래 파일, `#[cfg(test)] mod` 블록, `#[cfg(test)] mod name;`으로 선언된 파일은 제외됩니다.
- 주석과 문자열 리터럴 내부 내용은 무시합니다.
- `crate::` 경로만 읽습니다. `super::`를 통해 최상위 모듈 바깥으로 올라가는 경로는 기본 검사에서 추적하지 않습니다.
- 아래의 `readiness` 명령은 더 넓은 범위를 읽습니다: 크레이트 루트(`src/lib.rs`)의 항목, 최상위 모듈 밖으로 올라가는 `super::` 경로, `src/`가 내보내는 매크로까지 포함하여 계획된 크레이트가 단독 빌드되는 것을 막는 모든 참조를(테스트 코드 별도 집계, `ALLOWED` 예외 없이) 계산합니다. `readiness`는 CI를 실패시키지 않습니다.

## 직접 실행하기

```sh
python3 scripts/arch_check.py report            # 현재 체크아웃의 집계 결과 출력
python3 scripts/arch_check.py diff ../other     # 다른 체크아웃과 비교해 추가·제거된 의존성 출력
python3 scripts/arch_check.py readiness         # TARGET.md의 각 계획 크레이트 단독 빌드를 막는 요소 출력
python3 scripts/test_arch_check.py              # 검사 도구 자체 단위 테스트 실행
```

모든 명령에 `--markdown` 옵션을 추가하면 바로 붙여 넣을 수 있는 마크다운 표나 목록 형식으로 출력됩니다.

## 풀 리퀘스트에서 상위 계층 의존성이 감지되었을 때

CI 잡이 실패하며 새로 추가된 각 참조의 파일과 줄 번호를 출력합니다. 권장 우선순위에 따른 해결 방법은 다음과 같습니다:

1. **항목을 아래 계층으로 내립니다.** 하위 모듈에 필요한 타입이나 함수가 상위 계층에 의존하지 않는다면 하위 모듈로 옮기고 기존 위치에서 `pub use`로 재노출하여 기존 호출자 코드가 깨지지 않게 합니다.
2. **인자로 전달합니다.** 하위 코드가 앱이 소유한 값(설정값, 콜백 등)을 필요로 한다면 직접 상위 계층을 참조하는 대신 호출자가 인자로 넘겨주도록 만듭니다.
3. **모듈 계층을 조정합니다.** 모듈 자체가 잘못된 계층에 배치된 경우 동일한 풀 리퀘스트에서 `scripts/arch_check.py`의 `LAYERS`를 수정하고 PR 설명에 이유를 명시합니다.
4. **명시적으로 허용합니다.** 의도된 설계상 의존성이라면 동일한 풀 리퀘스트에서 `scripts/arch_check.py`의 `ALLOWED`에 항목을 추가하고 PR 설명에 이유를 명시합니다.

크레이트 간 의존성도 동일한 원칙이 적용됩니다(코드를 하위 크레이트로 내리거나 인자로 전달). 크레이트 계층을 변경하거나 동일 계층 참조 쌍을 허용하려면 동일한 풀 리퀘스트에서 `CRATES`, `OTHER_CRATES` 또는 `MAY_USE`를 수정하고 위 크레이트 표를 갱신한 뒤 PR 설명에 이유를 적으세요.

새로운 최상위 모듈과 새로운 워크스페이스 크레이트는 반드시 계층을 지정해야 합니다. 계층이 지정되지 않은 모듈이나 크레이트가 있으면 보고서에 표시되며 지정될 때까지 `architecture` CI 잡이 실패합니다.
