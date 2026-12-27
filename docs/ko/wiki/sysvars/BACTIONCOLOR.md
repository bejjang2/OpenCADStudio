---
summary: 블록 편집기에서 동작의 색상을 설정합니다.
type: 문자열(색상)
saved: 프로그램 설정
default: 7
related: BPARAMETERCOLOR, BGRIPOBJCOLOR, BESETTINGS, BEDIT
---

## 값
| 값 | 의미 |
|---|---|
| BYLAYER | 현재 레이어의 색상 |
| BYBLOCK | 도면의 전경색 |
| 1~255 | 색상 번호. 7은 전경색입니다 |
| RGB:r,g,b | 트루컬러(예: RGB:255,128,0) |

## 참고
- [`BESETTINGS`](../commands/BESETTINGS.md) 대화상자에서도 이 값을 설정합니다.
