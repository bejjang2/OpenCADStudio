---
summary: 속성 정의를 만듭니다. 속성 정의는 태그, 프롬프트, 기본값으로 이루어지며, 블록에 포함되면 값을 채워 넣는 문자 필드가 됩니다.
related: BLOCK, ATTEDIT, ATTMAN, ATTSYNC, ATTDISP, INSERT
ribbon: 삽입(Insert) 탭 › 블록 정의(Block Definition) 패널; 그리기(Draw) 탭 › 블록(Block) 패널 (확장 영역); 블록 편집기(Block Editor) 탭 › 동작 매개변수(Action Parameters) 패널
---

## 사용법
1. `ATTDEF`를 실행합니다. 속성 정의 대화상자가 열립니다.
2. **Mode**(모드)에서 필요한 모드를 켭니다.
3. **Attribute**(속성)에서 **Tag**(태그), **Prompt**(프롬프트), **Default**(기본값) 값을 입력합니다.
4. **Text Settings**(문자 설정)에서 자리맞추기, 문자 스타일, 문자 높이, 회전을 설정하고, 여러 줄이면 경계 폭도 설정합니다.
5. **Insertion Point**(삽입점)에서 **Specify on-screen**(화면에서 지정)을 켜거나 X, Y, Z 좌표를 입력합니다.
6. **Define**(정의)를 클릭합니다. **Specify on-screen**(화면에서 지정)이 켜져 있으면 도면에서 시작점을 지정합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Invisible**(숨김) | 블록을 삽입할 때 속성 값이 표시되지 않습니다. |
| **Constant**(상수) | 값이 고정됩니다. 블록을 삽입할 때 값을 묻지 않습니다. |
| **Verify**(검증) | 블록을 삽입할 때 값을 확인하도록 묻습니다. |
| **Preset**(사전 설정) | 블록을 삽입할 때 묻지 않고 기본값을 사용합니다. |
| **Lock position**(위치 잠금) | 블록 안에서 속성의 위치를 잠급니다. |
| **Annotative**(주석) | 속성 문자에 주석 축척이 적용됩니다. |
| **Multiple lines**(여러 줄) | 값을 경계 폭 안에서 여러 줄로 쓸 수 있습니다. |
| **Align below previous attribute definition**(이전 속성 정의 아래에 정렬) | 새 정의를 이 도면에서 마지막으로 배치한 정의 바로 아래에 같은 문자 설정으로 배치합니다. |
| **Insert field**(필드 삽입) | 기본값에 필드를 넣습니다. |
| **Multiline editor**(여러 줄 편집기) | 여러 줄 속성의 기본값을 편집하는 문자 편집기를 엽니다. |

문자 높이, 회전, 경계 폭은 도면에서 지정할 수도 있습니다.

## 명령행 형식
`-ATTDEF`는 모든 항목을 명령행에서 묻기 때문에 스크립트에 적합합니다.
1. 현재 속성 모드를 나열합니다. 변경할 옵션 [Invisible/Constant/Verify/Preset/Lock position/Annotative/Multiple lines]를 입력하거나, 끝났으면 Enter 키를 누릅니다. 각 키워드는 해당 모드를 켜거나 끕니다.
2. 속성 태그 이름을 입력합니다. 태그는 비워 둘 수 없습니다.
3. 속성 프롬프트를 입력합니다.
4. 기본 속성 값(상수 속성이면 속성 값)을 입력합니다. 여러 줄이면 한 번에 한 줄씩 입력하고, 끝났으면 빈 줄에서 Enter 키를 누릅니다.
5. 문자의 시작점을 지정하거나 **Justify**(자리맞추기) (`J`) 또는 **Style**(스타일) (`S`)을 입력합니다. Enter 키를 누르면 이전 정의 아래에 배치합니다.
6. 높이와 회전 각도를 지정합니다.

여러 줄 속성에서는 대신 상자의 위치와 반대 구석을 지정합니다. 구석 프롬프트에서 **Height**(높이) (`H`), **Justify**(자리맞추기) (`J`), **Line spacing**(줄 간격) (`L`), **Rotation**(회전) (`R`), **Style**(스타일) (`S`) 또는 **Width**(폭) (`W`)을 입력할 수 있습니다.

## 참고
- 태그에는 공백을 사용할 수 없습니다.
- 모드와 주석 축척 설정은 다음 속성 정의에도 유지됩니다. 여러 줄은 매번 다시 꺼집니다.
- 속성 정의를 블록에 넣으려면 [`BLOCK`](BLOCK.md)을 사용합니다. 속성 정의를 두 번 클릭하면 태그, 프롬프트, 기본값을 편집할 수 있습니다.
- 꺾쇠괄호 안의 기본값은 도면의 단위를 사용합니다. 문자 높이는 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을, 회전은 [`ANGBASE`](../sysvars/ANGBASE.md)를 기준으로 한 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 사용하고, 줄 간격 비율은 소수 자릿수가 [`LUPREC`](../sysvars/LUPREC.md)인 십진수입니다.
- 설정 줄의 문자 높이도 같은 길이 형식을 사용합니다.
