---
summary: PEDIT의 Smooth surface(표면 부드럽게)가 다각형 메시에 적용하는 부드럽게 하기의 종류를 설정합니다.
type: 정수
saved: 도면
default: 6(3차 B-스플라인)
related: PEDIT, SURFU, SURFV
---

## 값
| 값 | 의미 |
|---|---|
| 5 | 2차 B-스플라인 표면 |
| 6 | 3차 B-스플라인 표면 |
| 8 | 베지어 표면 |

5, 6, 8만 사용할 수 있습니다.

## 참고
- 3D 다각형 메시에 [`PEDIT`](../commands/PEDIT.md)의 Smooth surface(표면 부드럽게) 옵션을 적용할 때 사용됩니다.
- 옵션(Options) › 3D 모델링(3D Modeling)에서도 설정합니다.
