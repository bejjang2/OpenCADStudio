---
summary: 선택한 객체로 명명된 그룹을 작성하거나, 그룹을 나열하고 이름을 바꾸고 편집합니다.
related: UNGROUP
ribbon: 그리기(Draw) 탭 › 그룹(Groups) 패널
---

## 사용법
1. 객체를 선택한 다음 Enter 키를 누릅니다. 이미 객체가 선택되어 있으면 이 단계를 건너뜁니다.
2. Enter group name: 이름을 입력하거나, Enter 키를 눌러 괄호 안에 표시된 제안 이름을 사용합니다.

명령행에 그룹이 작성되었음이 표시됩니다.

## 명령행 형식
기존 그룹을 관리하려면 `GROUP` 뒤에 키워드를 입력합니다. 이 형식은 스크립트에 적합합니다.

| 형식 | 기능 |
|---|---|
| `GROUP LIST` (또는 `GROUP ?`) | 모든 그룹을 객체 수와 함께 나열합니다. |
| `GROUP RENAME <old name> <new name>` | 그룹의 이름을 바꿉니다. 새 이름은 이미 사용 중인 이름이 아니어야 합니다. |
| `GROUP ADD <name> [handle ...]` | 핸들로 지정한 객체를 그룹에 추가합니다. 핸들을 지정하지 않으면 선택한 객체를 추가합니다. |
| `GROUP REMOVE <name> [handle ...]` | 핸들로 지정한 객체를 그룹에서 제거합니다. 핸들을 지정하지 않으면 선택한 객체를 제거합니다. |

### -GROUP
`-GROUP`은 스크립트와 LISP 루틴에서 사용하는 방식대로 명령행에서 정해진 순서로 묻습니다:

`Enter a group option [?/Order/Add/Remove/Explode/REName/Selectable/Create] <Create>:`

| 옵션 | 이어서 묻는 항목 |
|---|---|
| `Create` | 이름(`*`를 입력하면 `*A1`, `*A2`, ...로 이름이 붙는 익명 그룹을 작성), 설명, 객체 |
| `Add` / `Remove` | 그룹 이름, 추가하거나 제거할 객체 |
| `Explode` | 그룹 이름. 그룹은 없어지고 객체는 남습니다. |
| `REName` | 그룹 이름, 새 이름 |
| `Selectable` | 그룹 이름, 선택 가능 상태와 선택 불가 상태를 서로 전환할지 여부 |
| `Order` | 그룹 이름, 이동할 첫 번째 객체의 위치, 이동할 대상 위치, 이동할 객체 수. `Reverse order`는 그룹 전체의 순서를 뒤집습니다. |
| `?` | 나열할 이름(와일드카드 사용 가능) |

공백이 있는 이름이나 설명은 큰따옴표로 묶어 입력합니다. 예: `-GROUP C "Beam 1" "Top bars"`.

## 참고
- 잠긴 레이어의 객체는 새 그룹에서 제외됩니다.
- [`PICKSTYLE`](../sysvars/PICKSTYLE.md)은 구성원 하나를 선택할 때 그룹 전체가 선택되는지를 조정하고, [`GROUPDISPLAYMODE`](../sysvars/GROUPDISPLAYMODE.md)는 선택한 그룹의 표시 방식을 조정합니다.
