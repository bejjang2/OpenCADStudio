---
summary: 새 객체에 적용할 투명도를 설정합니다.
type: 문자열
saved: 도면
default: ByLayer
related: CECOLOR, CLAYER, CELTYPE
---

## 값
| 값 | 의미 |
|---|---|
| ByLayer(또는 -1) | 새 객체가 자신이 속한 레이어의 투명도를 사용합니다. |
| ByBlock(또는 -2) | 새 객체가 자신이 포함되어 삽입되는 블록의 투명도를 사용합니다. |
| 0-90 | 퍼센트 단위의 고정된 투명도입니다. 0은 완전히 불투명합니다. |

## 참고
- `CETRANSPARENCY`를 입력하거나 [`SETVAR`](../commands/SETVAR.md)를 사용합니다. 그 밖의 값은 거부됩니다.
- 변경은 실행 취소할 수 있습니다.
