---
summary: 구름형 수정 기호를 이루는 호의 길이를 서로 다르게 할지 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: ON (1)
related: REVCLOUD, REVCLOUDAPPROXARCLEN
---

## 값
| 값 | 의미 |
|---|---|
| 0 (OFF) | 모든 호의 길이가 같습니다. |
| 1 (ON) | 호의 길이가 설정된 호 길이의 3분의 2에서 3분의 4 사이에서 무작위로 달라집니다. |

## 참고
- 0, 1, ON 또는 OFF를 입력할 수 있습니다.
- 호 길이는 [`REVCLOUDAPPROXARCLEN`](REVCLOUDAPPROXARCLEN.md)에서 가져옵니다.
