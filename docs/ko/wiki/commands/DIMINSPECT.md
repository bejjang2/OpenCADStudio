---
summary: 레이블과 검사 비율이 있는 검사 프레임을 치수에 추가하거나 제거합니다.
related: DIMEDIT, DIMSTYLE
ribbon: 주석(Annotate) 탭 › 치수(Dimensions) 패널
---

## 사용법
1. 치수를 먼저 선택하거나, 대화상자에서 **Select dimensions**(치수 선택)을 클릭하여 선택합니다.
2. 검사 치수 대화상자에서 프레임 모양을 선택합니다: **Round**(둥근형), **Angular**(각진형) 또는 **None**(없음).
3. 필요에 따라 **Label**(레이블)과 **Inspection rate**(검사 비율)을 켜고 문자를 입력합니다.
4. **OK**(확인)을 클릭하면 선택한 치수에 검사 데이터가 추가됩니다. **Remove inspection**(검사 제거)를 클릭하면 제거됩니다.

## 명령행 형식
`-DIMINSPECT`는 명령행에서 물으므로 스크립트에 적합합니다:
1. `Add inspection data or [Remove] <Add>:` 추가하려면 Enter 키를 누르거나 `A`를 입력하고, 제거하려면 `R`을 입력합니다.
2. 치수를 선택하고 Enter 키를 누릅니다. Remove(제거)를 선택한 경우 이때 검사 데이터가 제거됩니다.
3. `Enter shape option [Round/Angular/None] <Round>:` `R`, `A` 또는 `N`을 입력합니다.
4. `Enter label data or <None>:` 레이블을 입력하거나, 없으면 Enter 키를 누릅니다.
5. `Enter inspection rate <100%>:` 비율을 입력하거나, Enter 키를 눌러 100%를 사용합니다.

## 참고
- 선택한 치수에 이미 검사 데이터가 있으면 대화상자가 그 값으로 열립니다. 그렇지 않으면 마지막으로 사용한 값이 표시됩니다.
- 잠긴 레이어의 치수는 건너뜁니다.
