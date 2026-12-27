<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.bg.md">Български</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.cs.md">Čeština</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.fi.md">Suomi</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.el.md">Ελληνικά</a> ·
  <a href="README.hu.md">Magyar</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.lo.md">ລາວ</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.uz.md">Özbekça</a>
</p>

<p align="center">
  <img src="../../assets/logo.svg" width="112" alt="Open CAD Studio 로고">
</p>

<h1 align="center">Open CAD Studio</h1>

<p align="center">
  Rust로 개발한 데스크톱 및 웹용 오픈소스 2D 제도·3D 모델링 애플리케이션
</p>

<p align="center">
  <a href="https://github.com/HakanSeven12/OpenCADStudio/releases/latest"><img alt="최신 릴리스" src="https://img.shields.io/github/v/release/HakanSeven12/OpenCADStudio"></a>
  <a href="https://github.com/HakanSeven12/OpenCADStudio/releases"><img alt="릴리스 다운로드" src="https://img.shields.io/github/downloads/HakanSeven12/OpenCADStudio/total"></a>
  <a href="https://github.com/HakanSeven12/OpenCADStudio/stargazers"><img alt="GitHub 스타" src="https://img.shields.io/github/stars/HakanSeven12/OpenCADStudio"></a>
  <a href="../../LICENSE"><img alt="GPL-3.0 라이선스" src="https://img.shields.io/github/license/HakanSeven12/OpenCADStudio"></a>
</p>

<p align="center">
  <a href="https://www.opencadstudio.com"><strong>웹 앱 실행</strong></a>
  ·
  <a href="https://github.com/HakanSeven12/OpenCADStudio/releases/latest"><strong>데스크톱 앱 다운로드</strong></a>
  ·
  <a href="https://github.com/HakanSeven12/OpenCADStudio/discussions"><strong>토론 참여</strong></a>
</p>

<p align="center">
  <img src="../../site/workspace.png" alt="Open CAD Studio 작업 공간" width="100%">
</p>

## 개요

Open CAD Studio는 기술 도면 작성, 배치(Layout) 작업, 솔리드 모델링을 위한 크로스플랫폼 애플리케이션입니다. DWG 및 DXF 도면을 네이티브 형식으로 직접 읽고 쓰며, 데스크톱 버전과 브라우저 버전이 동일한 편집 코어를 공유합니다.

