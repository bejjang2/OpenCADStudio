---
summary: 명령행에 표시되는 모든 내용을 로그 파일에도 쓸지 여부를 제어합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 0(꺼짐)
related: LOGFILEON, LOGFILEOFF, LOGFILEPATH
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 로그 파일을 쓰지 않습니다. |
| 1 | 명령행의 모든 줄을 텍스트 파일에 쓰며, 파일이 시작된 뒤 지난 시간(초)을 함께 기록합니다. |

## 참고
- [`LOGFILEON`](../commands/LOGFILEON.md)은 이 값을 1로, [`LOGFILEOFF`](../commands/LOGFILEOFF.md)는 0으로 설정합니다.
- 로그를 켠 뒤 첫 번째 줄을 쓸 때 파일이 만들어집니다. 파일의 경로는 명령행에 표시됩니다.
- 파일은 [`LOGFILEPATH`](LOGFILEPATH.md)에 설정된 폴더에 저장됩니다.
- 웹 버전에서는 사용할 수 없습니다.
