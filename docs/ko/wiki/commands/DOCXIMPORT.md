---
summary: Word 문서를 변환하여 한 페이지를 현재 도면으로 가져옵니다.
related: PDFIMPORT, INSERTOBJ
ribbon: 삽입(Insert) 탭 › 가져오기(Import) 패널
---

## 사용법

1. `DOCXIMPORT`를 실행하거나, 삽입 리본에서 **Word Import (DOCX)**(Word 가져오기)를 선택하거나, 열린 도면에 DOCX 파일을 끌어다 놓고 **Import page**(페이지 가져오기)를 선택합니다.
2. 가져오기 대화상자에서 페이지와 배치 방법을 선택합니다.
3. **Import**(가져오기)를 클릭합니다. 페이지를 하나의 블록으로 배치하려면 먼저 **Import as block**(블록으로 가져오기)를 켭니다.

## 요구 사항

페이지를 가져오려면 LibreOffice Writer가 설치되어 있어야 합니다. OpenCADStudio는 PATH와 표준 설치 위치에서 `soffice`를 찾습니다. 변환에는 임시 폴더와 분리된 LibreOffice 프로파일을 사용합니다. 변환된 페이지에는 래스터 이미지 설정을 포함하여 [PDFIMPORT](PDFIMPORT.md)와 같은 가져오기 설정이 적용됩니다.

## Word 문서 포함

DOCX를 끌어다 놓은 뒤 **Embed Word document**(Word 문서 포함)을 선택하거나, [INSERTOBJ](INSERTOBJ.md)에서 DOCX를 선택합니다. DWG에는 원본 파일이 OLE 객체로 저장됩니다. 객체를 두 번 클릭하면 시스템의 기본 응용프로그램에서 문서가 열립니다.

LibreOffice가 있으면 첫 페이지 미리보기를 표시할 수 있습니다. 미리보기를 사용할 수 없으면 도면과 플롯에는 파일 카드만 표시됩니다. Word 페이지가 플롯에 나와야 하면 **Import page**(페이지 가져오기)를 사용하고, 인쇄하기 전에 플롯 미리보기를 확인합니다.
