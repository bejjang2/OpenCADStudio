---
summary: 현재 뷰를 이름으로 저장하고, 명명된 뷰를 복원, 나열, 삭제합니다.
related: VPORTS, PLAN, RENAME, UCS, VISUALSTYLES
---

## 사용법
1. `VIEW [List / Save / Restore / Delete]:`에서 옵션을 입력합니다.
2. **Save**(저장), **Restore**(복원), **Delete**(삭제)에서는 뷰 이름을 입력합니다.

`VIEW SAVE Detail1` 또는 `VIEW Detail1`(해당 뷰를 복원)처럼 모두 한 줄에 입력할 수도 있습니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **List**(목록) (`LIST`) | 도면의 명명된 뷰를 나열합니다. |
| **Save**(저장) (`SAVE`) | 현재 뷰를 입력한 이름으로 저장합니다. 같은 이름의 기존 뷰는 대치됩니다. |
| **Restore**(복원) (`RESTORE`) | 명명된 뷰를 비주얼 스타일까지 포함하여 복원합니다. |
| **Delete**(삭제) (`DELETE`) | 명명된 뷰를 삭제합니다. |

## 명령행 형식
`-VIEW`는 `Enter an option [?/Delete/Orthographic/Restore/Save/sEttings/Window]:`를 표시하며, 모든 답을 입력으로 받으므로 스크립트에 적합합니다:

| 옵션 | 기능 |
|---|---|
| **?** | 입력한 이름과 일치하는 뷰를 나열합니다(와일드카드 사용 가능, Enter 키를 누르면 모두 나열). 모델 공간은 M, 도면 공간은 P로 표시됩니다. |
| **Delete**(삭제) (`D`) | 입력한 이름과 일치하는 뷰를 삭제합니다. |
| **Orthographic**(직교) (`O`) | 표준 뷰를 설정합니다: **Top**(평면도), **Bottom**(저면도), **Front**(정면도), **BAck**(배면도), **Left**(좌측면도) 또는 **Right**(우측면도). |
| **Restore**(복원) (`R`) | 명명된 뷰를 복원합니다. 배치 시트에서 모델 공간 뷰를 복원하면 뷰를 넣을 뷰포트를 선택하라는 메시지가 표시됩니다. |
| **Save**(저장) (`S`) | 현재 뷰를 이름으로 저장합니다. |
| **sEttings**(설정) (`E`) | 저장된 뷰를 변경합니다: **Background**(배경: 색상, 그라데이션, 이미지 또는 없음), **Categorize**(범주 지정), **Layer snapshot**(레이어 스냅샷: 저장 또는 삭제), **live Section**(라이브 단면), **Ucs**(새 명명된 뷰에 현재 UCS를 저장할지 여부), **Visual style**(비주얼 스타일). |
| **Window**(윈도우) (`W`) | 이름을 입력한 다음 두 구석을 지정합니다. 그 윈도우의 뷰가 저장됩니다. |

첫 번째 `-VIEW` 프롬프트에서 사전 설정 이름을 직접 입력할 수도 있습니다: `TOP`, `BOTTOM`, `FRONT`, `BACK`, `LEFT`, `RIGHT`, `SWISO`, `SEISO`, `NEISO` 또는 `NWISO`.

## 참고
- `VIEW TOP`, `VIEW FRONT` 등의 사전 설정 이름과 `VIEW ISO`로도 표준 뷰를 설정할 수 있습니다. 같은 이름의 저장된 뷰가 있으면 사전 설정 이름이 우선합니다.
- 명명된 뷰는 도면에 저장됩니다. 이름을 바꾸려면 [`RENAME`](RENAME.md)을 사용합니다.
- 직교 UCS 설정이 켜져 있으면 직교 사전 설정은 해당하는 UCS도 함께 설정합니다.
