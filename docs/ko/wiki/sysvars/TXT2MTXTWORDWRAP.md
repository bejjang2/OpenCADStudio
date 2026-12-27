---
summary: TXT2MTXT가 결합한 줄을 자동 줄바꿈되는 하나의 단락으로 이을지 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 1(켜짐)
related: TXT2MTXT, TXT2MTXTCOMBINEMTEXT, TXT2MTXTLINESPACING
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 각 문자 객체가 개별 단락이 됩니다. |
| 1 | 줄이 공백으로 이어지고, 선택한 객체에서 가져온 폭에 맞춰 자동으로 줄바꿈됩니다. |

## 참고
- [`TXT2MTXTCOMBINEMTEXT`](TXT2MTXTCOMBINEMTEXT.md)가 1인 동안에만 사용됩니다.
- 이 값이 1인 동안에는 줄 간격이 항상 균일합니다.
- [`TXT2MTXT`](../commands/TXT2MTXT.md)의 설정 창에서도 설정합니다.
