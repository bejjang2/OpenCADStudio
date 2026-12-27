---
summary: 파일을 선택하여 도면에 참조로 부착합니다. 도면, 래스터 이미지, PDF, DWF, DGN, 포인트 클라우드를 부착할 수 있습니다.
related: XATTACH, IMAGEATTACH, PDFATTACH, DWFATTACH, DGNATTACH, POINTCLOUDATTACH, XREF
---

## 사용법
1. `ATTACH`를 실행합니다. Select Reference File(참조 파일 선택) 대화상자가 열립니다.
2. 파일 형식을 선택하고 파일을 선택합니다.
3. 해당 파일 형식의 부착 단계를 계속합니다.
   - 도면(DWG 또는 DXF)을 선택하면 Attach External Reference(외부 참조 부착) 대화상자가 열립니다.
   - 래스터 이미지는 이미지로 배치됩니다.
   - PDF, DWF 또는 DGN 파일을 선택하면 페이지, 시트 또는 모델을 선택하는 언더레이 부착 대화상자가 열립니다.
   - 포인트 클라우드(RCP, RCS 또는 LAS)를 선택하면 Attach Point Cloud(포인트 클라우드 부착) 대화상자가 열립니다.

`ATTACH "C:\Plans\site.dwg"`처럼 명령 뒤에 파일 이름을 입력할 수도 있습니다. 이때는 파일 선택 창이 표시되지 않습니다.

## 명령행 형식
`-ATTACH`는 모든 항목을 명령행에서 물으므로 스크립트에 적합합니다.
1. 부착할 파일의 경로: 파일의 전체 경로를 입력합니다.
2. 도면 파일이면 참조 유형을 **Attachment**(부착) (`A`) 또는 **Overlay**(중첩) (`O`)으로 지정합니다. Enter 키를 누르면 Attachment(부착)이 됩니다.

PDF, DWF, DGN, 포인트 클라우드 파일은 각 부착 명령의 명령행 형식으로 이어집니다. 이미지는 바로 배치됩니다.

## 참고
- 파일 선택 창에서 마지막으로 선택한 파일 형식이 기억됩니다.
- "All DGN Files"(모든 DGN 파일) 형식에서 선택한 파일은 DGN 파일로 처리됩니다.
- [`FILEDIA`](../sysvars/FILEDIA.md)가 0으로 설정되어 있으면 `ATTACH`는 `-ATTACH`처럼 동작합니다.
- 파일을 찾을 수 없으면 오류가 표시됩니다.
