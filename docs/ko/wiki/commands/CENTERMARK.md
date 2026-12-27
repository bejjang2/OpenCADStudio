---
summary: 원과 호에 연관 중심 표식을 추가합니다.
related: CENTERLINE, CENTERRESET, CENTERDISASSOCIATE, CENTERREASSOCIATE, DIMCENTER
ribbon: 주석(Annotate) 탭 › 중심선(Centerlines) 패널
---

## 사용법
1. `CENTERMARK`를 실행합니다.
2. "Select circle or arc to add center mark or [Layer]:"에서 원이나 호를 선택합니다. 중심 표식이 추가됩니다.
3. 표식을 더 추가하려면 원이나 호를 더 선택합니다.
4. Enter 키를 눌러 끝냅니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Layer**(레이어) (`L`) | 새 중심 표식과 중심선의 레이어를 설정합니다. 레이어 이름을 입력하거나, `.`을 입력하여 현재 레이어를 사용하거나, 객체를 선택하여 그 레이어를 사용합니다. `?`를 입력하면 레이어가 나열됩니다. **eXit**(종료) (`X`)를 입력하거나 Enter 키를 누르면 선택 프롬프트로 돌아갑니다. |

## 참고
- 표식은 연관되어 있어 원이나 호를 이동하거나 크기를 바꾸면 따라갑니다.
- 크기와 모양은 [`CENTERCROSSSIZE`](../sysvars/CENTERCROSSSIZE.md), [`CENTERCROSSGAP`](../sysvars/CENTERCROSSGAP.md), [`CENTEREXE`](../sysvars/CENTEREXE.md), [`CENTERMARKEXE`](../sysvars/CENTERMARKEXE.md), [`CENTERLTYPE`](../sysvars/CENTERLTYPE.md), [`CENTERLTSCALE`](../sysvars/CENTERLTSCALE.md)에서 가져옵니다. Layer(레이어) 옵션은 [`CENTERLAYER`](../sysvars/CENTERLAYER.md)를 설정합니다.
- 원이나 호가 아닌 것을 선택하면 "Object selected is not a circle or arc."(선택한 객체가 원이나 호가 아님)가 표시됩니다.
