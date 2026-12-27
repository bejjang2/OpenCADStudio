---
summary: 새 객체에 적용할 색상을 설정합니다.
type: 문자열
saved: 도면
default: ByLayer
related: COLOR, CLAYER, CELTYPE, CETRANSPARENCY
---

## 값
| 값 | 의미 |
|---|---|
| ByLayer | 새 객체가 자신이 속한 레이어의 색상을 사용합니다. |
| ByBlock | 새 객체가 자신이 포함되어 삽입되는 블록의 색상을 사용합니다. |
| 1-255 | 색상 번호입니다. |
| red(빨간색), yellow(노란색), green(녹색), cyan(하늘색), blue(파란색), magenta(선홍색), white(흰색) | 색상 번호 1~7의 색상 이름입니다. |

## 참고
- `CECOLOR` 또는 [`COLOR`](../commands/COLOR.md)를 입력하면 새 색상을 묻습니다. `CECOLOR`와 값을 함께 입력하면(예: `CECOLOR 1`) 바로 설정됩니다.
- 값 없이 Enter 키를 누르면 현재 색상이 표시됩니다.
- 리본의 색상 컨트롤도 같은 값을 표시하고 설정합니다.
