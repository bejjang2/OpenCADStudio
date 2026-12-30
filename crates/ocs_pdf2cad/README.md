# `ocs-pdf2cad` — Standalone PDF → DXF / DWG / CSV / Interactive HTML Viewer CLI

GUI(`OpenCADStudio`) 실행이나 외부 도구(Inkscape 등) 없이 **단독으로** PDF(벡터 · 스캔 · 혼합, 단/다중 페이지)를 변환해 아래 4종 산출물과 `manifest.json`을 한 번에 생성하는 헤드리스 CLI 패키지입니다.

- **DXF** (`2018` / `AC1032` 기본, UTF-8 한글 무손실)
- **DWG** (`2018` / `AC1032` 기본)
- **CSV** (UTF-8 BOM, Excel 안전 핸들 `0x...`, 작은따옴표 `'` 보호, `LINE`·`ARC`·`CIRCLE`·`LWPOLYLINE`·`SPLINE`·`SOLID`·`HATCH`·`MTEXT` 지원, `PDFCSVIMPORT` 왕복 가능)
- **인터랙티브 HTML 뷰어** (`viewer.html` — 외부 CDN 없이 **100% 오프라인** 동작, 공통 도형 중복 제거 + 브라우저 내장 gzip 압축 해제로 전 페이지 2D 캔버스·문자 검색·레이어 토글·테마 전환 지원)

## 빌드 및 단독 실행

```bash
# 릴리스 단일 바이너리 빌드
cargo build --locked --release -p ocs_pdf2cad

# 또는 시스템 PATH에 설치
cargo install --path crates/ocs_pdf2cad

# 실행 예시
ocs-pdf2cad "신우역_개발용_연동도표.pdf"
```

출력 폴더를 지정하지 않으면 PDF 옆 `<파일명>_cad/` 폴더가 생성됩니다.

## 주요 옵션

```text
ocs-pdf2cad <INPUT_PDF> [OPTIONS]

  -o, --out-dir <DIR>      출력 폴더 (기본: <입력폴더>/<파일명>_cad)
      --pages <SPEC>       변환 페이지 지정 (예: all, 1, 1-3,5 / 기본: all)
      --scale <FACTOR>     PDF 인치 기준 축척 배율 (기본: 25.4 → mm)
      --dwg-version <VER>  DXF/DWG 버전 (2018, 2013, 2010, 2007, 2004, 2000 / 기본: 2018)
      --raster <MODE>      래스터 이미지 처리: centerline(기본), outline, embed, attach, skip
      --split-widths       트레이싱 선폭 기준으로 *_Thick / *_Thin 레이어 자동 분리
      --ocr                래스터 영역 한글/영문 외부 OCR 실행 (OCS_OCR_COMMAND 또는 로컬 tesseract)
      --formats <LIST>     출력 형식 (기본: dxf,dwg,csv,html)
      --no-combined        다중 페이지 통합본(combined) 생성 생략
      --title <TITLE>      HTML 뷰어 제목 지정
      --json               표준 출력으로 manifest.json 출력 (자동화/웹 API 연동용)
```

## 스캔 한글 도면 OCR 연동 (선택)

`--ocr` 옵션은 기본으로 **로컬 오프라인 엔진**(`rapidocr` → `paddleocr` → `tesseract`)만 사용합니다. Gemini Vision/Hybrid 보정이 필요하면 명시적으로 환경 변수를 지정하세요:

```powershell
# Windows PowerShell (완전 로컬)
pip install rapidocr onnxruntime
$env:OCS_OCR_BACKEND = "rapidocr"
$env:OCS_OCR_COMMAND = 'python "C:\경로\OpenCADStudio\plugins\opencad-ocr\ocr_worker.py"'
.\ocs-pdf2cad.exe "스캔도면.pdf" --ocr --split-widths
```
