---
summary: 부착된 도면 참조가 디스크에서 변경되었을 때 알릴지 설정합니다.
type: 정수
saved: 프로그램 설정
default: 2(변경된 참조 알림)
related: XNOTIFYTIME, XREF, XATTACH
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 변경된 참조를 알리지 않습니다. |
| 1 | 로드한 뒤 파일이 변경된 참조를 명령행에 알립니다. |
| 2 | 1과 같습니다. |

## 참고
- 확인은 [`XNOTIFYTIME`](XNOTIFYTIME.md)분마다 실행됩니다. 각 변경을 한 번씩만 알리며, [`XREF`](../commands/XREF.md)에서 참조를 다시 로드하는 방법도 함께 표시합니다.
