# OpenCADStudio 변경 이력 (Changelog)

> **요약:** OpenCADStudio는 매주 월요일 00:05 UTC에 배포되는 주간 릴리스 주기를 따르며, 버전 번호는 `v<연도>.<주차>` 형식(예: `v2026.41`)을 사용합니다. 이 마스터 변경 이력은 전체 릴리스의 핵심 요약을 색인하고 [`changelogs/`](../../changelogs/)에 위치한 릴리스별 상세 변경 이력 문서로 연결합니다.

---

## 릴리스 색인 (Index of Releases)

| 릴리스 | 날짜 | 핵심 변경 사항 | 상세 문서 |
| :--- | :--- | :--- | :--- |
| **[Unreleased](../../changelogs/unreleased.md)** | *2026-12-21 ~ 현재* | 외부 참조(External References)에서 부착된 도면·이미지 이름 변경 및 직접 배치 객체를 맨 앞/맨 뒤로 이동 지원. 이미지와 PDF 언더레이를 소유 참조 아래에 표시. 복원된 도면 참조는 다시 불러오기가 성공할 때까지 `Stale` 상태 표시. 외부 참조에서 언로드된 하위 참조를 숨기고 누락 경로 확인 시 휴면 도면 읽기를 건너뜀. 도면 열기 시 읽은 부착 트리를 외부 참조가 재사용. 레이어 토글 시 변경되지 않은 블록 기하와 래스터 세부 정보를 재사용. 레이어 숨김/동결 시 그립 초기화. 그립 스냅이 뷰포트와 동일한 치수·표 그래픽을 사용하고 재사용 한도에서 인접 블록 확장을 중단. 외부 참조 팔레트 이름 필터 및 세부 동작 추가, 공유 도면을 모든 상위 참조 아래에 표시. 다른 이름으로 저장 시 IFCCAD용 JSON/CBOR 및 압축 옵션을 제공하고 파일 선택 전 변환 손실 목록 표시. ECW 이미지 부착 지원, 측량 좌표계에서 정확한 미리보기 유지, 시트 뷰포트별 대형 이미지 부분 선명화, 그립 스냅과 객체 추적 간 곡선 연산 공유. `XLA`/`XLAYER`로 선택한 객체의 참조와 레이어 확인, 세션 단위 중첩 DWG 참조 언로드, 중첩 부착이 이미 로드한 미배치 중복 참조 건너뛰기, 결합 순서를 유지하면서 해치 경계 에지 체이닝 가속, 동일 유효 지문을 가진 중복 의존성 행이 있는 DWG 참조 로드, 대규모 도면 세트에서 외부 참조 팔레트 반복 새로고침 가속, NumLock 꺼짐 상태의 숫자 키패드 `Ctrl+PageUp/PageDown` 레이아웃 전환 복구. MCP 명령 및 스크립트를 각각 단일 실행 취소(Undo) 단위로 묶고 템플릿·문단 줄바꿈·도면 공간 블록·관리 모드 파일 수정. 다중지시선 경계에 텍스트 포함, XREF 속성 문자 스타일 유지, 다수의 씬 갱신 후에도 플러그인 패널 유지. Plugin API v83 측점 방정식(station equations) 선형 생성, 동적 블록 신축(Stretch) 동작의 타 매개변수 전달 및 연쇄 동작 실행, 블록 내부 해치·참조까지 XREF 페이딩 적용, 리본 최소화 상태에서 패널 슬라이드아웃 아래 도구 영역 열린 상태 유지, 리본과 메뉴에 직교 뷰 이름 표시, MTEXT 편집기에서 복사한 줄 반복 붙여넣기, 하위 메뉴 열릴 때 상위 메뉴 위치 고정, 문자 스타일 목록에서 셰이프 파일 제외, 미리보기 없는 최근 문서에 파일 형식 표시, 가져온 지표면 편집 지원, 표고 색상(Elevation Colors)에 산악·수심·수위 기준 산악+수심 및 색각 이상자용 파랑-노랑 배색 추가. | [changelogs/unreleased.md](../../changelogs/unreleased.md) |
| **[v2026.52](../../changelogs/v2026.52.md)** | *2026-12-21* | 도면 뷰(`VIEWBASE`/`VIEWPROJ`/`VIEWSECTION`/`VIEWDETAIL`), 리뷰 노트, `SHRINKWRAP`, `CLIPBOUNDARY`, 측량 기호/라벨/그리드, 작업 공간 및 사용자 정의 우클릭 메뉴, 정지(Grading) 스위트 및 신규 지표면 도구, 관망 편집 및 `LANDXMLIMPORT` 선형, Wayland 파일 드롭/팔레트 분리 및 독립 도면 창, 이미지 다수 포함 시트의 D3D12 크래시 수정, 외부 서버 접속 전 사용자 확인, 더 빨라진 IFC 평면도, Plugin API v68–v81, 25건 이상의 동적 블록 신축 수정, 광범위한 LISP 호환성 및 10.8배 빨라진 런타임, 시트 메모리 최대 1/3 절감, 고밀도 도면 팬 속도 6배 향상, JobXML/FXL/12da 플러그인 분리 | [changelogs/v2026.52.md](../../changelogs/v2026.52.md) |
| **[v2026.51](../../changelogs/v2026.51.md)** | *2026-12-14* | 모든 수치 입력에서 단위·사칙연산 지원(`UNITMODE`/`MEASUREMENT`), Civil 구획(Parcel), 측량 계산 및 `ADJUSTNETWORK`, `PROCESSLINEWORK`/`QUICKPROFILE`/`CONFORM*`/`MCEXPORT`, Plugin API v47–v66, 선택 후광(Halo) 및 명령행 개편, JPEG 2000 및 타일형 대형 TIFF 이미지, `MOCORO`/`BSCALE`/`TRANSFORM`/`SVGOUT`, macOS SpaceMouse 및 Android 마우스 지원, 인앱 업데이트, 헤드리스 MCP, `cargo-deny`/`calamine 0.40`, 바이트 상한 캐시, 경량화된 `WireModel`/`WireGeom`, 청크 단위 와이어 컬링, CPU/RAM 병행 벤치마크 | [changelogs/v2026.51.md](../../changelogs/v2026.51.md) |
| **[v2026.49](../../changelogs/v2026.49.md)** | *2026-12-06* | Android 앱 및 스마트폰 레이아웃, OpenCAD LISP & IDE 번들 제공, 트래버스 편집기/조정 및 DEM/포인트 클라우드/토량 지표면, 팔레트 분리형 창, 선택 세트 팔레트 및 사용자 명령, `ARCTEXT`/`TCIRCLE`, 명령 단위 전체 Undo, MultiPlot PDF 및 Word/OLE 표 가져오기, 글로우 하이라이트 및 공유 GPU 아레나, MCP Streamable HTTP 및 물량산출/이격거리 오퍼레이션, Plugin API v34–v46, 신규 크레이트 7종 분리, 보안 및 CI 강화 | [changelogs/v2026.49.md](../../changelogs/v2026.49.md) |
| **[v2026.48](../../changelogs/v2026.48.md)** | *2026-11-29* | **Mesh** 탭 추가, **Surface** 탭 완성 및 glTF 가져오기, `IFC2PLAN` 및 중첩/IFCCAD/DXF 외부 참조, 기하 정리(Geometry Cleanup), Civil 3D 점 생성(Create Points), 지연 `TAN`/`PER`, `TT`/`TK`/점 필터/`NAMEDSEL`/`CUTBASE`, BricsCAD 가시성 상태, `.dsd` `PUBLISH` 및 인메모리 플롯 미리보기, 통합 타이틀 바 및 `INTERFACESETTINGS`, 듀얼 백엔드 헤드리스 캡처 및 MCP 비전, Plugin API v29–v33 및 비-UI 스레드 실행, 10개 PR 보안 강화 및 `ocs_base`/`ocs_model`/`ocs_io` 크레이트 분리, `parry` BVH 및 다각형·대용량 도면 가속 | [changelogs/v2026.48.md](../../changelogs/v2026.48.md) |
| **[v2026.47](../../changelogs/v2026.47.md)** | *2026-11-22* | Solidcore B-rep 및 Surface 탭, `SOLIDEDIT`/`STEPOUT`/`EXPORTDWF`, 솔리드 LOD 및 음영 3D 플롯, 문자 편집기/`FIND`/`EATTEDIT` 전면 개편, `ADCENTER` 및 `INSERTOBJ`, Civil 3D 저작 도구, Plugin API v24–v27 및 `PanelScene` S01, 워커 오프로드 파일 읽기 및 패닉 가드, `--low-memory` 및 Linux/macOS `mimalloc` 적용 | [changelogs/v2026.47.md](../../changelogs/v2026.47.md) |
| **[v2026.46](../../changelogs/v2026.46.md)** | *2026-11-15* | UI 키트 및 Studio Dark 테마 재설계, `GEOGRAPHICLOCATION` 및 GeoPDF 배치/내보내기, `ETRANSMIT` ZIP 패키징, 주석 축척 및 치수/다중지시선/문자 스타일 관리자, Civil 3D 객체, `LINETYPE` 관리자, 표 수식 및 `PASTESPEC` 데이터 링크, `ASSISTANT` AI 팔레트, Plugin API v19–v23, 배치형 Python `ocs` 프리미티브, `mimalloc` 및 씬/텍스트 LRU 캐시 | [changelogs/v2026.46.md](../../changelogs/v2026.46.md) |
| **[v2026.45](../../changelogs/v2026.45.md)** | *2026-11-08* | 도면 내 필터 및 신속 선택/`FILTER`가 통합된 레이어 관리자, 표 전면 개편(셀 스타일, 인플레이스 편집, 채우기 그립), 플러그인 연동 쿼드 커서 메뉴, 반전(Flip) 매개변수 및 매개변수 관리자, `BLOCKREPLACE`/`XPLODE`, `HATCH`/`OFFSET`/`MATCHPROP`/`SELECT` 호환성 강화, 주석 축척 및 복합 선종류, SVG 가져오기, CUI/빠른 실행 도구 모음, `TRIM`/OSNAP/OTRACK 성능 개선 | [changelogs/v2026.45.md](../../changelogs/v2026.45.md) |
| **[v2026.44](../../changelogs/v2026.44.md)** | *2026-11-01* | IFCX 및 변환기 상호운용을 갖춘 공유 OpenCADDocument 모델 전환, 치수/다중지시선/문자/표 개편, 리본 재설계, 레이어 도구, Plugin API 14, MCP 인텐트 도구, 플롯/가져오기/성능 수정 | [changelogs/v2026.44.md](../../changelogs/v2026.44.md) |
| **[v2026.43](../../changelogs/v2026.43.md)** | *2026-10-25* | 동적 블록 저작 확장, QuickCalc, `HATCH` 편집, 가져오기/내보내기 확장, 플러그인 그립, 제도 도구 및 전반적 안정성 향상 | [changelogs/v2026.43.md](../../changelogs/v2026.43.md) |
| **[v2026.42](../../changelogs/v2026.42.md)** | *2026-10-18* | 동적 블록 저작, 광범위한 포맷 가져오기(DGN, PDF, STEP, IGES, SAT, WMF, 3DS), 도킹 팔레트, 웹 버전 기능 동등성, 제도/배치 도구 | [changelogs/v2026.42.md](../../changelogs/v2026.42.md) |
| **[v2026.41](../../changelogs/v2026.41.md)** | *2026-10-11* | 시트 세트 관리자(`SHEETSET`), `COUNT` 명령 및 실시간 표, 연관 `SWEEP`, RTL 문자 레이아웃, 치수 스타일 양 끝 개별 화살촉(`DIMBLK1`/`DIMBLK2`), GPU 옵션(Metal/OpenGL) | [changelogs/v2026.41.md](../../changelogs/v2026.41.md) |
| **[v2026.40 / v2026.40.1](../../changelogs/v2026.40.md)** | *2026-10-05* | `FIELD` 명령 및 대화상자, `ATTDEF` 호환성 완성, 블록 팔레트, MCP DeepZoom 피라미드 타일링 및 SoM 시각 ID 스탬프, DWF/DGN 언더레이, `DYNMODE`, TrueType 임베딩 PDF, 즉시 레이어 토글 | [changelogs/v2026.40.md](../../changelogs/v2026.40.md) |
| **[v2026.39](../../changelogs/v2026.39.md)** | *2026-09-27* | 블록 생성 및 `WBLOCK` 대화상자, Enter 자동완성 실행, Python Host Model 아키텍처, 파라메트릭 구속조건 호환성, `XCLIP` 경계 클리핑, 트랙패드 팬/핀치 줌, 테셀레이션 성능 최적화 | [changelogs/v2026.39.md](../../changelogs/v2026.39.md) |
| **[v2026.38](../../changelogs/v2026.38.md)** | *2026-09-20* | 2D 기하 구속 엔진(`GEOMCONSTRAINT`), 외부 참조(`XREF`) 전면 개편, 3D OSNAP 시스템(22.7배 가속), `DSETTINGS` 및 `ALIASEDIT`, 연관 뷰포트 치수, 3D SpaceMouse, Windows 인쇄 | [changelogs/v2026.38.md](../../changelogs/v2026.38.md) |

