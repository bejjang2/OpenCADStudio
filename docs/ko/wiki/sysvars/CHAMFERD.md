---
summary: CHAMFER가 길이와 각도로 모따기할 때 시작값으로 사용하는 각도를 설정합니다.
type: 실수
saved: 저장 안 함
default: 0
related: CHAMFER, CHAMFERC, CHAMMODE
---

## 값
0 이상 180 미만의 각도이며 단위는 도입니다. LISP 루틴은 이 값을 라디안으로 읽고 설정합니다.

## 참고
- [`CHAMMODE`](CHAMMODE.md)가 1일 때 [`CHAMFER`](../commands/CHAMFER.md)에서 사용합니다. CHAMFER의 Angle(각도) 옵션으로도 설정합니다.
- 값은 현재 세션 동안만 유지됩니다.
