---
summary: 두 선 또는 직선 폴리라인 세그먼트 사이에 연관 중심선을 작성합니다.
related: CENTERMARK, CENTERRESET, CENTERDISASSOCIATE, CENTERREASSOCIATE
ribbon: 주석(Annotate) 탭 › 중심선(Centerlines) 패널
---

## 사용법
1. `CENTERLINE`을 실행합니다.
2. "Select first line or [Layer]:"에서 선 또는 폴리라인의 직선 세그먼트를 선택합니다.
3. "Select second line:"에서 다른 선이나 세그먼트를 선택합니다.
4. 둘의 한가운데에 중심선이 그려지고 명령이 끝납니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Layer**(레이어) (`L`) | 새 중심선과 중심 표식의 레이어를 설정합니다. 레이어 이름을 입력하거나, `.`을 입력하여 현재 레이어를 사용하거나, 객체를 선택하여 그 레이어를 사용합니다. `?`를 입력하면 레이어가 나열됩니다. **eXit**(종료) (`X`)를 입력하거나 Enter 키를 누르면 선택 프롬프트로 돌아갑니다. |

## 참고
- 두 선은 평행하거나 각을 이루며 만날 수 있습니다. 같은 선이나 세그먼트를 두 번 선택할 수 없습니다.
- 중심선은 연관되어 있어 원본 선을 변경하면 따라갑니다.
- 원본 선을 넘어 연장되는 길이는 [`CENTEREXE`](../sysvars/CENTEREXE.md)에서 가져옵니다. 선종류와 축척은 [`CENTERLTYPE`](../sysvars/CENTERLTYPE.md)과 [`CENTERLTSCALE`](../sysvars/CENTERLTSCALE.md)에서 가져옵니다. Layer(레이어) 옵션은 [`CENTERLAYER`](../sysvars/CENTERLAYER.md)를 설정합니다.
- 중심선은 현재 작업 평면에 배치됩니다.