---

## [Unreleased] - 2026-12-21

> **요약:** 아직 릴리스 요약이 작성되지 않았습니다. [전체 Unreleased 변경 노트](../../changelogs/unreleased.md)를 확인하세요.

## [v2026.52] - 2026-12-21

> **요약:** 배치(Layout) 위 **도면 뷰**(`VIEWBASE`, `VIEWPROJ`, `VIEWSECTION`, `VIEWDETAIL`, `VIEWUPDATE`), 도면 내부에 저장되는 **리뷰 노트**, `SHRINKWRAP`, `CLIPBOUNDARY`, 측량 기호·라벨·그리드·범례, `ARRAYCLASSIC`, `BSAVEFILE`, `WMFOUT`, `CLOSEALL`, `WSSAVE`를 지원하는 작업 공간(Workspace), 사용자 명령을 담을 수 있는 우클릭 메뉴; 표고 편집기·전환 구간·채우기를 갖춘 **정지(Grading)** 스위트와 신규 지표면 도구(`SURFACEOFFSET`, `SURFACETIE`, `SURFACEINTERSECT`, `CREATECOMPOSITESURFACE`, `SURFACEEXTRACT`, 유역 및 경사 밴드), 특성 창에서의 관망 편집 및 `LANDXMLIMPORT` 평면/종단 선형; **Wayland** 파일 드롭, 팔레트 분리 및 도킹, 독립 도면 창, 이미지가 많은 시트의 D3D12 크래시 수정; 도면이 외부 서버에 접촉하기 전 **사용자에게 먼저 허용 여부 확인**; 선·블록·외부 참조로 삽입 가능하고 약 4배 빨라진 IFC 평면도 생성; **Plugin API v68–v81**; 25건 이상의 동적 블록 신축 수정 및 대폭 넓어진 LISP 호환성; 시트 메모리 사용량 최대 1/3 절감, 고밀도 도면 팬 프레임 시간 36 ms → 6 ms 단축, 무거운 솔리드 도면 표시 시간을 분 단위에서 초 단위로 단축, 약 10배 빨라진 LISP 런타임. JobXML, FXL, 12da 가져오기와 `ADJUSTNETWORK`는 코어에서 플러그인으로 분리되었습니다. 자세한 내용은 [v2026.52 전체 릴리스 노트](../../changelogs/v2026.52.md)를 참고하세요.

