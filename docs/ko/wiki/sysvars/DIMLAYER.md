---
summary: 새 치수를 배치할 레이어를 설정합니다.
type: 문자열
saved: 도면
default: "."(현재 레이어 사용)
related: HATCHLAYER, XREFLAYER, TEXTLAYER, MLEADERLAYER, DIMCONTINUEMODE
---

## 값
| 값 | 의미 |
|---|---|
| . | 새 치수가 현재 레이어에 놓입니다. 빈 값도 같은 의미입니다. |
| 레이어 이름 | 새 치수가 이 레이어에 놓입니다. 레이어가 없으면 첫 번째 치수를 배치할 때 만들어집니다. |

## 참고
- 값 없이 `DIMLAYER`만 입력하면 현재 설정을 확인하고 새 설정을 입력할 수 있습니다.
- 리본과 신속 접근 도구막대의 Dimension Layer(치수 레이어) 목록도 같은 값을 표시하고 설정합니다.
