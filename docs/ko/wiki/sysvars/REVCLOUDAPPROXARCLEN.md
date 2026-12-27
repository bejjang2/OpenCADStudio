---
summary: 새 구름형 수정 기호의 대략적인 호 길이를 설정합니다.
type: 실수
saved: 도면
default: 0(뷰에 따름)
related: REVCLOUD, REVCLOUDARCVARIANCE
---

## 값
도면 단위로 길이를 입력하거나, 두 점을 지정하여 그 사이의 거리를 사용합니다. 값이 0이면 [`REVCLOUD`](../commands/REVCLOUD.md)는 현재 뷰 대각선 길이의 20분의 1을 사용합니다.

## 참고
- [`REVCLOUD`](../commands/REVCLOUD.md)의 Arc length(호 길이) 옵션으로도 이 값이 설정됩니다.
- 프롬프트에는 값이 도면의 단위로 표시됩니다. 예를 들어 건축 단위 도면에서는 `<1'-6">`로 표시됩니다. 입력하는 값에는 단위 이름을 붙일 수 있습니다(`1'`, `2cm`).
