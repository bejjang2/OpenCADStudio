# OpenCADStudio Korean/English OCR Plugin (`opencad-ocr`)

`PDFIMPORT` 및 `RASTERTRACE`에서 스캔 도면의 **한글·영문 텍스트를 트레이싱 전에 인식**하여:
1. 인식된 문자 바운딩 박스를 흰색으로 **마스킹**해 한글 자획이 지저분한 선분으로 쪼개지는 것을 방지하고,
2. 인식된 문자를 Unicode **NFC 완성형** `MTEXT`로 복원해 `PDF_Text` / `RASTER_Text` 레이어(`PDF Korean` 스타일)에 배치합니다.

무거운 OCR 모델(수십~수백 MB)을 OpenCADStudio 기본 바이너리나 웹(WASM) 번들에 포함하지 않도록 **외부 프로세스 IPC 워커**로 분리되어 있습니다.

## 빠른 설정

### 방법 1: Tesseract (`kor+eng`, 가장 간단)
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

### 방법 2: PP-OCR / RapidOCR ONNX (한글 도면 인식률 향상 권장)
```bash
pip install rapidocr-onnxruntime
# 또는 PaddleOCR 한국어 모델:
# pip install paddleocr
```
그다음 OpenCADStudio 실행 전에 환경 변수를 지정합니다:
```bash
export OCS_OCR_COMMAND="python3 /path/to/OpenCADStudio/plugins/opencad-ocr/ocr_worker.py"
```

## JSON IPC 프로토콜 (`json-boxes-v1`)
사용자 정의 OCR 엔진도 `OCS_OCR_COMMAND`로 연결할 수 있습니다. OpenCADStudio는 임시 PNG 파일 경로를 마지막 인자로 전달하며, 표준 출력(UTF-8 JSON)으로 다음 형식을 읽습니다:

```json
{
  "engine": "my-korean-ocr",
  "warning": null,
  "words": [
    { "text": "1층 평면도", "x": 120, "y": 80, "width": 160, "height": 28, "confidence": 96.5 }
  ]
}
```
- `"lines"` 배열을 직접 반환하면 단어 병합 단계를 건너뛰고 줄 단위로 그대로 배치합니다.
- 모든 텍스트는 OpenCADStudio 내부에서 Unicode NFC로 정규화됩니다.
