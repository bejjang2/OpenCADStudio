---
summary: 현재 플롯 설정을 사용하여 현재 배치 또는 모델 공간을 PDF, SVG 또는 DWF 파일로 바로 내보냅니다.
related: EXPORTPDF, EXPORTSVG, EXPORTDWF, PLOT, PUBLISH, STLOUT, STEPOUT
web: 웹 앱에서는 선택한 폴더에 저장하는 대신 브라우저가 파일을 다운로드합니다.
---

## 사용법
1. `EXPORT`를 입력합니다.
2. 저장 대화상자에서 파일 이름과 위치를 선택합니다. 파일 형식은 마지막으로 선택한 출력 형식(PDF 또는 SVG)을 따릅니다.
3. 파일이 기록됩니다. 명령행에 `Exported: <path>`가 표시됩니다.

## 참고
- 플롯 대화상자는 열리지 않습니다. 플롯 대화상자에서 마지막으로 선택한 설정(시트, 축척, 플롯 스타일 등)을 사용합니다.
- 파일 형식은 확장자로 결정됩니다. `.svg`는 SVG를, `.dwf`는 DWF를, 그 밖의 확장자는 PDF를 기록합니다.
- 플롯 설정에 출력 폴더가 지정되어 있으면 파일이 그 폴더에 바로 저장되고 저장 대화상자는 열리지 않습니다. 같은 이름의 파일이 이미 있으면 비어 있는 다음 번호를 붙여(`plan-2.pdf`, `plan-3.pdf`, …) 이전 플롯을 유지합니다.
- 플롯 설정에서 "완료되면 열기"가 설정되어 있으면 내보낸 뒤 뷰어에서 파일이 열립니다.
- 모델 공간에 인쇄할 것이 없으면 `Nothing to plot: model space contains no printable geometry.`가 표시됩니다.
- 한 가지 형식으로 고정하려면 [`EXPORTPDF`](EXPORTPDF.md), [`EXPORTSVG`](EXPORTSVG.md) 또는 [`EXPORTDWF`](EXPORTDWF.md)를 사용하고, 전체 플롯 대화상자를 사용하려면 [`PLOT`](PLOT.md)을 사용합니다.
