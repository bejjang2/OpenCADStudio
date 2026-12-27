---
summary: 새 중심선과 중심 표식을 배치할 레이어를 설정합니다.
type: 문자열
saved: 도면
default: .(현재 레이어 사용)
related: CENTERLTYPE, CENTERLTSCALE, CENTERLINE, CENTERMARK, CLAYER
---

## 값
| 값 | 의미 |
|---|---|
| . | 현재 레이어를 사용합니다. |
| 레이어 이름 | 이 레이어를 사용합니다. 도면에 아직 없으면 새로 만듭니다. |

## 참고
- 빈 값은 거부됩니다.
- [`CENTERLINE`](../commands/CENTERLINE.md)과 [`CENTERMARK`](../commands/CENTERMARK.md)에서 사용합니다. 리본의 중심 레이어 컨트롤에도 같은 값이 표시됩니다.