## [v2026.51] - 2026-12-14

> **요약:** 모든 입력 값에서 **단위와 사칙연산**(`2m`, `5'6"`, QuickCalc 변수)을 지원하고 `UNITMODE`, `MEASUREMENT` 및 야드파운드법 대응 해치·선종류·명령 기본값 적용; Civil **구획(Parcel)** 스위트(배치 도구, 스타일, 라벨, 표), JobXML 측량 계산 및 최소제곱법 `ADJUSTNETWORK`, `PROCESSLINEWORK`, `QUICKPROFILE`, `CONFORM*` 보고서, `MCEXPORT` 추가; **Plugin API v47–v66**(호스트 구동 엔티티 읽기/쓰기, 선언형 명령, 호스트 페이징 표, 탭, 툴팁, 피커, 영역 디코더); 개편된 **선택 후광(Selection Halo)** 및 명령행(인라인 자동완성, `DYNPROMPT`, LISP `λ` 배지); JPEG 2000 및 타일형 대용량 TIFF 이미지; `MOCORO`, `BSCALE`, `TRANSFORM`, `HATCHGENERATEBOUNDARY`, `SVGOUT`; macOS SpaceMouse 지원, Android 마우스의 정식 마우스 입력 처리 및 인앱 업데이트; SSE 알림을 지원하는 헤드리스 MCP; `cargo-deny` 및 `calamine 0.40`; 바이트 상한 캐시, 슬림화된 `WireModel`/`WireGeom`, 청크 와이어 컬링, 무할당 조회/지문 계산, 더 가벼워진 열기·저장·XREF·DGN 가져오기 경로. 자세한 내용은 [v2026.51 전체 릴리스 노트](../../changelogs/v2026.51.md)를 참고하세요.

