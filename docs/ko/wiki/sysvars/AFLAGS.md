---
summary: 새 속성 정의를 시작할 때 적용되는 모드를 설정합니다.
type: 정수(비트 코드)
saved: 저장 안 함
default: 16(위치 잠금)
related: ATTDEF, ATTDISP, ATTMODE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 모드 없음 |
| 1 | Invisible(숨김) |
| 2 | Constant(상수) |
| 4 | Verify(검증) |
| 8 | Preset(사전 설정) |
| 16 | Lock position(위치 잠금) |
| 32 | Multiple lines(여러 줄) |

비트 값을 더해 사용합니다. 예를 들어 17은 Invisible(숨김)과 Lock position(위치 잠금)을 뜻합니다. 허용 범위는 0~63입니다.

## 참고
- [`ATTDEF`](../commands/ATTDEF.md) 대화상자와 명령행 형식은 이 모드로 시작합니다.
- [`ATTDEF`](../commands/ATTDEF.md)에서 사용한 모드는 Multiple lines(여러 줄)을 제외하고 다음 정의에도 유지됩니다.
- 값은 현재 세션 동안만 유지됩니다. 프로그램을 시작하면 16으로 돌아갑니다.
