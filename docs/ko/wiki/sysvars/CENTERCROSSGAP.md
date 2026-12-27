---
summary: 새 중심 표식에서 중심 십자와 연장선 사이의 간격을 설정합니다.
type: 문자열
saved: 도면
default: 0.05x
related: CENTERCROSSSIZE, CENTERMARKEXE, CENTEREXE, CENTERMARK, CENTERRESET
---

## 값
| 값 | 의미 |
|---|---|
| 양수 | 도면 단위의 고정된 간격 길이입니다. |
| 양수 뒤에 `x`를 붙인 값 | 원이나 호의 지름에 대한 비율입니다(예: `0.05x`). 비율은 0.45보다 클 수 없습니다. |
| ByLinetype | 간격이 지름의 0.05배인 기본 비율을 따릅니다. |

## 참고
- [`CENTERMARK`](../commands/CENTERMARK.md)에서 사용합니다. [`CENTERRESET`](../commands/CENTERRESET.md)은 현재 값을 기존 중심 표식에 적용합니다.
- 이 형식에 맞지 않는 값은 거부되고 값을 다시 묻습니다.