## [v2026.49] - 2026-12-06

> **요약:** 첫 **Android** 앱 배포(arm64 APK, 터치 제스처, 스마트폰 레이아웃); 약 100개의 호환성 PR과 67.5% 빨라진 평가기를 갖춘 **OpenCAD LISP & IDE** 기본 번들 플러그인 탑재; **트래버스 편집기 및 조정(Traverse Editor & Adjustment)**, DEM/GeoTIFF/포인트 클라우드 기반 지표면, 격자·토량 지표면, 도킹형 **점 생성(Create Points)** 팔레트 및 `IMPORTPOINTS` 추가; 도킹과 Windows 창 스냅을 지원하는 팔레트 창 분리(tear-out); **선택 세트(Selection Sets)** 팔레트, **사용자 명령**, `ARCTEXT`, `TCIRCLE`, 우클릭 드래그 이동/복사 및 명령 단위 전체 Undo; 모델 공간 **MultiPlot** PDF 일괄 출력, Word/DOCX 가져오기 및 OLE Office 표 지원; 호버/선택 글로우와 단일 공유 GPU 아레나; Streamable HTTP 기반 MCP 및 물량산출·이격거리·스크립트·명령 오퍼레이션; **Plugin API v34–v46**; `ocs_ui`/`ocs_render`/`ocs_session`/`ocs_commands`/`ocs_prefs`/`ocs_mcp`/`ocs_expr` 크레이트 분리; 10개 PR 규모의 보안 및 CI 강화. 자세한 내용은 [v2026.49 전체 릴리스 노트](../../changelogs/v2026.49.md)를 참고하세요.

## [v2026.48] - 2026-11-29

> **요약:** **Mesh** 리본 탭 추가, **Surface** 탭 완성, Solidcore 업그레이드(`8d1db50`), glTF/GLB 메시 가져오기(`#3779`), 프록시/애플리케이션 객체 `EXPLODE` 지원; 편집 가능한 평면도를 추출하는 `IFC2PLAN`과 네이티브 중첩/IFCCAD/DXF/IFC 외부 참조 도입; 검토 모드와 백그라운드 스캔을 갖춘 **기하 정리(Geometry Cleanup)**(`GEOMETRYCLEANUPOPEN`/`GEOMETRYCLEANUPCLOSE`) 출시; 지연 `TAN`/`PER` 첫 점 지정, `TT`, 7점 OTRACK, `TRACKING`(`TK`), `.X`/`.XY` 점 필터, `NAMEDSEL`, `CUTBASE`, AutoSnap 자석, `Tab`/`Shift+Tab` 스냅 순환, 객체 스냅 및 도킹형 측면 툴바, `MODEMACRO`/`$M=` DIESEL 표현식, `LAYOUT Template`, `DWGUNITS` 축척 프롬프트, `UCS Object`, BricsCAD 파라메트릭 가시성 상태 등 정밀 제도 확장; Civil 3D **점 생성** 스위트와 문법 기반 관망/구획/지표면 속성 구현; PDF 하이퍼링크·그라디언트·압축 스트림을 포함한 다중 도면 `.dsd` `PUBLISH`, 인메모리 플롯 미리보기, `DWF6 ePlot.pc3`, 인쇄 해상도 이미지 저장 지원; 통합 타이틀 바, `INTERFACESETTINGS` 팝오버(`kit::form`), **Files** 팔레트, 시작 페이지 최근 파일 고정, **우즈베크어(`uz-UZ`)** 추가 및 `zh-CN`/`hu-HU`/`fr-FR`/`zh-TW` 번역 완비; 레이아웃 범위 DeepZoom 피라미드와 `vision.rs` 그라운딩을 갖춘 듀얼 백엔드 헤드리스 오프스크린 캡처(`wgpu` + CPU `resvg`), 자동화 `key` 오퍼레이션, **Plugin API v29–v33**(`PanelSurface` S02–S08 + MCP 동등성, 폴더/날짜 피커, 다중/컨텍스트 리본 탭, `OCS_LANGUAGE`, 비-UI 스레드 명령 실행); `ocs_base`/`ocs_model`/`ocs_io` 크레이트 추출과 병행한 10개 PR 보안·파서 강화; `parry2d`/`parry3d` BVH 및 절두체 컬링, 다각형/XCLIP 오버레이, 공유 뷰포트 와이어 세트, 단일 패스 `PURGE`, 배치형 `DGNIMPORT`, 대용량 도면 열기/특성 창 대폭 가속. 자세한 내용은 [v2026.48 전체 릴리스 노트](../../changelogs/v2026.48.md)를 참고하세요.

