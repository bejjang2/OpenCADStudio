---
summary: 객체 특성과 블록 속성 값을 도면의 표나 외부 파일 또는 둘 다로 추출합니다.
related: DATALINK, DATALINKUPDATE, TABLE, EATTEXT
ribbon: 삽입(Insert) 탭 › 연결 및 추출(Linking & Extraction) 패널
web: 웹 앱에서는 추출 설정 파일이 도면 옆에 저장되지 않고 다운로드됩니다.
---

## 사용법
`DATAEXTRACTION`은 **Data Extraction**(데이터 추출) 마법사를 엽니다. **Next**(다음)과 **Back**(뒤로)로 페이지를 이동합니다.
1. **Begin**(시작): **Create a new data extraction**(새 데이터 추출 만들기), **Use a previous extraction as a template (.dxex)**(이전 추출을 템플릿으로 사용) 또는 **Edit an existing data extraction**(기존 데이터 추출 편집)을 선택하고 설정 파일을 지정합니다.
2. **Define data source**(데이터 원본 정의): 현재 도면, 현재 도면에서 선택한 객체, 또는 도면 및 폴더 목록을 사용합니다. 목록에는 **Include current drawing**(현재 도면 포함)과 **Include subfolders**(하위 폴더 포함)을 사용할 수 있습니다.
3. **Select objects**(객체 선택): 읽을 객체 유형과 블록을 체크합니다. 필터를 사용하면 블록만, 블록이 아닌 객체만, 속성이 있는 블록만 또는 사용 중인 객체만 표시할 수 있습니다.
4. **Properties**(특성): 추출할 특성을 체크합니다. 범주 필터를 사용하면 목록을 줄일 수 있습니다.
5. **Refine data**(데이터 다듬기): **Combine identical rows**(동일한 행 결합), **Show count column**(개수 열 표시), **Show name column**(이름 열 표시)를 선택합니다.
6. **Choose output**(출력 선택): **Insert data extraction table into drawing**(데이터 추출 표를 도면에 삽입), **Output data to external file (.xlsx .csv .txt)**(외부 파일로 데이터 출력) 또는 둘 다를 선택합니다.
7. **Table style**(표 스타일): 표 스타일, 제목, 그리고 제목 행, 머리글 행, 데이터 행의 셀 스타일을 선택합니다.
8. **Finish**(마침): **Finish**(마침)을 클릭합니다. 외부 파일이 저장됩니다. 표를 선택했으면 삽입점을 지정합니다.

## 명령행 형식
`-DATAEXTRACTION`은 마법사 없이 저장된 추출을 실행합니다. 다음을 묻습니다.
1. 추출에 사용할 템플릿 파일(`.dxex` 파일)의 경로를 입력합니다. 상대 경로는 먼저 도면 옆에서 찾습니다.
2. 추출에서 표를 만들면 표의 삽입점을 지정합니다.

이 형식은 스크립트에 적합합니다.

## 참고
- 도면이 먼저 저장되어 있어야 합니다. 저장되어 있지 않으면 마법사가 열리기 전에 저장할지 묻는 알림이 표시됩니다.
- 설정은 `.dxex` 파일에 저장되므로 같은 추출을 다시 실행하거나 템플릿으로 사용할 수 있습니다.
- 추출 표는 해당 설정에 계속 연결되어 있습니다. [`DATALINKUPDATE`](DATALINKUPDATE.md)는 추출을 다시 실행하고 표를 새로 고칩니다.
