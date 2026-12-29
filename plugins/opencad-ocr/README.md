# OpenCADStudio Korean/English OCR Plugin (`opencad-ocr`)

`PDFIMPORT` 및 `RASTERTRACE`에서 스캔 도면의 **한글·영문 텍스트 및 CAD 특수기호를 트레이싱 전에 인식**하여:
1. 인식된 문자 바운딩 박스를 흰색으로 **마스킹**해 한글 자획이 지저분한 선분으로 쪼개지는 것을 방지하고,
2. 인식된 문자를 Unicode **NFC 완성형** `MTEXT`로 복원해 `PDF_Text` / `RASTER_Text` 레이어(`PDF Korean` 스타일)에 배치합니다.

무거운 OCR 모델이나 API SDK를 OpenCADStudio 기본 바이너리·웹(WASM) 번들에 포함하지 않도록 **외부 프로세스 IPC 워커**로 분리되어 있습니다.

## 빠른 설정

### 방법 1: Gemini Vision AI (권장 — 한글·특수기호 인식률 최고)
```bash
pip install -U google-genai
export GEMINI_API_KEY="YOUR_GEMINI_API_KEY"
export OCS_OCR_BACKEND="gemini"
export OCS_OCR_COMMAND="python3 /path/to/OpenCADStudio/plugins/opencad-ocr/ocr_worker.py"
```
- 기본 모델: **`gemini-helium`** (변경 시 `OCS_OCR_GEMINI_MODEL` 환경 변수 지정, 예: `gemini-3.5-flash-lite`)
- **도면 보안**: `store=False` 옵션으로 요청해 서버 측 대화/이미지 저장을 비활성화합니다.
- 신뢰도(`confidence`)가 75 미만인 항목이 있으면 경고 메시지를 출력하므로, [`PDFCSVEXPORT`](../../docs/wiki/commands/PDFCSVEXPORT.md)로 열어 빠르게 검수할 수 있습니다.
- API 키는 코드에 절대 넣지 말고 환경 변수(`GEMINI_API_KEY` 또는 `GOOGLE_API_KEY`)로만 전달하세요.

### 방법 2: Tesseract (`kor+eng`, 완전 오프라인)
- **Ubuntu/Debian**:
  ```bash
  sudo apt-get install tesseract-ocr tesseract-ocr-kor
  ```
- **macOS (Homebrew)**:
  ```bash
  brew install tesseract tesseract-lang
  ```
- **Windows**: Tesseract 설치 시 `Korean` 언어팩 체크 후 `PATH`에 추가

`tesseract`가 `PATH`에 있으면 별도 환경 변수 없이 `PDFIMPORTOCR = 1` 또는 `RASTERTRACE OCR`로 바로 동작합니다.

### 방법 3: PP-OCR / RapidOCR ONNX (완전 오프라인 고정밀 검출)
```bash
pip install rapidocr-onnxruntime
# 또는 PaddleOCR 한국어 모델:
# pip install paddleocr
export OCS_OCR_COMMAND="python3 /path/to/OpenCADStudio/plugins/opencad-ocr/ocr_worker.py"
```

## JSON IPC 프로토콜 (`json-boxes-v1`)
사용자 정의 OCR 엔진도 `OCS_OCR_COMMAND`로 연결할 수 있습니다. OpenCADStudio는 임시 PNG 파일 경로를 마지막 인자로 전달하며, 표준 출력(UTF-8 JSON)으로 다음 형식을 읽습니다:

```json
{
  "engine": "gemini (gemini-helium)",
  "warning": null,
  "lines": [
    { "text": "1층 평면도", "x": 120, "y": 80, "width": 160, "height": 28, "confidence": 96.5 }
  ]
}
```
- `"lines"` 배열을 반환하면 단어 병합 단계를 건너뛰고 줄 단위로 그대로 배치합니다.
- 모든 텍스트는 OpenCADStudio 내부에서 Unicode NFC로 정규화됩니다.
