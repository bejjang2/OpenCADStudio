---
summary: 새 서피스를 절차적 서피스로 만들지 NURBS 서피스로 만들지 설정합니다.
type: 정수
saved: 저장 안 함
default: 0
related: SURFNETWORK, SURFPATCH, SURFBLEND, CONVTONURBS
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 절차적 서피스 |
| 1 | NURBS 서피스 |

## 참고
- [`SURFNETWORK`](../commands/SURFNETWORK.md), [`SURFPATCH`](../commands/SURFPATCH.md), [`SURFBLEND`](../commands/SURFBLEND.md), [`SURFOFFSET`](../commands/SURFOFFSET.md), [`SURFFILLET`](../commands/SURFFILLET.md)으로 만든 서피스가 이 설정을 따릅니다.
- 값은 현재 세션 동안만 유지됩니다.
