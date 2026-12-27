---
summary: SETBYLAYER가 ByLayer로 재설정하는 특성을 설정합니다.
type: 정수(비트 코드)
saved: 저장 안 함
default: 255(모두)
related: SETBYLAYER
---

## 값
| 값 | 의미 |
|---|---|
| 1 | 색상 |
| 2 | 선종류 |
| 4 | 선가중치 |
| 8 | 재질 |
| 16 | 플롯 스타일 |
| 32 | ByBlock 값도 ByLayer로 변경 |
| 64 | 블록 안의 객체도 변경 |
| 128 | 투명도 |

값은 더해서 사용합니다. 허용 범위: 0~255.

## 참고
- [`SETBYLAYER`](../commands/SETBYLAYER.md)의 Settings(설정) 옵션은 특성 비트를 켜거나 끄며, 두 개의 예/아니요 질문은 비트 32와 64를 설정합니다.
- 프로그램을 다시 시작하면 값이 255로 재설정됩니다.
