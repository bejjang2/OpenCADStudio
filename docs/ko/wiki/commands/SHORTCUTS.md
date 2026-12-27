---
summary: 키 할당을 확인, 추가, 변경, 제거하는 키보드 단축키 대화상자를 엽니다.
related: ALIASEDIT, CUIEXPORT, CUIIMPORT, OPTIONS
---

## 사용법
1. 명령을 시작합니다. 모든 키와 각 키가 실행하는 명령이 표시된 키보드 단축키(Keyboard Shortcuts) 대화상자가 열립니다.
2. 키 할당을 변경하거나, 새로 추가하거나, 모든 단축키를 기본값으로 재설정합니다.
3. 변경 내용을 적용합니다. 중복된 키는 무시되며, 저장하지 않은 변경 내용이 있으면 대화상자를 닫기 전에 확인합니다.

행을 클릭한 뒤에는 위쪽/아래쪽 화살표 키로 표시된 행 중에서 위 또는 아래 행을 선택합니다. 대화상자가 키 조합 입력을 기다리는 동안에는 화살표 키가 단축키 입력으로 처리됩니다.

## 명령행 형식
대화상자 없이 단축키를 관리할 수도 있습니다:
- `SHORTCUTS LIST`(또는 `SHORTCUTS ?`)는 대화상자를 엽니다.
- `SHORTCUTS SET <key> <command>`는 키를 할당합니다. 예: `SHORTCUTS SET CTRL+D DIST`.
- `SHORTCUTS CLEAR <key>`는 키 할당을 제거합니다(`DELETE`와 `REMOVE`도 사용할 수 있습니다).

## 참고
- 보조 키를 누른 채 마우스 오른쪽 버튼을 클릭하는 것도 키로 취급합니다: `SHIFT+RIGHTCLICK`, `CTRL+RIGHTCLICK`, `CTRL+SHIFT+RIGHTCLICK`. 기본적으로 Shift+오른쪽 클릭(macOS 이외에서는 Ctrl+오른쪽 클릭도)은 객체 스냅 메뉴(`SNAPMENU`)를 엽니다. 이 키에 다른 명령을 할당할 수 있습니다. 예: `SHORTCUTS SET CTRL+RIGHTCLICK LINE`.
- 변경 내용은 사용자 설정과 함께 저장됩니다.
- 이 대화상자는 옵션 대화상자에서도 열 수 있습니다.
