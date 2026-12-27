---
summary: 작업을 계속하는 동안 플롯을 백그라운드에서 실행할지 설정합니다.
type: 정수(비트 코드)
saved: 프로그램 설정
default: 1(단일 플롯을 백그라운드에서 실행)
related: PLOT, PRINTALL, PUBLISH
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 플롯을 백그라운드에서 실행하지 않습니다 |
| 1 | 단일 플롯을 백그라운드에서 실행합니다 |
| 2 | 일괄 플롯을 백그라운드에서 실행합니다 |

비트 값을 더해 사용합니다. 3은 둘 다를 뜻합니다. 허용 범위는 0~3입니다.

## 참고
- 비트 1은 [`PLOT`](../commands/PLOT.md) 대화상자의 "Plot in background"(백그라운드에서 플롯) 확인란입니다.
- 일괄 플롯은 [`PRINTALL`](../commands/PRINTALL.md)과 [`PUBLISH`](../commands/PUBLISH.md)의 PDF 출력입니다.