## [v2026.47] - 2026-11-22

> **요약:** 3D 모델링을 Solidcore 기반으로 이전하고 **Surface** 리본 탭, `SOLIDEDIT`/`IMPRINT`/`XEDGES`, 정밀 B-rep을 내보내는 `STEPOUT`, 화면 표시 LOD(½ 및 ¼), `VISUALSTYLES` 관리자 및 음영/은선 3D 플롯 구현; `EXPORTDWF` 및 DWF 래스터 이미지/드로우 오더 지원, `ADCENTER` 디자인 센터, `INSERTOBJ` 문서 OLE 패키징, `PNGOUT`/`JPGOUT`/`BMPOUT`/`TIFOUT`, `POPMENU`, `ADDVERTEX`/`DELVERTEX`, `GAPCHECK`, `ALIGNSPACE`, 클릭 박스 기반 `Fence`/`WPolygon`/`CPolygon` 선택 추가; Civil 3D 저작 및 읽기 오퍼레이션 확장; **문자 편집기(Text Editor)** 리본 탭, `FIND`, `EATTEDIT`, 필드 수식 칩, 표 스타일/문자 스타일 카드 레이아웃 전면 개편; Plugin API v24–v27(`on_undo_step`, MCP `plugin_call`, `CustomPropertiesSet`, `DocumentChangedDelta`, `InteractiveInputKind::TextInput`, `PanelScene` S01, `PanelStyle::Form`, Python `request_drag`) 배포; 15개 이상의 블로킹 파일 읽기 경로를 `update_root` 패닉 가드와 함께 백그라운드 워커로 이전; `--low-memory`, Linux/macOS `mimalloc`, 2D 롤오버 하이라이트 캐싱, 인스턴싱 솔리드 윤곽선, 상주 와이어 회수/공유/궤도 컬링, 증분 블록/Undo 예산 무효화, 배치 뷰포트 LRU 상한 적용. 자세한 내용은 [v2026.47 전체 릴리스 노트](../../changelogs/v2026.47.md)를 참고하세요.

## [v2026.46] - 2026-11-15

> **요약:** UI 키트, 아이콘, 메뉴, 드롭다운, 문서 탭, 시작 페이지를 재설계하고 Studio Dark 테마 추가; `GEOGRAPHICLOCATION`, `PDFATTACH` GeoPDF 자동 좌표 배치, 공간정보(Geospatial) PDF 내보내기, 완전한 `ETRANSMIT` ZIP 패키징 구현; 주석 축척, 치수/다중지시선/문자 스타일 관리자 및 표 수식/데이터 링크 확장; Civil 3D 디코딩 및 동적 블록 매개변수 그립 작업 흐름 심화; `ASSISTANT` AI 채팅 팔레트, Plugin API v19–v23, 배치형 Python `ocs` 프리미티브, `?embed=1` 웹 브리지 추가; 텍스트 셰이핑, 씬 캐시, 동적 블록, 선택, `mimalloc` 전반의 대규모 성능 향상 달성. 자세한 내용은 [v2026.46 전체 릴리스 노트](../../changelogs/v2026.46.md)를 참고하세요.

## [v2026.45] - 2026-11-08

> **요약:** 도면 내 레이어 필터와 공통 선택 필터 엔진을 갖춘 레이어 관리자 재구축, 셀 스타일·인플레이스 편집·채우기 그립을 포함한 표 전면 개편, `BLOCKREPLACE`/`XPLODE` 및 플러그인 서피스를 지원하는 쿼드 커서 메뉴 추가, 동적 블록 저작 확장(반전 매개변수, 순서 있는 액션 후속 처리, 매개변수 관리자), `HATCH` 섬(island)/경계 처리 고도화, 주석 축척 및 복합 선종류, `COMPARE`, `BURST`, `XBIND`, `PREVIEW`/`PUBLISH`, SVG 가져오기 추가, `TRIM`/OSNAP/OTRACK/뷰포트 전반의 폭넓은 성능 개선. 자세한 내용은 [v2026.45 전체 릴리스 노트](../../changelogs/v2026.45.md)를 참고하세요.

## [v2026.44] - 2026-11-01

> **요약:** IFCX 열기/저장과 변환기 기반 상호 호환을 지원하는 공유 OpenCADDocument 모델로 도면 데이터베이스 이전, 치수·다중지시선·문자 편집·표·레이어 작업 흐름 전면 개편, 리본 및 명령 검색 재설계, 플러그인 호스트·자동화·MCP 인터페이스 확장, 플롯·가져오기·스냅·다국어·성능 전반의 개선 제공. 자세한 내용은 [v2026.44 전체 릴리스 노트](../../changelogs/v2026.44.md)를 참고하세요.

