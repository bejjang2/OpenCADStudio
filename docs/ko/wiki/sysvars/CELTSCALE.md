---
summary: 새 객체에 적용할 선종류 축척을 설정합니다.
type: 실수
saved: 도면
default: 1.0
related: LTSCALE, CELTYPE, LINETYPE
---

## 값
모든 양수를 사용할 수 있습니다. 0과 음수는 거부됩니다.

## 참고
- 객체의 최종 대시 크기는 객체 자체의 선종류 축척에 [`LTSCALE`](LTSCALE.md)을 곱한 값입니다.
- `CELTSCALE`을 입력하거나 [`SETVAR`](../commands/SETVAR.md)를 사용하여 설정합니다.
