---
summary: 새 중심선과 새 중심 표식의 연장선이 형상을 넘어 연장되는 길이를 설정합니다.
type: 실수
saved: 도면
default: 영국식 도면에서는 0.12, 미터법 도면에서는 3.5
related: CENTERMARKEXE, CENTERLINE, CENTERMARK, CENTERRESET
---

## 값
모든 유한한 수를 도면 단위의 길이로 입력합니다.

## 참고
- 도면이 미터법 측정 단위나 미터법 삽입 단위를 사용하면 기본값은 3.5이고, 그렇지 않으면 0.12입니다.
- [`CENTERLINE`](../commands/CENTERLINE.md)과 [`CENTERMARK`](../commands/CENTERMARK.md)에서 사용합니다. [`CENTERRESET`](../commands/CENTERRESET.md)은 기존 중심선과 중심 표식의 연장 길이를 이 값으로 되돌립니다.
- 프롬프트에는 값이 도면의 단위로 표시됩니다. 예를 들어 건축 단위 도면에서는 `<1'-6">`로 표시됩니다. 입력하는 값에는 단위 이름을 붙일 수 있습니다(`1'`, `2cm`).
