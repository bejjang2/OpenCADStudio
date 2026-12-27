---
summary: 선택한 PDF, DWF, DGN 언더레이의 페이드, 대비, 가시성, 단색, 자르기(clip)를 변경합니다.
related: PDFATTACH, DWFATTACH, DGNATTACH, ADJUST, PDFADJUST, CLIP
---

## 사용법
1. 언더레이를 선택하고 Enter 키를 누릅니다. 명령을 시작하기 전에 선택할 수도 있습니다.
2. `UNDERLAY [Fade / Contrast / On / Off / Mono / Clip]:`에서 옵션을 입력합니다.
3. 옵션에 프롬프트가 있으면 답합니다.

명령행에 업데이트된 언더레이 수가 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Fade**(페이드) (`FADE`) | 0~100 사이의 페이드 값을 입력합니다. 값이 클수록 언더레이가 옅어집니다. |
| **Contrast**(대비) (`CONTRAST`) | 0~100 사이의 대비 값을 입력합니다. |
| **On**(켜기) (`ON`) | 언더레이를 표시합니다. |
| **Off**(끄기) (`OFF`) | 언더레이를 숨깁니다. |
| **Mono**(단색) (`MONO`) | 언더레이를 한 가지 색상으로 표시하려면 `On`, 원래 색상으로 표시하려면 `Off`를 입력합니다. |
| **Clip**(자르기) (`CLIP`) | 자르기를 켜려면 `On`, 자르기 경계를 제거하려면 `Off`를 입력합니다. |

## 참고
- `UNDERLAY FADE 50`처럼 옵션과 값을 한 줄에 입력할 수 있어 스크립트에 적합합니다.
- 선택 항목의 다른 객체와 잠긴 레이어의 언더레이는 변경되지 않습니다.
- 아무것도 선택하지 않고 `UNDERLAY <option>`을 입력하면 `select underlay entities first`가 표시됩니다.
- 변경은 실행 취소할 수 있습니다.
