---
summary: 선택한 객체에 파일, 웹 페이지 또는 이 도면의 뷰로 연결되는 링크를 부착하거나, 객체에 있는 링크를 편집합니다.
related: HYPERLINKOPTIONS, HYPERLINKBASE
ribbon: 삽입(Insert) 탭 › 데이터(Data) 패널
---

## 사용법
1. 객체를 선택한 다음 `HYPERLINK`를 실행합니다. 선택한 객체가 없으면 객체를 선택하도록 요청합니다. 선택이 끝나면 Enter 키를 누릅니다.
2. **Insert Hyperlink**(하이퍼링크 삽입) 창이 열립니다(객체에 이미 링크가 있으면 **Edit Hyperlink**(하이퍼링크 편집)).
3. 링크의 대상을 선택합니다:
   - **File or web page**(파일 또는 웹 페이지): **Address**(주소)(파일, 웹 주소, 또는 파일의 뷰나 배치를 여는 `file#location`)를 입력하거나, **File...**(파일)을 클릭하여 찾아봅니다. 경로를 도면에 대한 상대 경로로 저장하려면 **Relative path**(상대 경로)를 켭니다.
   - **View of this drawing**(이 도면의 뷰): 현재 도면의 **Views and layouts**(뷰 및 배치) 중 하나를 선택합니다.
4. 링크에 표시되는 문자인 **Text to display**(표시할 문자)를 입력합니다.
5. **OK**(확인)을 클릭하여 적용합니다. **Remove Link**(링크 제거)는 객체에서 링크를 제거합니다. 선택한 객체들의 링크가 서로 다르면 창에 그 사실이 표시됩니다.

## 명령행 형식
`-HYPERLINK`는 명령행에서만 작동하며 스크립트에 적합합니다.

1. `Enter an option [Remove/Insert] <Insert>:`
2. **Insert**(삽입)인 경우: `Enter hyperlink insert option [Area/Object] <Object>:`
   - **Object**(객체): 객체를 선택합니다.
   - **Area**(영역): 첫 번째 구석과 반대쪽 구석을 지정합니다. `URLLAYER` 레이어(없으면 빨간색으로 작성됨)에 닫힌 직사각형이 그려지고 여기에 링크가 부착됩니다.
3. `Enter hyperlink <current drawing>:` 파일 또는 웹 주소를 입력합니다.
4. `Enter named location <none>:` 뷰 또는 배치 이름을 입력하거나 Enter 키를 누릅니다.
5. `Enter description <none>:` 표시할 문자를 입력하거나 Enter 키를 누릅니다.

**Remove**(제거)인 경우: 객체를 선택합니다. 객체의 링크가 번호와 함께 나열됩니다. `Enter number, hyperlink, or * for all:`에서 번호나 주소를 입력하거나, `*`를 입력하여 모두 제거합니다.

| 옵션 | 기능 |
|---|---|
| **Insert**(삽입) (`I`) | 객체 또는 새 직사각형 영역에 링크를 추가합니다. |
| **Remove**(제거) (`R`) | 선택한 객체에서 링크를 제거합니다. |
| **Area**(영역) (`A`) | `URLLAYER`에 직사각형을 그리고 링크를 부착합니다. |
| **Object**(객체) (`O`) | 선택한 객체에 링크를 부착합니다. |

## 참고
- 객체를 선택한 상태에서 `HYPERLINK <address>`를 입력할 수도 있습니다. 링크의 주소만 변경되고 문자와 명명된 위치는 유지됩니다. 잠긴 레이어의 객체는 건너뜁니다.
- 모든 변경은 실행 취소할 수 있습니다.
