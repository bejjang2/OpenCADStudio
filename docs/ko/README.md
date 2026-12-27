# Open CAD Studio 한국어 문서 허브

이 디렉터리는 **Open CAD Studio**의 핵심 문서를 한국어로 번역해 모아 둔 문서 허브입니다. 빌드 스크립트(`build.rs`), MCP 내장 프롬프트(`include_str!`), 사이트 검증 스크립트(`scripts/test_site.py`)에 영향을 주지 않도록 영문 원본을 그대로 보존하고 `docs/ko/` 아래에 동일한 디렉터리 구조로 제공합니다.

---

## 1. 프로젝트 개요 및 기본 정책

| 한국어 문서 | 영문 원본 | 설명 |
| --- | --- | --- |
| [README (한국어)](../readme/README.ko.md) | [README.md](../../README.md) | 프로젝트 소개, 지원 파일 형식, 플랫폼별 설치, 소스 빌드 및 자동화 개요 |
| [CHANGELOG.md](CHANGELOG.md) | [CHANGELOG.md](../../CHANGELOG.md) | 버전별 주요 기능 추가, 변경 사항 및 버그 수정 이력 |
| [SECURITY.md](SECURITY.md) | [SECURITY.md](../../SECURITY.md) | 보안 취약점 비공개 제보 절차 및 보안 정책 |
| [THIRD_PARTY.md](THIRD_PARTY.md) | [THIRD_PARTY.md](../../THIRD_PARTY.md) | 서드파티 오픈소스 구성 요소 및 라이선스 고지 |
| [plugins/README.md](plugins/README.md) | [plugins/README.md](../../plugins/README.md) | 서드파티 플러그인 레지스트리 등록 요건 및 ABI 호환성 안내 |

---

## 2. 아키텍처 및 코드 품질 (`architecture/`)

| 한국어 문서 | 영문 원본 | 설명 |
| --- | --- | --- |
| [architecture/RULES.md](architecture/RULES.md) | [docs/architecture/RULES.md](../architecture/RULES.md) | Layer 0~6 모듈·크레이트 단방향 의존성 규칙 및 `scripts/arch_check.py` 검증 방법 |
| [architecture/TARGET.md](architecture/TARGET.md) | [docs/architecture/TARGET.md](../architecture/TARGET.md) | 모놀리식 루트 크레이트의 계층별 워크스페이스 분할 로드맵 및 진행 현황 |
| [architecture/HEALTH.md](architecture/HEALTH.md) | [docs/architecture/HEALTH.md](../architecture/HEALTH.md) | 코드 건전성(Code Health) 측정 지표(구조, 안전성, 위생, 테스트, 커버리지) 안내 |

---

## 3. MCP 제어 및 자동화 API (`automation/`)

| 한국어 문서 | 영문 원본 | 설명 |
| --- | --- | --- |
| [automation/README.md](automation/README.md) | [docs/automation/README.md](../automation/README.md) | `OpenCADStudio --mcp` 설정, 20개 MCP 도구 사용법, 도면 감사(`audit`) 및 검증 저장(`save_verified`) 운영 가이드 |
| [automation/API-SPEC.md](automation/API-SPEC.md) | [docs/automation/API-SPEC.md](../automation/API-SPEC.md) | 전송 계층 독립 자동화 API 통합 명세서 (엔벨로프, 오류 코드, 전체 오퍼레이션 카탈로그) |
| [automation/native.md](automation/native.md) | [docs/automation/native.md](../automation/native.md) | 데스크톱 네이티브 자동화 채널(`--mcp`, `--serve`, `--http`) 상세 구조 및 한계 |
| [automation/web.md](automation/web.md) | [docs/automation/web.md](../automation/web.md) | 웹(WebAssembly) 빌드 자동화 브리지 및 브라우저 연동 인터페이스 |
| [automation/batch-bindings.md](automation/batch-bindings.md) | [docs/automation/batch-bindings.md](../automation/batch-bindings.md) | 순차 배치(`batch`) 실행 시 이전 단계 결과를 다음 단계 입력으로 바인딩하는 방법 |
| [automation/DEVELOPING.md](automation/DEVELOPING.md) | [docs/automation/DEVELOPING.md](../automation/DEVELOPING.md) | 자동화·MCP 계층 개발, 스키마 검증 및 수용 테스트 가이드 |

### 자동화 워크플로 가이드 (`automation/guides/`)

| 한국어 문서 | 영문 원본 | 설명 |
| --- | --- | --- |
| [automation/guides/workflow.md](automation/guides/workflow.md) | [docs/automation/guides/workflow.md](../automation/guides/workflow.md) | AI 에이전트용 CAD 자동화 표준 작업 흐름 가이드 |
| [automation/guides/architecture.md](automation/guides/architecture.md) | [docs/automation/guides/architecture.md](../automation/guides/architecture.md) | 건축 평면 벡터화 작업 가이드 |
| [automation/guides/capture.md](automation/guides/capture.md) | [docs/automation/guides/capture.md](../automation/guides/capture.md) | 뷰포트·타일 캡처 및 시각적 검증 가이드 |
| [automation/guides/plugin-panels.md](automation/guides/plugin-panels.md) | [docs/automation/guides/plugin-panels.md](../automation/guides/plugin-panels.md) | 자동화 API를 통한 플러그인 패널·다이얼로그 제어 가이드 |

---

## 4. 사용자 도움말 위키 (`wiki/`)

| 한국어 문서 | 영문 원본 | 설명 |
| --- | --- | --- |
| [wiki/pages/Home.md](wiki/pages/Home.md) | [docs/wiki/pages/](../wiki/pages/) | 설치, 첫 도면, 튜토리얼, 화면 구성부터 토목·3D·플롯까지 주제별 안내 **40개** 문서의 시작 페이지 |
| [wiki/commands/README.md](wiki/commands/README.md) | [docs/wiki/commands/](../wiki/commands/) | 전체 **820개** CAD 명령어 알파벳순 한국어 색인 및 개별 명령어 상세 매뉴얼 (`wiki/commands/*.md`) |
| [wiki/sysvars/README.md](wiki/sysvars/README.md) | [docs/wiki/sysvars/](../wiki/sysvars/) | 전체 **470개** 시스템 변수 알파벳순 한국어 색인 및 개별 변수 상세 매뉴얼 (`wiki/sysvars/*.md`) |