## [v2026.43] - 2026-10-25

> **요약:** 동적 블록 저작 및 편집 확장, QuickCalc와 풍부한 기하 작업 흐름 추가, 도면 교환 및 자동화 고도화, 제도·주석·플롯·렌더링·안정성 전반의 개선 제공. 자세한 내용은 [v2026.43 전체 릴리스 노트](../../changelogs/v2026.43.md)를 참고하세요.

## [v2026.42] - 2026-10-18

> **요약:** 동적 블록 저작 및 평가, DGN/PDF 및 다양한 2D/3D 포맷 가져오기 작업 흐름, 현대적인 도킹 및 그래픽 속성 작업 공간, 웹/PWA 개선, 제도·배치·자동화·플러그인·파일 호환성 업데이트를 대거 포함한 주요 릴리스입니다.

### 🌟 주요 하이라이트
* **동적 블록 저작 (Dynamic Block Authoring):** 이동(Move), 축척(Scale), 회전(Rotate), 반전(Flip), 신축(Stretch), 극좌표 신축(Polar Stretch), 배열(Array), 가시성(Visibility), 조회 테이블(Lookup tables), 블록 속성 테이블 등 네이티브 매개변수와 액션을 위한 블록 편집기 작업 흐름을 추가했습니다. 평가된 블록 참조는 정의 및 매개변수 변경에 즉시 반응합니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **가져오기 및 변환 (Import and Conversion):** DGN, 3D Studio, SAT/ACIS, STEP, IGES, WMF를 위한 `IMPORT`/`DGNIMPORT` 작업 흐름과 PDF 기하 가져오기 및 SHX 문자 인식을 추가했습니다. STEP/IGES 곡면과 색상, DGN 셀과 문자 처리를 개선하고 리더 보안을 강화했습니다. *(기여: [@ramox81](https://github.com/ramox81), [@HakanSeven12](https://github.com/HakanSeven12), [@sclMAX](https://github.com/sclMAX))*
* **작업 공간 및 그래픽 속성 (Workspace and Graphic Attributes):** 도킹/플로팅 팔레트 그룹, 세로 아이콘 레일, 자동 숨김 동작, 드래그 가능한 탭, 그래픽 속성 팔레트를 추가했습니다. *(기여: [@MarcelP102](https://github.com/MarcelP102))*
* **웹 및 파일 작업 흐름 (Web and File Workflows):** 브라우저 제자리 저장(in-place save), PWA 오프라인 사용 및 복구, 웹 워커 기반 파일 작업, 웹 플롯 미리보기, 확장된 이미지 처리를 추가했습니다. *(기여: [@afonsop](https://github.com/afonsop))*
* **제도 및 배치 (Drafting and Layout):** `-VIEW` 프리셋, `DVIEW` 비틀기(twist), `MVSETUP`, `PUBLISH`, `TXT2MTXT`, `ATTMAN`, 풍부해진 `REFEDIT`, 배치 뷰포트 생성·복사를 추가하고 선택, 스냅, `STRETCH`, `TRIM`/`EXTEND`, 측정 도구를 개선했습니다. *(기여: [@ramox81](https://github.com/ramox81), [@HakanSeven12](https://github.com/HakanSeven12), [@gianlucafiore](https://github.com/gianlucafiore))*
* **자동화 및 플러그인 (Automation and Plugins):** MCP 사전 검증(preflight), 동적 엔티티 스키마, 배치 바인딩, 전문 가이드를 확장하고 플러그인 참조 전용 엔티티 및 플러그인 정의 엔티티 라벨을 추가했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi), [@YsDirector](https://github.com/YsDirector), [@schoeller](https://github.com/schoeller))*

---

## [v2026.41] - 2026-10-11

> **요약:** `.dst` 프로젝트를 지원하는 시트 세트 관리자(`SHEETSET`), 동적 표 생성 기능을 갖춘 자동 엔티티 개수 산출(`COUNT`) 명령 및 팔레트, 네트워크 통합형 연관 스윕 곡면(`SWEEP`), `MTEXT`의 완전한 우→좌(RTL) 문자 레이아웃, 치수 스타일 양 끝 독립 화살촉(`DIMBLK1`/`DIMBLK2`), 표 셀 스타일 재지정, GPU 하드웨어 선택 옵션(Metal/OpenGL), MCP 차분 캡처 페이로드 최적화 및 제도·플롯·공간 인덱싱·메모리 전반의 수정을 도입한 주요 마일스톤 릴리스입니다.

### 🌟 주요 하이라이트
* **시트 세트 관리자 (`SHEETSET`):** 시트 세트 관리자 팔레트, `.dst` 프로젝트 마법사, 도면 간 시트 필드 연동, 도면 잠금 파일 조율, 백그라운드 시트 열기를 완비했습니다. *(기여: [@ramox81](https://github.com/ramox81), [@HakanSeven12](https://github.com/HakanSeven12))*
* **자동 엔티티 개수 산출 (`COUNT`):** 모델 공간 전체 또는 지정 경계 내 대화형 블록 집계, 충돌 진단, 실시간 평가 집계 표 삽입을 지원합니다. *(기여: [@ramox81](https://github.com/ramox81), [@HakanSeven12](https://github.com/HakanSeven12))*
* **연관 스윕 곡면 및 3D 모델링:** 경로 기준점, 연귀(miter) 코너 이력, B-rep `MASSPROP`, 곡선 간격띄우기/모깎기를 지원하는 네트워크 추적형 연관 스윕 곡면(`SWEEP`)을 추가했습니다. *(기여: [@ramox81](https://github.com/ramox81), [@HakanSeven12](https://github.com/HakanSeven12))*
* **고급 타이포그래피 및 표 셀 재지정:** `MTEXT`의 완전한 우→좌(RTL) 문자 렌더링, 셰이핑·회전된 문자 필드의 정밀 경계 상자, 자동 수식 갱신이 연동되는 인플레이스 표 셀 스타일 재지정을 지원합니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **치수 스타일 양 끝 독립 화살촉 (`DIMBLK1`/`DIMBLK2`):** 시작·끝 지시선의 화살촉을 개별 지정하고 실시간 미리보기에 즉시 동기화합니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **GPU 플랫폼 라우팅 및 하드웨어 정보:** 하드웨어 인지 백엔드 라우팅(macOS Metal, 구형 하드웨어용 OpenGL 폴백), 정보(About) 창의 하드웨어 표시, 전용 그래픽 옵션 탭을 추가했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*

---

## [v2026.40 / v2026.40.1] - 2026-10-05 *(철회된 v2026.40을 v2026.40.1이 대체)*

> **요약:** 2026년 40주 차 주요 릴리스입니다(철회된 `v2026.40` 대체). 대화형 `FIELD` 평가 명령 및 대화상자, 완전한 `ATTDEF` 속성 정의 작업 흐름, 드래그 앤 드롭 삽입을 지원하는 탭 기반 블록 팔레트 개편, MCP 비전 도구를 위한 다중 해상도 피라미드 DeepZoom 타일링 및 Set-of-Marks 시각 ID 스탬핑, DWF/DGN 및 포인트 클라우드 언더레이 지원, 동적 입력 제어(`DYNMODE`), 스크립트 엔진(`.scr`) 개선, TrueType 임베딩 폰트 PDF 내보내기, 부드러운 지수 줌 내비게이션을 도입했습니다. 또한 CPU 재테셀레이션 없는 즉시 레이어 가시성 토글, 3D 원기둥 높이 입력 검증, 로드 시 누락된 `BLOCK`/`ENDBLK` 센티넬 복구, MCP 서버 요청 수명주기 및 취소 처리 안정화 핫픽스를 포함합니다.

### 🌟 주요 하이라이트
* **즉시 레이어 가시성 토글:** CPU 재테셀레이션 패스를 실행하지 않고 GPU 배치에서 직접 가시성 상태를 전환합니다. *(기여: [@HakanSeven12](https://github.com/HakanSeven12))*
* **`FIELD` 평가 시스템 및 대화상자:** 문자/MText 실시간 필드 평가, 표 수식, 블록 자리표시자, 플롯 시점 자동 갱신을 지원합니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **속성 정의 (`ATTDEF`) 호환성 완성:** `ATTDEF`/`-ATTDEF` 대화상자, 태그 가시성 관리, 리본 통합을 완성했습니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **블록 팔레트 개편:** 분류 탭(현재 도면, 최근 항목, 즐겨찾기)과 드래그 앤 드롭 삽입 기능을 갖춘 새로운 블록 팔레트를 도입했습니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **MCP 다중 스케일 피라미드 타일링 (DeepZoom):** 온디맨드 캐시 다중 해상도 피라미드 타일링 프로토콜(`manifest.json` 및 `tile/{level}/{x}/{y}`)로 LLM 비전 에이전트가 토큰 예산을 초과하지 않고 고밀도 도면을 정밀 탐색할 수 있습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **Set-of-Marks 시각 그라운딩 및 비전 ID 스탬프:** 뷰포트 캡처 내 엔티티 중심에 고대비 번호 배지를 스탬핑하고 태그와 핸들·월드 경계를 양방향 매핑하는 그라운딩 매니페스트를 제공합니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **시각 차분 스트리밍 및 공간 좌표계:** `_spatial` 하위의 표준 WCS 공간 메타데이터와 변경 영역 크롭(`diff_mode: crop`)을 지원하는 시각 비교 엔진(`compute_visual_diff`)을 도입했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **도면 로드 센티넬 복구:** 로드 시 누락된 `BLOCK`/`ENDBLK` 센티넬을 자동 보완하여 크래시와 데이터베이스 손상을 방지합니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **PDF TrueType 폰트 임베딩:** 벡터 PDF 내보내기에 서브셋 TrueType 폰트를 직접 내장합니다. *(기여: [@Chrisyeh1983](https://github.com/Chrisyeh1983))*

---

## [v2026.39] - 2026-09-27

> **요약:** 초기 Python Host Model 플러그인 아키텍처, 완전한 치수·기하 파라메트릭 구속조건 호환성(선형, 정렬, 각도, 반지름, 지름), 대화형 블록 정의(`BLOCK`/`BMAKE`) 및 블록 파일 쓰기(`WBLOCK`) 대화상자, 명령행 Enter 자동완성 즉시 실행, `XCLIP` 경계 클리핑 도구, 개편된 PDF/XREF 언더레이 통합 패널, 대화형 플러그인 명령 미리보기, 트랙패드 제스처 내비게이션(팬 및 핀치 투 줌), 대규모 렌더링·테셀레이션 성능 최적화, 견고한 미터법 도면 템플릿 기본값을 도입한 마일스톤 릴리스입니다.

### 🌟 주요 하이라이트
* **블록 정의 (`BLOCK`/`BMAKE`) 및 `WBLOCK` 대화상자:** 화면 선택 연동, 기준점 좌표 피커, 단위 설정, 외부 파일 블록 내보내기를 갖춘 대화형 블록 생성 창을 추가했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **명령행 자동완성 및 아키텍처 모듈화:** Enter 키 입력 시 강조된 자동완성 제안을 즉시 실행하며, 11,500줄 규모의 단일 명령 드라이버를 깔끔한 도메인 모듈로 분리했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **Python Host Model 및 플러그인 아키텍처:** CAD 엔티티 자료구조와 자동화 API를 갖춘 임베디드 Python 런타임 호스트 기반을 구축했습니다. *(기여: [@felixriestra](https://github.com/felixriestra))*
* **파라메트릭 구속조건 호환성 완성:** 기하 및 치수 구속 도구 세트(선형, 정렬, 각도, 반지름, 지름)를 완비했습니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **테셀레이션 및 파이프라인 성능 최적화:** 폴리라인 호 테셀레이션 샘플링을 최적화하고, 얇은 폴리라인의 광폭 채우기를 우회하며, 구속조건 글리프를 메모이제이션하고 선택 그립 상한을 4,096개로 제한했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **경계 클리핑 (`XCLIP`):** 외부 참조와 블록 삽입에 대한 다각형 및 직사각형 클리핑 경계를 지원합니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **트랙패드 내비게이션 제스처:** 부드러운 두 손가락 패닝과 핀치 투 줌 제스처를 지원합니다. *(기여: [@swit33](https://github.com/swit33))*

---

## [v2026.38] - 2026-09-20

> **요약:** 2D 기하 구속 엔진(수평, 수직, 동심, 부드럽게, 대칭, 같음, 고정, 자동 구속), 외부 참조(XREF) 관리자 전면 개편, 추적 속도가 22.7배 빨라진 독립 3D 객체 스냅 엔진, 현대화된 `DSETTINGS` 대화상자, `ALIASEDIT` 명령 별칭 관리자, 연관 도면 공간 뷰포트 치수, Windows용 3Dconnexion SpaceMouse 내비게이션, 포괄적인 Windows 인쇄 및 CTB 라우팅, 컨텍스트 우클릭 메뉴, 3D 포맷 수정(STEP/OBJ)을 담은 대규모 기반 릴리스입니다.

### 🌟 주요 하이라이트
* **외부 참조 (XREF) 관리자 전면 개편:** 트리/목록 뷰, 크기 조절 가능한 열, 상태 감지(로드됨, 언로드됨, 변경됨/stale, 고아 참조/orphaned), 분리/다시 로드/바인드/경로 변경 작업 및 분할 툴바를 갖춘 도킹 팔레트를 도입했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **독립 3D 객체 스냅 시스템 및 성능 혁신:** 6개 모드를 지원하는 3D OSNAP 엔진과 함께 커서 스냅 추적의 광역 탐색 및 접선 게이팅 속도를 22.7배 향상시켰습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **제도 설정 (`DSETTINGS`) 및 `ALIASEDIT` 현대화:** 그리드/스냅 간격 편집이 가능한 탭 구조의 `DSETTINGS` 대화상자와 단축키 편집기 수준의 `ALIASEDIT`를 제공했습니다. *(기여: [@KarimJerbi](https://github.com/KarimJerbi))*
* **기하 파라메트릭 구속 엔진:** `AUTOCONSTRAIN`과 대화형 `CONSTRAINTBAR`를 포함한 2D 구속 엔진을 도입했습니다. *(기여: [@ramox81](https://github.com/ramox81))*
* **폴리라인 호 및 간격띄우기 그립 편집:** 연결된 기하 형상을 보존하면서 LWPOLYLINE 호 반지름 그립 편집과 평행 세그먼트 오프셋 그립 편집을 지원합니다. *(기여: [@MarcelP102](https://github.com/MarcelP102))*
* **Fusion 테마 및 UCS 면/객체 정렬:** Fusion Black 및 Fusion White 비주얼 테마, 대화형 스케치 모드, 3D 솔리드 면에 직접 UCS를 정렬하는 `UCS FACE` 기능을 추가했습니다. *(기여: [@dasmatus](https://github.com/dasmatus))*
* **연관 뷰포트 치수:** 배치 뷰포트에서 3D 모델 기하와 동적으로 연동되는 연관 치수 기입을 지원합니다. *(기여: [@HakanSeven12](https://github.com/HakanSeven12), [@CiberNin](https://github.com/CiberNin), [@kevin9327](https://github.com/kevin9327))*
* **3Dconnexion SpaceMouse 지원:** Windows에서 네이티브 6자유도(6-DOF) 컨트롤러 내비게이션을 지원합니다. *(기여: [@HakanSeven12](https://github.com/HakanSeven12))*
* **Windows 플롯 및 인쇄 서브시스템:** 안정적인 DEVMODE 쿼리, 사용자 정의 용지 라우팅, 관대한 CTB 로더를 구현했습니다. *(기여: [@HakanSeven12](https://github.com/HakanSeven12), [@CiberNin](https://github.com/CiberNin))*
