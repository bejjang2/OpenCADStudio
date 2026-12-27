---
summary: 새 중심선과 중심 표식의 선종류를 설정합니다.
type: 문자열
saved: 도면
default: 비어 있음(CENTER2 선종류)
related: CENTERLTSCALE, CENTERLTYPEFILE, CENTERLAYER, CENTERLINE, CENTERMARK, CELTYPE
---

## 값
| 값 | 의미 |
|---|---|
| (비어 있음) | CENTER2 선종류를 사용합니다. |
| . | 현재 선종류를 사용합니다. |
| ByLayer 또는 ByBlock | 해당 설정을 사용합니다. |
| 선종류 이름 | 이 선종류를 사용합니다. 도면이나 내장 선종류 카탈로그에 있어야 하며, 카탈로그의 선종류는 도면에 로드됩니다. |

## 참고
- 알 수 없는 선종류 이름은 거부되고 이름을 다시 묻습니다.
- [`CENTERLINE`](../commands/CENTERLINE.md)과 [`CENTERMARK`](../commands/CENTERMARK.md)에서 사용합니다.
