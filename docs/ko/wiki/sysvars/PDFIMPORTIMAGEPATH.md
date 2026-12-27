---
summary: PDFIMPORT가 추출한 래스터 이미지를 저장할 폴더를 설정합니다.
type: 문자열
saved: 저장 안 함
default: PDF Images(PDF 파일 옆의 폴더)
related: PDFIMPORT, PDFIMPORTFILTER
---

## 값
폴더 이름 또는 경로입니다. 상대 이름은 PDF 파일의 폴더를 기준으로 하고, 절대 경로는 입력한 그대로 사용합니다. 이미지를 PDF 파일이 있는 폴더에 저장하려면 `.`을 입력합니다.

## 참고
- 이미지는 PNG 파일로 저장되고 이미지 참조로 부착됩니다.
- 이미지는 [`PDFIMPORTFILTER`](PDFIMPORTFILTER.md)에서 제외하지 않은 경우에만 가져옵니다.
- 값은 현재 세션 동안만 유지됩니다.