이 프로젝트는 활발히 개발 중입니다. 중요한 실무 도면은 반드시 백업을 보관하고, 재현 가능한 문제는 [GitHub Issues](https://github.com/HakanSeven12/OpenCADStudio/issues)를 통해 제보해 주세요.

## 주요 특징

- **네이티브 도면 작업 흐름** — 외부 변환 서비스 없이 DWG 및 DXF 파일을 직접 열고, 편집하고, 복구하고, 저장합니다.
- **정밀한 2D 제도** — 선, 폴리라인, 곡선, 스플라인, 해치, 객체 스냅, 객체 추적, 레이어, 블록, 외부 참조(Xref)를 지원합니다.
- **문서화 도구** — 문자, 치수, 지시선, 기하공차, 표, 모델 공간, 도면 공간, 뷰포트, 플롯 스타일을 제공합니다.
- **커널 기반 3D 모델링** — 솔리드 기본 형상, 돌출(Extrude), 회전(Revolve), 스윕(Sweep), 로프트(Loft), 불리언 연산, ACIS 엔티티 테셀레이션을 지원합니다.
- **GPU 가속 렌더링** — `wgpu`를 통해 가속되는 2D·3D 뷰포트와 직교(Orthographic) 및 원근(Perspective) 카메라를 제공합니다.
- **확장 가능한 작업 흐름** — 네이티브 플러그인, 명령 스크립트, 헤드리스 변환, 줄 단위 JSON 자동화 API 및 MCP 서버를 내장합니다.

<p align="center">
  <img src="../../site/modeling.png" alt="Open CAD Studio의 3D 모델" width="100%">
</p>

## 지원 파일 및 작업 흐름

| 형식 또는 작업 흐름 | 지원 내용 |
| --- | --- |
| DWG | 읽기 및 쓰기; R14부터 2018까지 대상 버전 지정 저장 지원 |
| DXF | 읽기 및 쓰기; R14부터 2018까지 대상 버전 지정 저장 지원 |
| IFC | 2D 평면도 생성(`IFC2PLAN`) 또는 다시 불러올 수 있는 외부 참조로 부착 |
| IFCCAD | CAD 도면 열기 및 저장(`.ifccad`) |
| BAK / SV$ | 도면 백업 및 자동 저장 파일 열기 |
| OBJ | 폴리곤 메시 가져오기 |
| SVG / SVGZ | 벡터 형상을 블록으로 가져오기(`SVGIN` 또는 `IMPORT`) |
| LandXML | `CgPoint` 측량점 가져오기 |
| STL | 3D 메시 데이터 내보내기 |
| STEP AP203 / AP214 / AP242 | B-rep 솔리드 가져오기; 솔리드를 정밀 B-rep으로 내보내기 |
| PDF | 데스크톱에서 배치 및 선택 형상 플롯 출력 |
| CSV | 엔티티 속성 데이터 추출 |
| CTB / STB | 플롯 스타일 테이블 불러오기 및 편집 |

## 데스크톱 또는 웹

설치 없이 즉시 사용하려면 [웹 앱](https://www.opencadstudio.com)을 이용하세요. 브라우저에서 로컬 도면을 선택해 열고 로컬 다운로드로 저장합니다.

네이티브 파일 연결, 파일 탐색기 썸네일 미리보기, 시스템 인쇄, PDF 출력, 외부 플러그인, 명령 스크립트, 헤드리스 자동화에는 데스크톱 애플리케이션을 사용하세요. Windows, Linux, macOS용 릴리스 빌드가 제공됩니다.

## 설치

[다운로드 페이지](https://www.opencadstudio.com/download/)에서 컴퓨터 환경에 맞는 패키지를 내려받으세요(모든 링크는 최신 릴리스를 가리킵니다). 모든 배포 파일은 GitHub [최신 릴리스](https://github.com/HakanSeven12/OpenCADStudio/releases/latest) 페이지에서도 확인할 수 있습니다.

### Windows

Intel/AMD 프로세서는 `x86_64`, ARM 프로세서는 `arm64` 서명 패키지 중 하나를 선택하세요:

- `OpenCADStudio-*-windows-x86_64-installer.msi` / `…-windows-arm64-installer.msi` — 시작 메뉴 바로가기, DWG/DXF 파일 연결, 도면 썸네일 미리보기가 포함된 권장 설치 프로그램입니다.
- `OpenCADStudio-*-windows-x86_64-portable.exe` / `…-windows-arm64-portable.exe` — 설치 없이 실행 가능한 단독 실행 파일입니다.
- `OpenCADStudio-*-windows-x86_64-portable-lisp.zip` / `…-windows-arm64-portable-lisp.zip` — OpenCAD LISP가 번들된 포터블 패키지입니다. ZIP 전체의 압축을 풀고 `plugins` 폴더를 실행 파일과 같은 위치에 유지하세요.

또는 Windows 패키지 관리자(`winget`)로 설치할 수 있습니다:

```powershell
winget install HakanSeven.OpenCADStudio
```

### Linux

AppImage(`linux-x86_64` 또는 ARM용 `linux-aarch64`)를 다운로드한 뒤 실행 권한을 부여하고 실행하세요:

```bash
chmod +x OpenCADStudio-*-linux-x86_64.AppImage
./OpenCADStudio-*-linux-x86_64.AppImage
```

또는 공식 AppImage를 설치하고 새 릴리스를 자동 추적하는 [FlatPark](https://flatpark.org/apps/io.github.HakanSeven12.OpenCadStudio)의 Flatpak으로 설치할 수 있습니다:

```bash
flatpak remote-add --if-not-exists flatpark https://dl.flatpark.org/flatpark.flatpakrepo
flatpak install flatpark io.github.HakanSeven12.OpenCadStudio
```

Flatpak 버전은 파일 선택 창을 통해 도면을 열고 저장합니다. 다른 파일을 가리키는 외부 참조(Xref)와 언더레이를 사용하려면 홈 디렉터리 접근 권한이 필요합니다:

```bash
flatpak override --user --filesystem=home io.github.HakanSeven12.OpenCadStudio
```

각 릴리스에는 Snap 패키지도 포함됩니다. 아직 Snap Store에 등록되지 않았으므로 `--dangerous` 옵션으로만 설치할 수 있으며 자동 업데이트되지 않습니다:

```bash
sudo snap install --dangerous OpenCADStudio-*-linux-x86_64.snap
```

### macOS

Apple Silicon 및 Intel Mac용 패키지가 모두 배포됩니다:

1. `OpenCADStudio-*-macos-arm64.dmg`(Apple Silicon) 또는 `OpenCADStudio-*-macos-x86_64.dmg`(Intel)를 다운로드합니다.
2. 디스크 이미지를 열고 `OpenCADStudio.app`을 **Applications** 폴더로 드래그합니다.
3. Gatekeeper가 첫 실행을 차단하면 **시스템 설정(System Settings) → 개인정보 보호 및 보안(Privacy & Security)**에서 앱 실행을 허용합니다.

애플리케이션은 임시(ad-hoc) 서명되어 있으나 현재 Apple 공증(notarization)은 적용되어 있지 않습니다.

## 지원 언어

Open CAD Studio는 시스템 언어를 따르거나 다음 24개 인터페이스 언어 중 하나를 선택해 사용할 수 있습니다:

> 아랍어 · 브라질 포르투갈어 · 불가리아어 · 체코어 · 네덜란드어 · 영어 · 핀란드어 · 프랑스어 · 독일어 · 그리스어 · 힌디어 · 헝가리어 · 이탈리아어 · 일본어 · 한국어 · 라오어 · 폴란드어 · 러시아어 · 중국어 간체 · 스페인어 · 중국어 번체 · 튀르키예어 · 우즈베크어 · 베트남어

언어는 애플리케이션 설정에서 변경할 수 있습니다. 브라우저 버전에서도 **시스템(System)**을 선택하면 브라우저의 기본 로캘을 따릅니다.

## 소스에서 빌드하기

### 데스크톱

필수 요구 사항:

- Git
- 최신 안정(stable) Rust 툴체인
- 플랫폼 그래픽 및 폰트 개발 라이브러리

Ubuntu 또는 Debian에서는 다음 명령으로 네이티브 의존성을 설치합니다:

```bash
sudo apt update
sudo apt install libgl1-mesa-dev libx11-dev libxcursor-dev libxi-dev \
  libxrandr-dev libxkbcommon-dev libwayland-dev libfontconfig1-dev \
  libfreetype6-dev
```

이후 클론 및 빌드를 수행합니다:

```bash
git clone https://github.com/HakanSeven12/OpenCADStudio.git
cd OpenCADStudio
cargo build --release --bin OpenCADStudio
```

생성된 실행 파일은 `target/release/OpenCADStudio`(Windows에서는 `OpenCADStudio.exe`)에 저장됩니다.

Windows에서는 [rustup](https://rustup.rs)(Visual Studio Build Tools의 "C++를 사용한 데스크톱 개발" 워크로드가 포함된 MSVC 툴체인)과 Git for Windows를 설치한 뒤 터미널에서 동일한 `git clone` 및 `cargo build` 명령을 실행하면 됩니다. 추가 외부 라이브러리는 필요하지 않습니다.

### OpenCAD LISP & IDE 플러그인

LISP 엔진과 전용 IDE는 `plugins/opencad-lisp-and-ide`에 위치한 별도 빌드 플러그인입니다. 릴리스 패키지와 동일한 위치인 애플리케이션 옆에 스테이징하려면 다음을 실행하세요:

```bash
bash plugins/opencad-lisp-and-ide/tools/stage-bundled.sh target/release/plugins/opencad.lisp_and_ide
```

이 스크립트는 Bash 셸(Windows의 경우 Git Bash)이 필요합니다. 플러그인 라이브러리와 IDE를 릴리스 모드로 빌드한 뒤 `plugin.toml`과 함께 지정된 폴더로 복사하며, 다음 애플리케이션 시작 시 자동으로 로드됩니다.

### 웹(WebAssembly)

최초 1회 WebAssembly 타깃과 빌드 도구를 설치합니다:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk wasm-bindgen-cli
```

개발 서버를 실행합니다:

```bash
trunk serve
```

## 자동화 및 MCP 연동

데스크톱 바이너리는 단발성 포맷 변환, 상주형 헤드리스 자동화 서버, 그리고 AI 애플리케이션용 클라이언트 중립적 MCP 엔드포인트를 기본 지원합니다:

```bash
OpenCADStudio --export input.dwg output.dxf
OpenCADStudio --export input-r12.dxf output.dwg --target-version R14
OpenCADStudio --serve
OpenCADStudio --serve --port 4242
OpenCADStudio --mcp
```

자동화 서버는 표준 입출력(stdio) 또는 로컬 TCP 소켓을 통해 한 줄에 JSON 객체 하나씩을 주고받습니다. 자체 내장된 MCP 엔드포인트는 호환되는 모든 AI 클라이언트에 동일한 도구 세트로 실행 중인 데스크톱 에디터를 노출합니다. `audit` 및 `save_verified` 오퍼레이션은 명시적인 DWG/DXF 대상 버전, 손실 가능 레코드, 원시 DXF 핸들 참조를 검사하고 출력 파일을 다시 열어 시맨틱 매니페스트를 비교한 뒤 SHA-256 해시를 반환합니다. 클라이언트를 연결하려면 `OpenCADStudio --mcp`를 실행하도록 설정하세요. 자세한 내용은 [MCP 제어 가이드 (한국어)](../ko/automation/README.md) ([영문 원본](../automation/README.md))를 참고하세요.

## 플러그인

데스크톱 플러그인은 별도의 격리 프로세스에서 실행되며 버전 관리되는 플러그인 API를 통해 호스트와 통신합니다. 브라우저 빌드는 네이티브 플러그인을 로드하지 않습니다.

- [플러그인 아키텍처](../plugin-architecture.md)
- [플러그인 템플릿](../plugin-template/README.md)
- [플러그인 레지스트리 (한국어)](../ko/plugins/README.md) ([영문 원본](../../plugins/README.md))

## 프로젝트 문서

- [한국어 문서 허브](../ko/README.md) — 아키텍처, 자동화 API, 변경 이력, 보안 정책 한국어 번역본 모음
- [자동화 API (한국어)](../ko/automation/README.md) ([영문 원본](../automation/README.md))
- [아키텍처 규칙 및 목표 (한국어)](../ko/architecture/RULES.md) ([영문 원본](../architecture/RULES.md))
- [플러그인 아키텍처](../plugin-architecture.md)
- [테셀레이션 파이프라인](../tessellation.md)
- [보안 정책 (한국어)](../ko/SECURITY.md) ([영문 원본](../../SECURITY.md))

## 기여하기

버그 제보, 집중된 풀 리퀘스트, 번역, 문서 개선, 플러그인 기여를 환영합니다.

- 새 이슈를 등록하기 전에 기존 [이슈 목록](https://github.com/HakanSeven12/OpenCADStudio/issues)을 먼저 검색해 주세요.
- 질문과 아이디어 제안에는 [Discussions](https://github.com/HakanSeven12/OpenCADStudio/discussions)를 이용해 주세요.
- 보안 취약점은 [보안 정책](../ko/SECURITY.md)에 따라 비공개로 제보해 주세요.

애플리케이션 번역 리소스는 `locales/*/opencadstudio.ftl`에 있으며, 소스 라벨은 `crates/ocs_base/src/locale_catalog.rs`를 통해 매핑됩니다. 번역을 수정한 뒤에는 `python3 scripts/export-locales.py`를 실행해 웹 및 데스크톱 패키징 라벨을 갱신하고, `python3 scripts/test_site.py` 및 `cargo test --lib i18n::tests`로 검증하세요.

## 프로젝트 성장 추이

### 스타 추이

<a href="https://github.com/HakanSeven12/OpenCADStudio/stargazers">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://www.opencadstudio.com/star-history-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://www.opencadstudio.com/star-history-light.svg">
    <img alt="Open CAD Studio 스타 추이" src="https://www.opencadstudio.com/star-history-light.svg">
  </picture>
</a>

### 릴리스 다운로드 추이

<a href="https://github.com/HakanSeven12/OpenCADStudio/releases">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://www.opencadstudio.com/download-history-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://www.opencadstudio.com/download-history-light.svg">
    <img alt="Open CAD Studio 릴리스 다운로드 추이" src="https://www.opencadstudio.com/download-history-light.svg">
  </picture>
</a>

## 프로젝트 후원

Open CAD Studio가 업무에 도움이 된다면 [GitHub Sponsors](https://github.com/sponsors/HakanSeven12) 또는 [Patreon](https://www.patreon.com/HakanSeven12)을 통해 지속적인 개발을 후원해 주세요.

## 라이선스

Open CAD Studio는 [GNU General Public License v3.0](../../LICENSE) 라이선스에 따라 배포됩니다.
