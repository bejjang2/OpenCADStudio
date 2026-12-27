---
summary: 모델 공간의 선종류에 현재 주석 축척을 적용할지 여부를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 도면
default: 1(켜짐)
related: CANNOSCALE, LTSCALE, PSLTSCALE, CELTSCALE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 모델 공간의 선종류가 주석 축척을 무시합니다. |
| 1 | 모델 공간의 선종류에 주석 축척([`CANNOSCALE`](CANNOSCALE.md))이 적용됩니다. |

## 참고
- 값이 저장되어 있지 않은 도면은 1을 사용합니다.
