---
summary: TXT2MTXT가 결합한 문자에 균일한 줄 간격을 적용할지 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 1(균일)
related: TXT2MTXT, TXT2MTXTCOMBINEMTEXT, TXT2MTXTWORDWRAP
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 각 단락이 원래 문자 객체와 다음 객체 사이의 간격을 유지합니다. |
| 1 | 균일한 줄 간격 |

## 참고
- [`TXT2MTXTCOMBINEMTEXT`](TXT2MTXTCOMBINEMTEXT.md)가 1인 동안에만 사용됩니다.
- [`TXT2MTXTWORDWRAP`](TXT2MTXTWORDWRAP.md)이 1인 동안에는 이 값과 관계없이 줄 간격이 균일합니다.
- [`TXT2MTXT`](../commands/TXT2MTXT.md)의 설정 창에서도 설정합니다.
