---
summary: 표와 외부 스프레드시트 또는 CSV 파일 사이의 링크를 관리하고 링크된 표를 삽입합니다.
related: DATALINKUPDATE, DATAEXTRACTION, TABLE
ribbon: 삽입(Insert) 탭 › 연결 및 추출(Linking & Extraction) 패널
web: 웹 앱에서는 입력한 파일 경로를 사용하지 않습니다. 대신 파일을 직접 선택합니다.
---

## 사용법
1. 명령을 시작합니다. 왼쪽에 도면의 데이터 링크가 표시된 **Data Link Manager**(데이터 링크 관리자)가 열립니다.
2. **Create a new data link**(새 데이터 링크 만들기)를 클릭하거나, 링크를 선택하고 **Edit**(편집)을 클릭합니다.
3. **Data link name**(데이터 링크 이름)을 입력하고, **File**(파일)(CSV, TXT, XLS, XLSX, XLSB 또는 ODS)을 선택하고, **Path type**(경로 유형)(**Full path**(전체 경로), **Relative path**(상대 경로) 또는 **No path**(경로 없음))을 선택합니다.
4. 스프레드시트 파일이면 링크할 대상을 선택합니다: **Entire sheet**(전체 시트), **Named range**(명명된 범위) 또는 **Cell range**(셀 범위).
5. **OK**(확인)을 클릭하여 링크를 저장합니다. **Preview**(미리보기)에 링크된 데이터가 표시됩니다.
6. 데이터를 배치하려면 링크를 선택하고 **Insert Table**(표 삽입)을 클릭한 다음 삽입점을 지정합니다.

다른 버튼: **Delete**(삭제)는 선택한 링크를 제거하고, **Close**(닫기)는 관리자를 닫습니다.

## 명령행 형식
관리자를 건너뛰려면 `DATALINK` 뒤에 CSV 파일의 경로를 입력합니다(예: `DATALINK C:\data\parts.csv`). 파일을 읽은 뒤 새로 링크된 표의 삽입점을 지정합니다.

## 참고
- 편집기의 **More options**(추가 옵션)에는 **Allow writing to source file**(원본 파일에 쓰기 허용), **Use source formatting**(원본 서식 사용), **Keep table updated to source formatting**(표를 원본 서식에 맞게 계속 업데이트)가 있습니다.
- 파일을 찾을 수 없으면 세부 정보에 "Status: Source not found"가 표시됩니다.
- 파일이 변경된 뒤 링크된 표를 새로 고치거나 표를 파일에 다시 쓰려면 [`DATALINKUPDATE`](DATALINKUPDATE.md)를 사용합니다.
