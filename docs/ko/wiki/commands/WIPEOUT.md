---
summary: 뒤에 있는 객체를 배경색으로 가리는 다각형인 가리기(WIPEOUT) 객체를 만듭니다.
related: TEXTMASK, DRAWORDER, REVCLOUD
ribbon: 주석(Annotate) 탭 › 마크업(Markup) 패널
---

## 사용법
1. `WIPEOUT  Specify first point or [Frames/Polyline] <Polyline>:`에서 경계의 첫 번째 점을 지정합니다.
2. 다음 점들을 지정합니다. 세 번째 점부터는 `C`를 입력하거나, Enter 키를 누르거나, 첫 번째 점을 다시 클릭하여 가리기를 닫을 수 있습니다.

기존 폴리라인을 사용하려면 첫 번째 프롬프트에서 Enter 키를 누릅니다(또는 `P`를 입력합니다).
1. `WIPEOUT  Select a closed polyline:`에서 폴리라인을 선택합니다.
2. `WIPEOUT  Erase polyline? [Yes/No] <No>:`에서 폴리라인을 지울지 선택합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Polyline**(폴리라인) (`P`) | 닫힌 폴리라인으로 가리기를 만듭니다. |
| **Frames**(프레임) (`F`) | `Enter mode [ON/OFF/Display but not plot]`을 묻습니다. **ON**은 모든 가리기의 프레임을 표시하고 플롯하며, **OFF**는 프레임을 숨기고, **Display but not plot**(표시하지만 플롯 안 함) (`D`)은 화면에만 표시합니다. Enter 키를 누르면 현재 모드를 유지합니다. |
| **Close**(닫기) (`C`) | 경계를 닫습니다(점 세 개 이상). |
| **Undo**(실행 취소) (`U`) | 마지막으로 지정한 점을 차례로 취소합니다. |

## 참고
- 폴리라인은 닫혀 있고 직선 세그먼트로만 이루어져야 합니다. 폭이 있는 폴리라인은 사용할 수 없습니다.
- 프레임 모드는 도면의 모든 가리기에 적용되며, [`WIPEOUTFRAME`](../sysvars/WIPEOUTFRAME.md) 설정과 같습니다.
- `WIPEOUT RECTANGULAR`(또는 `WIPEOUT R`)는 두 구석점을 물어 직사각형 가리기를 만들고, `WIPEOUT POLYLINE`은 폴리라인 프롬프트로 바로 넘어갑니다.
