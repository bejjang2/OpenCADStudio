---
summary: DGN 파일의 요소를 도면 객체로 가져옵니다.
related: DGNATTACH, IMPORT, PDFIMPORT
ribbon: 삽입(Insert) 탭 › 가져오기(Import) 패널
---

## 사용법
1. 파일 대화상자에서 DGN 파일을 선택합니다.
2. DGN 가져오기 대화상자에서 옵션을 설정합니다:
   - **Model**(모델): 가져올 설계 모델입니다. 시트 모델은 목록에 표시되지 않습니다.
   - **Target**(대상): **New Drawing**(새 도면) 또는 **Current Drawing**(현재 도면)으로 가져옵니다. 현재 도면으로 가져올 때는 이미 있는 이름을 처리하는 방법으로 **Add prefix to dependent definitions**(종속 정의에 접두사 추가) 또는 **Ignore duplicate names**(중복 이름 무시)를 선택합니다.
   - **Units**(단위): 파일의 **Master unit**(주 단위) 또는 **Sub unit**(하위 단위)를 사용합니다.
   - **Explode text nodes to text elements**(문자 노드를 문자 요소로 분해): 문자 노드의 각 행을 별도의 문자 객체로 가져옵니다.
   - **External DGN references**(외부 DGN 참조): 블록이나 참조로 결합하거나, 무시하거나, DGN 언더레이로 부착합니다. 변환된 도면이 이미 있을 때의 처리 방법(묻기, 덮어쓰기, 유지)도 선택합니다.
   - **Property mapping**(특성 매핑): 표준 매핑 설정이 DGN의 색상, 레벨, 선 스타일, 선 두께를 도면의 색상, 레이어, 선종류, 선가중치로 바꾸는 방식을 보여 줍니다.
3. **Import**(가져오기)를 클릭합니다.

## 명령행 형식
`-DGNIMPORT`는 명령행에서 물으므로 스크립트에 적합합니다:
1. `Enter filename for DGN import:` 파일 경로를 입력합니다.
2. `Enter name of model or [?]:` 모델 이름을 입력하거나, Enter 키를 눌러 첫 번째 모델을 사용하거나, `?`를 입력하여 모델 목록을 표시합니다.
3. `Specify conversion units [Master/Sub] <Master>:` `M` 또는 `S`를 입력합니다.
4. `Specify mapping setup or [?] <Standard>:` 매핑 설정 이름을 입력하거나, Enter 키를 눌러 표준 설정을 사용하거나, `?`를 입력하여 목록을 표시합니다.
   - 설정 이름 뒤에 V7 문자 코드 페이지를 접미사로 붙일 수 있습니다. `Standard;codepage=1250`은 파일의 문자를 Windows-1250으로 읽으며(체코어/슬로바키아어 DGN 파일의 저장 방식), 선택기의 다른 코드 페이지(`1251`, `1253`-`1258`, `874`, `932`, `936`, `949`, `950`, UTF-8인 `65001`)도 같은 방식으로 지정합니다. `Standard;codepage=1252`는 기본값을 명시적으로 선택합니다.

대화상자에서도 V7 파일에 대해 **V7 text code page**(V7 문자 코드 페이지) 카드로 같은 선택을 할 수 있습니다. 디코더가 지원하는 Windows 코드 페이지, 즉 기본값인 Windows-1252와 1250, 1251, 1253-1258, Windows-874, Shift-JIS (932), GBK (936), 한국어 완성형 (949), Big5 (950), UTF-8 (65001)이 있습니다. 카드에는 저장된 설정이 표시되고, 가져오기를 실행하면 선택한 값이 저장됩니다. 모델 미리보기와 매핑 행은 즉시 다시 디코딩됩니다.

## 참고
- [`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 `DGNIMPORT`는 명령행 형식을 사용합니다.
- [`DGNIMPORTMODE`](../sysvars/DGNIMPORTMODE.md)는 대화상자가 열릴 때의 대상을 설정합니다.
- 새 도면으로 가져오면 도면이 바로 열리고 가져오기가 완성될 때 내용이 채워지므로, 큰 파일에서도 창이 계속 반응합니다. 그 전에 해당 도면을 편집하거나 저장하거나 닫으면 가져온 내용은 다른 새 도면에서 열립니다.
- V7 파일에는 문자 코드 페이지가 명시되어 있지 않습니다. 기본 디코딩은 Windows-1252이며, 체코어 및 슬로바키아어 파일(그리고 그 밖의 서유럽/중부 유럽 코드 페이지)에는 위의 코드 페이지를 명시해야 합니다.
- [`IMPORT`](IMPORT.md)로도 DGN 파일을 열 수 있습니다.
- 잘못되었거나 지원되지 않는 DGN 파일은 메시지와 함께 거부됩니다.
