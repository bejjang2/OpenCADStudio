---
summary: 각도를 표시할 소수 자릿수를 설정합니다.
type: 정수
saved: 도면
default: 0
related: AUNITS, ANGBASE, ANGDIR, UNITS
---

## 값
허용 범위는 0~8입니다. 범위를 벗어난 값은 가장 가까운 한계값으로 설정됩니다.

## 참고
- 도/분/초 형식에서 0은 도만 정수로 표시하고, 1~2는 분을, 3~4는 초를 추가하며, 그보다 큰 값은 초에 소수 자리를 추가합니다.
- 이 값은 [`UNITS`](../commands/UNITS.md) 대화상자에서 설정합니다.
