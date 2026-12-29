# 스캔/래스터 2D PDF → 벡터 CAD(DXF/DWG) 고도화 구현 계획

## Goal Description

현재 OpenCADStudio의 [`PDFIMPORT`](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/commands/PDFIMPORT.md)는 **표준 벡터 PDF**([`pdf_vector.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_render/src/scene/model/pdf_vector.rs#L1-L35))를 `LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`, `SPLINE`, `MTEXT` 등 편집 가능한 DXF/DWG 엔티티로 변환할 수 있지만, **스캔/래스터 PDF**는 PNG 이미지로 첨부하거나 [`embedded_raster`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_import.rs#L686-L746)를 통해 최대 32,768개의 컬러 `SOLID` 사각형으로 내장할 뿐 선·호·문자로 복원하지 못합니다.

본 계획의 목표는 **외부 도구(Inkscape 등) 없이 OpenCADStudio 내부 UI에서**, 그리고 **한글이 절대 깨지지 않는 종단간(E2E) 무손실 조건** 아래 다음을 가능하게 하는 것입니다.

1. **스캔/래스터 2D PDF → 편집 가능한 CAD 벡터(`LINE`/`ARC`/`CIRCLE`/`LWPOLYLINE`) 자동 변환**
2. **한글 무손실(E2E) 보장**: PDF 텍스트 추출(NFD→NFC 정규화·누락 경고) → 한글 폰트 자동 폴백(`arial.ttf` 깨짐 방지) → `MTEXT`/레이어명/파일명 UTF-8 유지 → DXF/DWG 저장·재열기 검증 → 스캔 한글 OCR(`kor+eng`) 연동
3. **선 두께·역할 기반 레이어 자동 분류 (`PDF_Geometry`, `PDF_Text`, `PDF_Images` 등)**
4. **DXF/DWG로 즉시 저장(`SAVEAS`) 및 기존 `Undo`, 블록 삽입, 스크립트(`-PDFIMPORT`) 워크플로우와 완전 호환**

```mermaid
flowchart LR
  A["PDF 페이지\n(pdf_vector::page_content_by_layer)"] --> B["벡터 / 텍스트\n(기존 pdf_import::convert)"]
  B --> B1["한글 무손실 보정\n(NFD→NFC · CMap 누락 경고 · 한글 폰트 폴백)"]
  A --> C["래스터 이미지\n(ImportResult::images)"]
  C -->|"Attach PNG (기존)"| D1["IMAGE 엔티티"]
  C -->|"Embed SOLID (기존)"| D2["컬러 SOLID (≤32,768)"]
  C -->|"Trace (신규: ocs_raster_trace)"| P0["(Phase 3) 한글/영문 OCR\n→ 영역 마스킹 + MTEXT(PDF_Text)"]
  P0 --> P1["전처리\n(그레이→Sauvola 이진화→기울기 보정→노이즈 제거)"]
  P1 --> P2["추출\n(중심선 세선화 / 윤곽선)"]
  P2 --> P3["CAD 정규화\n(RDP 단순화→직교 스냅→병합→선/호/원 피팅)"]
  P3 --> E["EntityType + LayerNaming\n(PDF_Geometry / PDF_Traced)"]
  B1 --> F["하나의 Undo 단계로 도면 반영\n→ SAVEAS (DXF / DWG 2007+ UTF-8 권장)"]
  D1 --> F
  D2 --> F
  E --> F
```

---

## 왜 이렇게 설계해야 하는가? (핵심 설계 근거)

이 저장소의 구조·CI 규칙·실제 코드를 기준으로, 다른 대안 대신 본 설계를 택해야 하는 이유입니다.

| 설계 결정 | 이렇게 해야 하는 이유 (저장소 근거) |
| :--- | :--- |
| **1. C/C++ 라이브러리(OpenCV, Potrace C) 배제, 순수 Rust 구현** | [Cargo.toml](file:///home/antigravity/bejjang2/OpenCADStudio/Cargo.toml#L105-L108)에 `wasm target stays C-free` 원칙이 명시되어 있으며, [web-check.yml](file:///home/antigravity/bejjang2/OpenCADStudio/.github/workflows/web-check.yml)이 모든 PR·푸시에서 `wasm32-unknown-unknown` 빌드를 검사합니다. C 바인딩을 도입하면 웹 버전과 크로스 플랫폼 빌드(Linux/Windows/macOS/Android)가 깨지거나 빌드 복잡도가 폭증합니다. |
| **2. `ocs_geom` 확장 대신 별도 Layer 0 크레이트 `crates/ocs_raster_trace` 신설** | [`ocs_geom/Cargo.toml`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_geom/Cargo.toml)은 `solidcore`(NLib), `cavalier_contours`, `spade`에 의존합니다. 래스터 트레이싱을 여기에 넣으면 순수 이미지·골격 알고리즘 테스트까지 무거운 커널 의존성을 끌고 옵니다. 대신 [arch_check.py](file:///home/antigravity/bejjang2/OpenCADStudio/scripts/arch_check.py#L110-L114)의 `OTHER_CRATES` 패턴(`ocs_cloud_align`, `ocs_survey`, `ocs_tin`, `ocs_corridor`)을 따라 **의존성 없는 Layer 0 크레이트**로 분리하면 `architecture` CI를 통과하고 단독 벤치마크·단위 테스트가 매우 빠릅니다. |
| **3. 외곽선(Outline)이 아닌 중심선(Centerline) 모드를 도면 기본값으로 채택** | 일반 일러스트 벡터라이저(윤곽선 방식)는 두께가 있는 CAD 선을 **안팎 2개의 평행 폐곡선**으로 따기 때문에 치수 찍기·트림·연장이 불가능에 가깝습니다. Zhang-Suen / Guo-Hall 세선화로 중심선 1개와 선 두께(거리 변환값)를 같이 뽑아야 실제 CAD 선(`LINE`/`LWPOLYLINE`)과 `LineWeight`로 쓸 수 있습니다. (로고·채움 도형만 윤곽선 모드 제공) |
| **4. [`read_and_convert()`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_import.rs#L20-L73) 워커 스레드 지점에 삽입** | 현재 `embed_images`가 이미 워커 스레드에서 `import.images.drain(..)`을 처리합니다. 같은 위치에 트레이싱을 연결하면 **UI 프리징 없이 비동기 실행**되며, 기존 `Undo` 1단계, 블록 삽입(`as_block`), [`LayerNaming`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_import.rs#L862-L894), `SAVEAS`(DWG/DXF) 코드를 거의 수정하지 않고 재사용할 수 있습니다. |
| **5. 한글 폰트 폴백을 `arial.ttf`에서 한글 지원 폰트로 개선 (필수)** | 현재 [`font_file_for()`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_import.rs#L807-L819)는 `Helvetica`/`Times`/`Courier`만 매핑하고 나머지는 **모두 `arial.ttf`로 폴백**합니다. 한글 PDF의 `MalgunGothic`/`Gulim`/`Batang`/`NanumGothic`/`NotoSansCJKkr` 등이 설치명과 다르면 두부(`□□□`)나 깨진 글자가 발생합니다. |
| **6. PDF 유니코드 추출 시 NFD→NFC 정규화 + 미매핑 글리프 경고 필수** | 현재 [`pdf_vector.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_render/src/scene/model/pdf_vector.rs#L1558-L1564)는 `outline.as_unicode()`가 `None`이면 `unwrap_or_default()`로 **조용히 글자를 누락**시킵니다. 또한 macOS·일부 PDF 생성기는 한글을 자모 분리형(NFD `U+1100..=U+11FF`)으로 저장해 `ㅎㅏㄴㄱㅡㄹ`처럼 깨집니다. 완성형(NFC `U+AC00..=U+D7A3`) 정규화와 누락 경고 없이는 한글 무손실을 보장할 수 없습니다. |
| **7. DXF/DWG 저장 시 R2007+ (UTF-8) 권장 및 구버전 코드페이지 경고** | AutoCAD 포맷은 **R2007 이상(2007/2010/2013/2018)**만 유니코드/UTF-8을 기본 지원하고, **R14/2000/2004**는 `$DWGCODEPAGE`(`ANSI_949` 등)에 의존합니다([web_font.rs](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_model/src/text/web_font.rs#L222-L229)). 한글이 포함된 도면을 구버전 DXF/DWG로 저장할 때 경고 또는 `ANSI_949`/`\U+XXXX` 안전 처리를 해야 재열기·타 CAD 호환 시 깨지지 않습니다. |
| **8. `PDFIMPORTMODE` 기존 비트(1/2/4/8/16) 보존, 별도 옵션/변수 분리** | [PDFIMPORTMODE.md](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/sysvars/PDFIMPORTMODE.md)와 [sysvars.rs](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/sysvars.rs#L2577-L2581)에서 `PDFIMPORTMODE`는 AutoCAD 호환 비트맵(`0..=31`)으로 고정되어 있습니다. 기존 비트를 변경하면 스크립트·호환성이 깨지므로, `RasterMode` enum과 새 시스템 변수(`PDFIMPORTRASTERMODE`) + [`docs/wiki/sysvars/`](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/sysvars/) 문서를 짝지어 추가합니다. |
| **9. 픽셀·엔티티 수 상한 및 메모리 가드 필수** | [`embedded_raster`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_import.rs#L694)의 `MAX_REGIONS = 32_768` 및 [`pdf_raster.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_render/src/scene/model/pdf_raster.rs#L27-L31)의 `MAX_PRINT_RASTER_PIXELS`와 동일한 이유로, 고해상도 스캔본/사진 PDF가 브라우저(WASM)나 데스크톱 메모리를 고갈시키지 않도록 상한이 필요합니다. |
| **10. 스캔 한글 OCR은 선택적 플러그인(`plugins/`)으로 분리** | 기존 `PDFSHXTEXT`는 *벡터 선으로 깨진 SHX 글자*만 복원합니다. 한글 지원 OCR 모델(`kor+eng`)은 수십~수백 MB로 기본 바이너리·웹 번들(`pages.yml`)을 비대화시키므로, 선택적 IPC 플러그인으로 분리하고 트레이싱 **이전**에 문자 영역을 마스킹해야 한글 획이 지저분한 선으로 분해되지 않습니다. |
| **11. 라이선스 호환성 검증 ([deny.toml](file:///home/antigravity/bejjang2/OpenCADStudio/deny.toml))** | 본 프로젝트는 `GPL-3.0-or-later`이며 CI `audit` 잡이 `cargo deny --locked check`를 실행합니다. 신규 의존성은 `MIT`/`Apache-2.0`/`MPL-2.0` 등 허용 목록 내에서 최소화합니다(1단계 MVP는 외부 크레이트 없이 `std`만으로 구현 가능). |

---

## User Review Required

> [!IMPORTANT]
> **한글 무손실(E2E)이 필수 인수 조건(Release Gate)으로 격상됨**  
> 이번 요구사항에 따라 **한글 PDF 텍스트 추출 · 폰트 폴백 · `SAVEAS`(DXF/DWG) 저장·재열기 · 한글 파일/레이어명 · 한글 UI 문자열**을 모두 검증 통과해야 완료로 간주합니다. (특히 [`font_file_for()`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_import.rs#L807-L819)와 [`pdf_vector.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_render/src/scene/model/pdf_vector.rs#L1558-L1608)의 한글 취약점은 스캔 트레이싱과 무관하게 **Phase 1~2에서 즉시 수정**합니다.)

> [!IMPORTANT]
> **기본 동작 안전성 유지**  
> `PdfImportSettings::default()`의 기본값은 기존과 동일하게 `raster: false`, `raster_mode: Attach`(PNG 첨부)로 유지합니다. 사용자가 `Raster images`를 켜고 `Trace Centerline` / `Trace Outline`을 명시적으로 선택할 때만 트레이싱이 실행됩니다.

> [!WARNING]
> **단계별 머지 권장**  
> 한 번에 모든 단계를 구현하면 PR 규모와 디버깅 리스크가 커집니다. **Phase 1(트레이싱 엔진 + 한글 추출/정규화/폰트 폴백)** → **Phase 2(PDFIMPORT UI/설정/sysvar + 한글 저장 경고 + 한글 로케일)** → **Phase 3(한글 OCR 플러그인 + 2점 축척 보정)** 순으로 진행하는 것을 권장합니다.

---

## Open Questions

> [!IMPORTANT]
> 구현에 들어가기 전에 아래 3가지를 확정해 주세요.
>
> 1. **문서 저장 위치**: 이 계획 문서를 현재 아티팩트로만 유지할지, 승인 후 저장소 내 `docs/raster-pdf-vectorization-plan.md`에도 함께 커밋할지 선택해 주세요.
> 2. **1차 구현 범위**: 우선 **Phase 1 + Phase 2(한글 무손실 보정 + 스캔 PDF 트레이싱 엔진 + UI/설정 + DXF/DWG 저장)**까지 한 번에 진행할까요, 아니면 **Phase 1**부터 먼저 테스트·검증할까요?
> 3. **스캔 PDF 자동 안내 여부**: 벡터가 거의 없는 래스터 전용 PDF를 열었을 때 UI에서 `Trace Centerline` 선택을 자동으로 안내(또는 제안 배너 표시)할까요?

---

## Proposed Changes

### Component 1: 작업공간 및 아키텍처 규칙 등록

새 Layer 0 크레이트를 등록해 `scripts/arch_check.py`의 `architecture` 잡을 통과시킵니다.

#### [MODIFY] [Cargo.toml](file:///home/antigravity/bejjang2/OpenCADStudio/Cargo.toml)
- `[workspace].members`에 `"crates/ocs_raster_trace"` 추가

#### [MODIFY] [arch_check.py](file:///home/antigravity/bejjang2/OpenCADStudio/scripts/arch_check.py#L110-L114)
- `OTHER_CRATES`에 `"ocs_raster_trace": 0` 추가

#### [MODIFY] [RULES.md](file:///home/antigravity/bejjang2/OpenCADStudio/docs/architecture/RULES.md#L27-L35)
- Layer 0 크레이트 표에 `ocs_raster_trace` 추가 (코드와 문서 동기화)

---

### Component 2: Phase 1 — 순수 Rust 트레이싱 엔진 (`crates/ocs_raster_trace`)

외부 C 의존성·CAD 문서 타입 의존성 없이 `rgba: &[u8], width, height, options`를 받아 순수 2D 기하 프리미티브를 반환합니다.

#### [NEW] `crates/ocs_raster_trace/Cargo.toml`
- `edition = "2021"`, `license = "MPL-2.0"`, `publish = false`
- `[lints] workspace = true`
- `[dependencies]` **없음** (순수 `std` 기반 → WASM C-free, 빠른 컴파일, `cargo deny` 이슈 제로)

#### [NEW] `crates/ocs_raster_trace/src/lib.rs`
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceMode {
    /// 2D CAD 선 도면용: 1px 중심선(골격) 추출 + 거리 변환 기반 선 두께 추정
    Centerline,
    /// 로고·채움 도형용: 폐곡선 외곽선 추출
    Outline,
}

#[derive(Clone, Debug)]
pub struct TraceOptions {
    pub mode: TraceMode,
    pub threshold: Option<u8>,      // None이면 Sauvola 적응형 이진화
    pub min_speck_pixels: usize,    // 기본 8
    pub deskew: bool,               // 기본 true
    pub simplify_tolerance_px: f64, // 기본 1.0
    pub ortho_snap_deg: Option<f64>,// 기본 Some(2.5)
    pub gap_bridge_px: f64,         // 기본 3.0
    pub min_length_px: f64,         // 기본 3.0
    pub max_pixels: usize,          // 기본 25_000_000 (넘으면 정수배로 줄여 딴 뒤 원래 크기로 되돌림)
    pub max_primitives: usize,      // 기본 65_536
}

#[derive(Clone, Debug, PartialEq)]
pub enum TracedPrimitive {
    Line { a: [f64; 2], b: [f64; 2], width_px: f64 },
    Arc { center: [f64; 2], radius: f64, start_angle: f64, end_angle: f64, width_px: f64 },
    Circle { center: [f64; 2], radius: f64, width_px: f64 },
    Polyline { points: Vec<[f64; 2]>, closed: bool, width_px: f64 },
    Solid { points: Vec<[f64; 2]> },  // 속이 찬 점·화살촉의 윤곽
}

pub struct TraceResult {
    pub primitives: Vec<TracedPrimitive>,
    pub skew_angle_rad: f64,
    pub truncated: bool,
}

pub fn trace_rgba(rgba: &[u8], width: usize, height: usize, opts: &TraceOptions) -> Result<TraceResult, TraceError>;
```

#### [NEW] `crates/ocs_raster_trace/src/preprocess.rs`
- RGBA → 투명 픽셀은 흰 배경 합성 후 그레이스케일 변환
- **Sauvola 적응형 이진화(적분 이미지 기반)**: $O(W \cdot H)$ 시간으로 구겨진 스캔본·그림자 제거
- **기울기 자동 보정(Deskew)**: 투영 분산 탐색(-10° ~ +10°)으로 미세 회전 각도 추정 및 결과 좌표 역보정
- **노이즈 제거**: 연결 컴포넌트 면적이 `min_speck_pixels` 미만인 점·얼룩 제거

#### [NEW] `crates/ocs_raster_trace/src/skeleton.rs`
- **거리 변환(2-pass Chamfer / Euclidean 근사)**: 원래 선 두께(`width_px`) 저장
- **Guo-Hall / Zhang-Suen 세선화**: 연결성을 보존하며 1px 골격 추출
- **그래프 추적**: 끝점/분기점 기반 체인 추적 및 짧은 스퍼(잔가지) 제거

#### [NEW] `crates/ocs_raster_trace/src/solids.rs`
- **속이 찬 표시**: 세선화하면 점으로 줄어 사라지는 점(●)·화살촉을 세선화 전에 떼어 내 `Solid`로 남기고, 붙어 있던 선은 표시 안까지 곧게 이음

#### [NEW] `crates/ocs_raster_trace/src/outline.rs`
- Marching Squares 기반 폐곡선 외곽선(`Polyline { closed: true }`) 추출

#### [NEW] `crates/ocs_raster_trace/src/fit.rs`
- Ramer-Douglas-Peucker 단순화 → 직교 스냅 → 공선 병합/틈 연결 → Kåsa/최소제곱 원·원호 피팅(`Line`, `Arc`, `Circle`, `Polyline`)

---

### Component 3: 한글 깨짐 방지 E2E 보증 (필수 — Phase 1~2 동시 적용)

한글 텍스트가 **추출 → 렌더링 → 레이어/파일명 → DXF/DWG 저장 → 재열기** 전 과정에서 절대 깨지지 않도록 5개 지점을 보강합니다.

#### [MODIFY] [crates/ocs_render/src/scene/model/pdf_vector.rs](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_render/src/scene/model/pdf_vector.rs#L1558-L1608)
1. **자모 분리(NFD) → 완성형(NFC) 자동 정규화** (순수 `std` Unicode §3.12 한글 조합 공식, 외부 크레이트 불필요):
   - `U+1100..=U+1112`(초성) + `U+1161..=U+1175`(중성) + 선택적 `U+11A8..=U+11C2`(종성) → `U+AC00..=U+D7A3` 완성형 음절로 즉시 결합
2. **미매핑 글리프(CID / `ToUnicode` 누락) 침묵 삭제 방지**:
   - `outline.as_unicode()`가 `None`일 때 조용히 빈 문자열로 버리지 않고 `PageVectors`에 `unmapped_glyphs: usize` 카운터를 누적 → `notice`로 사용자에게 *"일부 문자(한글/CJK 등)의 유니코드 매핑이 PDF에 없어 복원되지 않았습니다"* 경고 표시
3. **한글 음절 사이 불필요한 띄어쓰기 삽입 방지**:
   - Line 1605의 `gap >= 0.15` 공백 삽입 조건에서 이전·다음 문자가 모두 한글(`U+AC00..=U+D7A3`)이면 자간이 약간 넓더라도 임의 공백을 끼우지 않도록 임계값 보정(예: `0.35` em 이상)

#### [MODIFY] [crates/ocs_commands/src/modules/insert/pdf_import.rs](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_import.rs#L807-L830)
1. **한글 폰트 별칭 및 자동 폴백 추가 (`font_file_for`)**:
   - 기존 `Helvetica`/`Times`/`Courier` 외에 대표 한글 PostScript/패밀리명 매핑 추가:
     - `MalgunGothic` / `Malgun Gothic`
     - `NanumGothic` / `NanumMyeongjo`
     - `Batang` / `BatangChe` / `Gulim` / `GulimChe` / `Dotum` / `DotumChe`
     - `NotoSansCJKkr` / `NotoSansKR` / `Noto Sans CJK KR`
     - `AppleSDGothicNeo`
   - 텍스트 본문에 **한글이 포함된 경우**, 해당 PDF 폰트를 시스템에서 못 찾으면 `arial.ttf` 대신 설치된 한글 시스템 폰트(또는 웹의 `fonts/korean.ttf` — [`web_font.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_model/src/text/web_font.rs#L62-L71))로 폴백
2. **한글 텍스트 높이 보정**:
   - [`ttf_glyph.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_model/src/text/ttf_glyph.rs#L455-L476)의 CJK em/cap-height 비율 규칙과 일관되게, `capital_a_height()`가 `None`이거나 한글 전용 폰트일 때 글자 크기가 1.3~1.5배 튀지 않도록 보정
3. **UTF-8 안전 문자열 처리**:
   - `PDF_<한글 레이어명>`, 텍스트 스타일명, 파일 경로 처리 시 바이트 인덱스 슬라이싱을 금지하고 `char_indices()` / 전체 UTF-8 보존

#### [MODIFY] `SAVEAS` (DXF / DWG 저장) 한글 보호 ([src/app/commands/](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/))
- 도면에 비-ASCII(한글) 문자가 포함되어 있을 때:
  - **새 도면 저장 / DXF·DWG 버전 선택 시** R2007 이상(`2007` / `2010` / `2013` / `2018`, UTF-8/Unicode 지원)을 권장
  - 사용자가 **R14 / 2000 / 2004**를 선택한 경우, `"구버전(R14/2000/2004)은 한글이 깨질 수 있습니다. DXF/DWG 2007 이상(2018 권장)으로 저장하세요."` 경고 메시지 표시(및 저장기에서 `$DWGCODEPAGE = ANSI_949` 또는 `\U+XXXX` 이스케이프 지원 여부 검증)

---

### Component 4: Phase 2 — `PDFIMPORT` 파이프라인·설정·UI·시스템 변수 연동

#### [MODIFY] [crates/ocs_commands/Cargo.toml](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/Cargo.toml)
- `ocs_raster_trace = { path = "../ocs_raster_trace" }` 추가

#### [MODIFY] [crates/ocs_commands/src/modules/insert/pdf_import.rs](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_import.rs#L52-L127)
- `RasterMode` enum(`Attach`, `EmbedSolids`, `TraceCenterline`, `TraceOutline`) 추가
- `PdfImportSettings`에 `pub raster_mode: RasterMode` 및 트레이스 파라미터 추가 (기존 테스트 리터럴 13곳 함께 갱신)

#### [MODIFY] [src/app/commands/pdf_import.rs](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_import.rs#L48-L66)
- `read_and_convert()` 내 `embed_images` 분기를 `RasterMode` 매칭으로 확장
- `traced_raster(&image, mode, &settings, job.settings.lineweights)` 구현:
  - 좌표 변환: `image.insertion + image.u * x + image.v * (height as f64 - y)` ([`embedded_raster`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_import.rs#L703-L704)와 동일)
  - `lineweights` 활성 시 `width_px` → 물리 mm 환산 → 표준 `LineWeight` 매핑
  - `unmapped_glyphs > 0` 또는 `truncated == true` 시 `notice`에 경고 추가

#### [MODIFY] [crates/ocs_ui/src/ui/window/pdf_dialogs.rs](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_ui/src/ui/window/pdf_dialogs.rs#L1503-L1550) & [src/app/commands/pdf_dialogs.rs](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_dialogs.rs#L1308-L1341)
- `PdfDialogMsg::RasterMode(RasterMode)` 추가
- `settings_cards()`에서 `s.raster` 활성 시 `Attach PNG` / `Embed SOLID` / `Trace Centerline` / `Trace Outline` 선택 UI 제공

#### [MODIFY] [src/app/sysvars.rs](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/sysvars.rs#L2076-L2082) & [src/app/commands/mod.rs](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/mod.rs#L1808-L1811)
- `PDFIMPORTRASTERMODE` (`0` Attach, `1` Embed, `2` TraceCenterline, `3` TraceOutline) 추가
- [NEW] `docs/wiki/sysvars/PDFIMPORTRASTERMODE.md` 추가 (`variable_pages.rs` 테스트 통과용)
- [MODIFY] [docs/wiki/commands/PDFIMPORT.md](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/commands/PDFIMPORT.md) 사용법·한글 권장 설정 갱신
- [MODIFY] [locales/ko-KR/opencadstudio.ftl](file:///home/antigravity/bejjang2/OpenCADStudio/locales/ko-KR/opencadstudio.ftl) PDF Import UI 한글 번역 추가(기존 영문으로 남아 있던 `pdfui-*` 키 포함)

---

### Component 5 (구현 완료): Phase 3 — 한글 OCR 플러그인 · 2점 축척 보정 · `RASTERTRACE` · 선폭별 레이어 분리

1. **한글/영문 OCR 외부 프로세스 플러그인 연동 및 트레이싱 전 마스킹**:
   - [`crates/ocs_raster_trace/src/lib.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_raster_trace/src/lib.rs) / [`preprocess.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_raster_trace/src/preprocess.rs): `TraceOptions::mask_rects` (`MaskRect`) 추가 — 이진화 전·후 문자 영역을 순수 흰색으로 마스킹해 한글 자획이 잡선으로 쪼개지는 현상 방지
   - [`crates/ocs_commands/src/modules/insert/raster_ocr.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/raster_ocr.rs): `OCS_OCR_COMMAND` JSON IPC 및 시스템 `tesseract -l kor+eng` TSV 파서, 한글 음절 간격 보정 줄 병합, Unicode NFC 정규화, `PDF_Text`/`RASTER_Text` + `PDF Korean` `MTEXT` 배치
   - [`plugins/opencad-ocr/`](file:///home/antigravity/bejjang2/OpenCADStudio/plugins/opencad-ocr/README.md): 선택적 외부 프로세스 OCR 워커(`ocr_worker.py` — 기본 로컬 오프라인 RapidOCR/PaddleOCR/Tesseract `kor+eng` + 명시적 opt-in Gemini Vision `gemini-helium` 및 하이브리드 크롭 보정 지원, `store=False`, 코어/WASM 번들 비대화 0)
   - 시스템 변수 `PDFIMPORTOCR` (`0`/`1`) 및 `PDFIMPORT` 대화상자 칩 추가
2. **2점 축척 보정(Calibration) 명령 (`RASTERCALIBRATE` / `CALIBRATESCALE`)**:
   - [`crates/ocs_commands/src/modules/insert/raster_calibrate.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/raster_calibrate.rs): 두 기준점 클릭(실시간 시안 측정선·동적 거리 표시) + 실제 길이 입력(산술식 `=3600` 지원) → `IMAGE`, `PDFATTACH`, 선·폴리라인·문자를 한 번의 `Undo`로 일괄 스케일 보정
3. **기존 `IMAGE` / `PDFATTACH` 대상 독립 명령 (`RASTERTRACE`)**:
   - [`src/app/commands/raster_trace.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/raster_trace.rs): `RASTERTRACE [CENTERLINE|OUTLINE] [SPLIT|NOSPLIT] [OCR|NOOCR]` — 이미 첨부된 래스터 이미지(`image_source::live_decode`) 및 PDF 언더레이(`pdf_raster::rasterize_page_at_dpi`)를 단일 `Undo` 단계로 벡터화
4. **선폭 히스토그램 기반 자동 레이어 분리 (`PDFIMPORTTRACESPLIT`)**:
   - [`crates/ocs_raster_trace/src/classify.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_raster_trace/src/classify.rs): 길이 가중 1D Otsu 임계치(`classify_stroke_widths`)로 굵은 벽체(`*_Thick`) vs 가는 치수/보조선(`*_Thin`) 자동 분리(균일 선폭 도면은 기본 레이어 유지)

---

## Verification Plan

### Automated Tests
1. **신규 트레이싱 엔진 단위 테스트**:
   ```sh
   cargo test -p ocs_raster_trace
   ```
   - 수평/수직 직사각형(두께 5px) → 중심선 4개 `Line` 복원, 좌표 오차 `≤ 1.5px`, `width_px` 근사 검증
   - 원(반지름 40px, 두께 3px) → `Circle` 1개 또는 근사 폐루프 검증
   - 기울어진(3°) 직사각형 + 그림자 그라데이션 + 점 노이즈 → Sauvola 이진화 + 노이즈 제거 + 직교 스냅 검증
   - `max_pixels` 초과 시 줄여서 따기, `max_primitives` 초과 시 절단 반환 검증
2. **한글 무손실(E2E) 자동 테스트** (필수 게이트):
   ```sh
   cargo test -p ocs_commands pdf_import
   cargo test --bin OpenCADStudio pdf_import
   ```
   - **NFD → NFC 정규화 테스트**: `"\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}"` → `"한글"`
   - **한글 폰트 폴백 테스트**: 미설치 한글 폰트명(`MalgunGothic`, `NotoSansCJKkr-Regular` 등) + 한글 본문 → `arial.ttf`가 아닌 한글 지원 폰트(또는 플랫폼 폴백)로 해석됨을 확인
   - **한글 자간 띄어쓰기 방지 테스트**: `"1층 평면도"`, `"도면번호"` 추출 시 음절 사이에 불필요한 공백이 끼지 않음을 확인
   - **미매핑 글리프 경고 테스트**: `ToUnicode` 없는 CID 글리프 → 침묵 손실 없이 경고(`unmapped_glyphs > 0`) 발생 확인
   - **DXF/DWG 왕복(Round-Trip) 테스트**: 한글 `MTEXT`, 한글 레이어명(`PDF_평면벽체`), 한글 파일명(`한글도면_테스트.pdf`) → `PDFIMPORT` → `SAVEAS`(DXF 2018 / DWG 2018) → 재열기 시 모든 문자열 NFC 완전 일치 확인
3. **아키텍처·WASM·문서·로케일 CI 동등 검증**:
   ```sh
   python3 scripts/test_arch_check.py
   python3 scripts/arch_check.py diff HEAD~1
   cargo check --target wasm32-unknown-unknown
   python3 scripts/test_locales.py
   ```
   *(필요 시 `cargo deny --locked check`로 라이선스/보안 경고 없음 확인)*

### Manual Verification
1. **테스트 샘플 3종 준비**:
   - 한글 텍스트/레이어가 포함된 실제 2D **벡터 PDF** (AutoCAD/한글/Illustrator 출력본)
   - 한글 도면명·치수가 포함된 **스캔/래스터 PDF**
   - 로고/채움 도형 PDF
2. **UI 흐름 확인**: `Insert → Import → PDF Import` → PDF 선택 → `Raster images` 켜기 → `Trace Centerline` / `Trace Outline` 선택 → `Import`
3. **한글 및 CAD 품질 점검**:
   - **화면 표시**: 도면 내 한글, 레이어명(`PDF_...`), UI 다이얼로그 한글이 `□□□` 또는 `???` 없이 선명하게 표시되는지
   - **선 품질**: 두꺼운 선이 2중 윤곽선이 아닌 단일 중심선으로 따지고 수평·수직 벽체가 반듯한지
   - **저장/재열기**: `Ctrl + Shift + S`(`SAVEAS`)로 **DXF 2018 / DWG 2018** 저장 후 다시 열었을 때 한글·선·호·원이 100% 보존되는지 (구버전 R2000/2004 선택 시 경고 안내 확인)
   - **되돌리기**: `Ctrl + Z`(`Undo`) 한 번으로 가져오기 전체가 취소되는지

---

## Component 6 (추가 완료): CSV 검토·보정 테이블 (`PDFCSVEXPORT` / `PDFCSVIMPORT`)

자동 변환(`pdf_vector.rs` 또는 `ocs_raster_trace`)만으로 처리하기 어려운 항목(미매핑 글리프, 복잡한 스플라인, 짧은 잡선, 치수/텍스트 교정 등)을 사용자가 스프레드시트(Excel/Calc)에서 직접 확인·수정·추가·삭제한 뒤 다시 업로드할 수 있도록 구현했습니다.

- **핵심 모듈**: [`crates/ocs_commands/src/modules/insert/pdf_csv.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/crates/ocs_commands/src/modules/insert/pdf_csv.rs)
- **앱 명령어**: [`src/app/commands/pdf_csv.rs`](file:///home/antigravity/bejjang2/OpenCADStudio/src/app/commands/pdf_csv.rs) (`PDFCSVEXPORT [output.csv]`, `PDFCSVIMPORT [overrides.csv]` — 데스크톱에서 경로 생략 시 네이티브 파일 대화상자 지원)
- **문서**: [`PDFCSVEXPORT.md`](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/commands/PDFCSVEXPORT.md), [`PDFCSVIMPORT.md`](file:///home/antigravity/bejjang2/OpenCADStudio/docs/wiki/commands/PDFCSVIMPORT.md)
- **지오메트리·한글 보호**:
  - 내보내기 시 모델 공간(`model_space_entities()`) 기준 **UTF-8 BOM(`\u{FEFF}`)** 출력, `LWPOLYLINE` 호 `bulge`(`x:y:bulge`) 보존, 멀티라인 `MTEXT` 행 수 정확 집계
  - 가져오기 시 **UTF-8(BOM 포함/미포함) + CP949/EUC-KR** 자동 판별 디코딩(`encoding_rs::EUC_KR`), `SPLINE` 표준 clamped uniform B-spline 매듭 벡터(`knots`) 및 `planar`/`closed` 플래그 자동 생성, `ARC` 각도 `[0, 2π)` 정규화
  - 모든 `text` / `layer` / `source_note`를 **Unicode NFC**로 정규화하고, 한글 `MTEXT`에 한글 지원 스타일(`PDF Korean`) 자동 부여
  - 엑셀에서 열고 저장해도 값이 바뀌지 않도록 핸들은 `0x1E5` 꼴로 쓰고, 엑셀이 숫자·날짜·수식으로 바꿀 `text`·`layer`는 앞에 `'`를 붙임(`3-1` → `'3-1`, [`csv_cell.rs`](../crates/ocs_commands/src/modules/insert/csv_cell.rs)). `KEEP` 행은 쓰지 않으므로 검사하지 않음
  - `UPDATE`는 같은 종류의 객체면 바뀐 칸만 제자리에서 고침([`csv_edit.rs`](../crates/ocs_commands/src/modules/insert/csv_edit.rs)). 글꼴·정렬·폭 비율·선 종류·핸들처럼 표에 없는 것은 그대로 남고, 종류를 바꾸면 새로 만들어 교체함
- **원자적 검증 & Undo**: 중복 핸들 수정·음수 반지름/높이·존재하지 않는 핸들 등 어느 한 행이라도 오류가 있으면 `line N:` 오류를 출력하고 도면을 전혀 수정하지 않습니다. 모두 `KEEP`이면 Undo/dirty를 건드리지 않으며, 변경 시 **단 1회의 `Undo` 스냅샷**으로 반영합니다.

---

## 2차 검증 및 고도화 반영 내역

구현 후 전체 재검증을 통해 발견한 결함과 품질 개선 사항을 모두 반영했습니다.
1. **`ocs_raster_trace` 기하 정확도 및 결정론 강화**:
   - 기울기 보정(Deskew)을 최근접 비트맵 회전에서 **추출된 `f64` 체인 좌표 역회전**으로 변경(경계 잘림·선 끊김 제거) 및 직교 피크 검증 강화(단독 곡선/원호 오회전 방지)
   - `fit_arc_angles`로 `Arc` 스윕 단조성·새지타(sagitta)·호 길이 일관성 및 `[0, 2π)` 픽셀/월드 CCW 방향 보장(4사분면 반원 중점 검증 테스트 통과)
   - `outline.rs` `HashMap` → `BTreeMap` 교체로 100% 결정적 출력 보장
2. **한글 E2E 무손실 추가 보강**:
   - `pdf_source.rs`의 `text_string()` 및 `decode_pdf_name()`에서 UTF-16BE/LE · UTF-8(BOM 포함/미포함) · CP949/EUC-KR `/BaseFont`·`/OCGs` 레이어명 안전 디코딩(라틴 확장 문자 `café` 오디코딩 방지)
   - `pdf_vector.rs` `page_content_by_layer()`의 `unmapped_glyphs` 누락 전달 수정 및 `pdf_import.rs` `normalize_pdf_font_name()` 바이트 안전 처리
   - `save.rs` `document_has_hangul()`에서 레이어·스타일·텍스트·속성뿐 아니라 **블록 이름(`block_records`)**의 한글까지 검사
3. **배율 독립 선폭 및 UI 레이아웃 수정**:
   - `traced_raster()`에서 `placement_scale`로 나누어 1:100 대축척 도면에서도 선폭이 `2.11 mm`로 포화되지 않도록 보정
   - `pdf_dialogs.rs`에서 `.width(Fill)` `segmented()` 중첩 레이아웃 오류를 전용 래핑 칩 행으로 교체

---

## Phase 4 (구현 완료): Windows 스캔 PDF 수정 반영 · 결정론 · 로컬 우선 OCR 보안 · 하이브리드 보정 · 한국어 위키

1. **원격 `8e2d90ab` (Windows 스캔 PDF/한글 OCR 수정) 통합**:
   - `pdf_image.rs`(1비트 마스크·타일 분할 스캔 병합), `solids.rs`(속이 찬 점·화살촉 `HATCH` 보존 + 선 끝 연장), `trace_reduced()`(2,500만 픽셀 초과 축소 트레이싱), Windows UTF-8 파이프(`PYTHONUTF8=1`, `CREATE_NO_WINDOW`, `stdout/stderr.reconfigure(encoding="utf-8")`), `rapidocr` 한국어 `PPOCRV5` 설정, RGB8 흰 배경 합성 및 `fit_to_ink` 박스 보정을 모두 유지·검증했습니다.
2. **결정론 강화 (`crates/ocs_raster_trace/src/solids.rs`)**:
   - `thickest_first` 정렬 동률 기준(`.then_with(|| a.cmp(&b))`) 추가 및 `meet()`의 `HashMap` → `BTreeMap` 교체로 `outline.rs`와 동일하게 100% 결정적 출력을 보장합니다.
3. **로컬 우선 OCR 보안 기본값 및 하이브리드 OCR (`plugins/opencad-ocr/ocr_worker.py`)**:
   - `OCS_OCR_BACKEND` 미지정 시 **로컬 엔진만**(`rapidocr` → `paddleocr` → `tesseract` → `rapidocr-onnxruntime`) 실행되도록 변경해, `GEMINI_API_KEY`가 있어도 도면이 외부로 자동 전송되지 않습니다.
   - `OCS_OCR_BACKEND=hybrid` 추가: 로컬 엔진의 정확한 픽셀 좌표를 유지한 채 신뢰도 미만(`OCS_OCR_HYBRID_THRESHOLD`, 기본 `80`)·깨진 자모·특수기호(`Ø`, `±`, `°`, `㎡`) 크롭만 Gemini Vision(`gemini-helium`, `store=False`)으로 재판독하며, 비텍스트 기호로 확인된 항목은 제외합니다.
4. **기호→문자 오탐지 필터 & `PDFCSVEXPORT` 검수 안내 연결**:
   - `raster_ocr.rs`의 `is_plausible_ocr_text()`로 극소 박스(`width < 3 || height < 3`), 극단적 종횡비, 영숫자/한글이 없는 기호·선분 단독 토큰을 필터링합니다.
   - 낮은 신뢰도 OCR 항목(`< 75%`)과 `ToUnicode CMap` 누락 글리프 경고 시 `PDFCSVEXPORT` 수동 검수 안내를 표시합니다.
5. **한국어 위키 문서 보강 (`docs/ko/wiki/`)**:
   - 신규 명령어(`RASTERTRACE`, `RASTERCALIBRATE`, `PDFCSVEXPORT`, `PDFCSVIMPORT`) 및 시스템 변수(`PDFIMPORTRASTERMODE`, `PDFIMPORTTRACESPLIT`, `PDFIMPORTOCR`) 한국어 위키 7종을 추가하고, `docs/ko/wiki/commands/PDFIMPORT.md`·목차(`README.md`)를 갱신했습니다.
