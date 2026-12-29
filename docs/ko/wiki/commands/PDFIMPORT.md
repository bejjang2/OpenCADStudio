---
summary: PDF 언더레이나 PDF 파일의 벡터 내용과 스캔 래스터 도면을 편집 가능한 CAD 객체로 변환합니다.
related: DOCXIMPORT, PDFATTACH, PDFSHXTEXT, TXT2MTXT, PDFCLIP, RASTERTRACE, RASTERCALIBRATE, PDFCSVEXPORT, PDFCSVIMPORT
ribbon: 삽입(Insert) 탭 › 가져오기(Import) 패널
---

## 사용법
이미 부착된 PDF 언더레이에서 가져오려면:

1. PDF 언더레이를 선택하거나, **File**(파일) (`F`)을 입력하여 파일에서 가져옵니다.
2. 가져올 영역의 첫 번째 구석점을 지정하거나 옵션을 입력합니다. Enter 키를 누르면 **All**(모두)를 가져옵니다.
3. 직사각형 영역이면 반대 구석점을 지정합니다. **Polygonal**(다각형)이면 점들을 지정하고 Enter 키를 누릅니다.
4. 언더레이를 어떻게 할지 선택합니다: **Keep**(유지), **Detach**(분리) 또는 **Unload**(언로드). 기본값은 **Unload**입니다.

파일에서 가져오려면(**File** 옵션 또는 가져오기 패널 버튼):

1. 파일 대화상자에서 PDF 파일을 선택합니다.
2. 가져오기 대화상자에서 페이지, 배치 방법(삽입점, 축척, 회전)을 선택하고, **Options...**(옵션)에서 가져오기 설정을 선택합니다.
3. **Import**(가져오기)를 클릭합니다. 삽입점이 **On screen**(화면에서)로 설정되어 있으면 삽입점을 지정합니다.

데스크톱에서는 열린 도면에 PDF를 끌어다 놓을 수도 있습니다. 파일이 같은 PDF 가져오기 대화상자에서 열리고 페이지를 선택할 수 있는 상태가 됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **File**(파일) (`F`) | PDF 파일을 먼저 부착하지 않고 페이지를 가져옵니다. |
| **Polygonal**(다각형) (`P`) | 그린 다각형 안쪽에 있는 것만 가져옵니다. **Undo**(실행 취소) (`U`)는 마지막 점을 제거합니다. |
| **All**(모두) (`A`) | 페이지 전체를 가져옵니다. |
| **Settings**(설정) (`S`) | PDF 가져오기 설정을 엽니다. |
| **Keep**(유지) (`K`) | 언더레이를 도면에 그대로 둡니다. |
| **Detach**(분리) (`D`) | 언더레이와 그 참조를 제거합니다. |
| **Unload**(언로드) (`U`) | 언더레이 참조는 유지하고 화면에서 숨깁니다. |

가져오기 설정에서는 다음을 선택합니다.
- 가져올 내용: 벡터 형상, 솔리드 채우기, TrueType 문자, 래스터 이미지.
- 사용할 레이어: PDF 자체의 레이어, 객체 종류별 레이어 또는 현재 레이어.
- 블록으로 가져올지, 선과 호 세그먼트를 결합할지, 솔리드 채우기를 해치로 바꿀지, 선가중치를 적용할지, 선종류를 추정할지 여부.
- **래스터 이미지 처리 방식**([`PDFIMPORTRASTERMODE`](../sysvars/PDFIMPORTRASTERMODE.md)): PNG 첨부(`0`), `SOLID` 포함(`1`), 중심선 트레이싱(`2`), 윤곽선 트레이싱(`3`).
- **선폭별 레이어 분리**([`PDFIMPORTTRACESPLIT`](../sysvars/PDFIMPORTTRACESPLIT.md)): 굵은 선(`*_Thick`)과 가는 선(`*_Thin`)을 자동 분리합니다.
- **한글/영문 OCR**([`PDFIMPORTOCR`](../sysvars/PDFIMPORTOCR.md)): 트레이싱 전에 문자 영역을 마스킹하고 완성형(Unicode NFC) `MTEXT`로 복원합니다.

