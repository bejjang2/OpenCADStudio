---
summary: 윈도우 선택 영역(왼쪽에서 오른쪽으로 끌기)의 채우기 색상을 설정합니다.
type: 정수
saved: 프로그램 설정
default: 0(테마 색상)
related: WINDOWSAREACOLOR, CROSSINGAREACOLOR, SELECTIONAREA, SELECTIONAREAOPACITY
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 현재 테마의 강조색 |
| 1-255 | 해당 색상 번호 |

## 참고
- [`WINDOWSAREACOLOR`](WINDOWSAREACOLOR.md)는 이름만 다른 같은 설정입니다.
- [`OPTIONS`](../commands/OPTIONS.md) 창의 "Window selection color"(윈도우 선택 색상) 설정으로도 설정됩니다.
- 영역은 [`SELECTIONAREA`](SELECTIONAREA.md)가 1인 동안에만 채워집니다.
