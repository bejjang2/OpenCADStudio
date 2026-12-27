---
summary: 블록이나 외부 참조를 내부 편집하는 중인지 알려 줍니다.
type: 켜짐/꺼짐(0/1), 읽기 전용
saved: 저장 안 함
default: 0(아니요)
related: REFEDIT, BLOCKEDITOR
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 활성 상태인 내부 편집이 없습니다 |
| 1 | REFEDIT로 시작한 내부 편집이 활성 상태입니다 |

## 참고
- [`REFEDIT`](../commands/REFEDIT.md)로 내부 편집을 시작합니다.