**Import as block**(블록으로 가져오기)를 사용하여 PDF 파일에서 가져온 경우, 배치된 블록을 선택하고 오른쪽 위 구석 그립을 끌면 왼쪽 아래 구석을 기준으로 축척이 비례하여 조정됩니다. 실행 취소하면 한 번에 이전 크기로 돌아갑니다.

## 명령행 형식
`-PDFIMPORT`는 같은 방식으로 동작하지만, **File** 옵션이 대화상자를 여는 대신 명령행에서 묻습니다.

1. **Enter filename for PDF import:** (가져올 PDF 파일 이름 입력)
2. **Enter page number or [?] <1>:** (페이지 번호 입력) `?`를 입력하면 페이지가 나열됩니다.
3. **Specify insertion point <0,0>:** (삽입점 지정)
4. **Specify scale factor <1.0>:** (축척 비율 지정)
5. **Specify rotation <0>:** (회전 각도 지정)

스크립트에 적합합니다. [`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 `PDFIMPORT`도 이 프롬프트를 사용합니다.

## 참고
- 대화상자의 축척에는 산술식을 포함한 비율(`=1/50`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. 읽을 수 없는 축척은 테두리가 빨간색으로 표시됩니다.
- PDF 레이어 설정을 사용하면 PDF 레이어에 있는 내용은 이름이 `PDF_<layer name>`인 레이어로 갑니다. 다른 내용은 `PDF_Geometry`, `PDF_Solid Fills`, `PDF_Text`, `PDF_Images`로 갑니다.
- 서로 만나는 직선 획은 폴리라인이 됩니다. 원형 곡선은 호나 원이 되고, 다른 곡선은 스플라인이 됩니다.
- 문자는 PDF 글꼴의 이름을 딴 문자 스타일의 여러 줄 문자가 되며, 한글은 자동으로 Unicode NFC 완성형으로 정규화되고 한글 지원 스타일(`PDF Korean`)로 폴백됩니다. `ToUnicode CMap`이 없는 글리프가 있으면 [`PDFCSVEXPORT`](PDFCSVEXPORT.md) 안내와 함께 경고를 표시합니다.
- 래스터 이미지는 기본적으로 PNG 파일로 저장되어 부착됩니다. **Embed images in DWG**(DWG에 이미지 포함)을 선택하면 단색 위주의 이미지를 색이 있는 `SOLID` 객체(이미지당 최대 32,768개)로 변환합니다.
- **스캔 PDF 트레이싱**: 1비트 마스크·타일 분할 스캔본을 온전히 읽어 중심선 벡터로 변환하며, 속이 찬 점과 화살촉은 솔리드 `HATCH`로 보존하고 2,500만 픽셀을 넘는 초대형 스캔본은 축소 해상도로 트레이싱해 원래 크기로 배치합니다.
- **보정 및 수동 검수**: 이미 부착된 이미지·PDF 언더레이는 [`RASTERTRACE`](RASTERTRACE.md)로 바로 트레이싱하고, [`RASTERCALIBRATE`](RASTERCALIBRATE.md)로 실제 축척을 맞출 수 있습니다. 자동 인식이 어려운 항목이나 낮은 신뢰도 OCR 문자는 [`PDFCSVEXPORT`](PDFCSVEXPORT.md) / [`PDFCSVIMPORT`](PDFCSVIMPORT.md)로 Excel/Calc에서 검수·수정할 수 있습니다.
- **DXF/DWG 한글 보존**: 한글이 포함된 도면은 유니코드 UTF-8을 기본 지원하는 **DXF/DWG 2007 이상(2018 권장)** 으로 저장하세요.
- 가져오기 설정은 세션이 끝날 때까지 유지됩니다.
- 획으로 그려진 문자(SHX 글꼴)는 형상으로 가져옵니다. 다시 문자로 바꾸려면 [`PDFSHXTEXT`](PDFSHXTEXT.md)를 사용합니다.
- 가져오기는 실행 취소할 수 있습니다.
- 입력하는 축척에는 산술식(`=1/50`)을, 회전에는 모든 각도 단위(`100g`)를 사용할 수 있습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
