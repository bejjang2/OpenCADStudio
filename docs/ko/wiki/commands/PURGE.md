---
summary: 사용하지 않는 블록, 레이어, 선종류, 스타일, 빈 그룹, 길이가 0인 형상, 빈 문자를 도면에서 제거합니다.
related: FINDNONPURGEABLE, OVERKILL, AUDIT
ribbon: 관리(Manage) 탭 › 정리(Cleanup) 패널
---

## 사용법
1. 명령을 실행합니다. 소거 대화상자에 제거할 수 있는 모든 항목이 종류별로 묶여 개수와 함께 나열됩니다. 블록, 레이어, 선종류, 문자 스타일, 치수 스타일, 다중지시선 스타일, 표 스타일, 여러 줄 스타일, 빈 그룹, 재료, 등록된 응용프로그램, 길이가 0인 형상, 빈 문자 객체입니다.
2. 제거할 항목을 선택 표시합니다. 그룹을 선택 표시하면 그룹의 모든 항목이 선택 표시됩니다.
3. **Purge Checked Items**(선택 표시한 항목 소거)를 클릭하거나, 나열된 모든 항목을 제거하려면 **Purge All**(모두 소거)를 클릭합니다.
4. 대화상자는 열린 상태로 유지되고 남은 항목이 표시됩니다. 끝나면 **Close**(닫기)를 클릭합니다.

제거할 수 있는 항목이 없으면 대화상자에 그렇게 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Purge nested items**(내포된 항목 소거) | 선택한 항목이 없어진 뒤 사용되지 않게 되는 항목도 제거합니다. 예를 들어 소거된 블록 안에서만 사용된 레이어가 해당합니다. 기본적으로 켜져 있습니다. |

## 명령행 형식
`-PURGE`는 명령행에서 물으므로 스크립트에 적합합니다.
1. `Enter type of unused objects to purge [Blocks/DEtailviewstyles/Dimstyles/Groups/LAyers/LTypes/MAterials/MLeaderstyles/Mlinestyles/Plotstyles/SHapes/textSTyles/Tablestyles/Visualstyles/Regapps/Zero-length geometry/Empty text objects/Orphaned data/All]:`
2. `Enter name(s) to purge <*>:`에서 이름이나 와일드카드를 쉼표로 구분하여 입력하거나, Enter 키를 눌러 모두 선택합니다.
3. `Verify each name to be purged? [Yes/No] <Y>:`에는 어느 쪽으로 답해도 추가 질문 없이 항목이 제거됩니다.

**DEtailviewstyles**(상세 뷰 스타일), **Plotstyles**(플롯 스타일), **SHapes**(쉐이프), **Visualstyles**(비주얼 스타일), **Orphaned data**(고아 데이터)는 소거되지 않습니다. 프로그램이 읽지 않고 그대로 보관하는 데이터가 이 항목들을 참조할 수 있어, 제거하면 파일이 손상될 수 있기 때문입니다. 이 유형들은 그 사실을 보고하므로 스크립트는 계속 실행됩니다.

`PURGE LAYERS A*,TMP`처럼 `PURGE` 뒤에 유형과 선택적인 이름 목록을 입력할 수도 있습니다. 유형은 `ALL`, `BLOCKS`, `LAYERS`, `LINETYPES`, `STYLES`, `DIMSTYLES`, `MLEADERSTYLES`, `TABLESTYLES`, `MLINESTYLES`, `GROUPS`, `MATERIALS`, `REGAPPS`, `ZEROLENGTH`, `EMPTYTEXT`입니다.

**All**(모두)는 사용하지 않는 모든 명명된 항목을 제거하지만 형상은 제거하지 않습니다. 길이가 0인 형상과 빈 문자는 유형을 지정하거나 대화상자에서 선택한 경우에만 제거됩니다.

## 참고
- 도면 어디에서도 사용되지 않는 항목만 표시됩니다. 현재 레이어와 현재 스타일, Standard 스타일, Global, ByLayer, ByBlock 재료, 외부 참조에 속한 항목은 항상 유지됩니다.
- 레이어가 한 뷰포트에서만 사용하는 선종류도 사용 중인 것이므로 유지됩니다.
- 재지정이 있는 치수 스타일(`NAME$0`)은 재지정이 제거된 뒤에 제거됩니다.
- 길이가 0인 형상은 길이가 없는 선, 호, 원, 경량 폴리라인을 뜻하고, 빈 문자는 공백만 있는 문자와 여러 줄 문자를 뜻합니다. 모델 공간과 시트에 있는 객체만 표시되며, 잠긴 레이어의 객체는 유지됩니다.
- 블록을 제거하면 그 블록이 사용하던 레이어, 선종류, 스타일, 내포된 블록이 사용되지 않게 될 수 있습니다. 한 번의 소거는 더 제거할 것이 없을 때까지 반복됩니다.
- 등록된 응용프로그램(Regapps)은 도면의 확장 데이터가 그 이름을 사용하지 않을 때 표시됩니다. ACAD와 프로그램 자체가 데이터를 쓰는 응용프로그램(AcadAnnotative, AcCmTransparency, AcAecLayerStandard)은 항상 유지됩니다.
- 제거된 블록이 남긴 그리기 순서 데이터도 정리됩니다.
- 명령행에 종류별로 제거된 항목의 수가 표시됩니다.
- 소거는 한 번에 실행 취소할 수 있습니다.
- PURGE와 -PURGE는 블록 편집기 안에서 사용할 수 없습니다.
