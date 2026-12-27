---
summary: 블록 참조와 외부 참조를 경계에 맞춰 자르거나, 기존 자르기를 변경 또는 제거합니다.
related: CLIP, XATTACH, XREF, VPCLIP
---

## 사용법
1. `Select objects:`에서 블록 참조를 선택하고 Enter 키를 누릅니다. 다른 객체는 제외됩니다. 명령을 시작하기 전에 블록 참조를 선택했으면 이 단계는 건너뜁니다.
2. `Enter clipping option [ON/OFF/Clipdepth/Delete/generate Polyline/New boundary] <New>:`에서 Enter 키를 눌러 새 경계를 만들거나 옵션을 입력합니다.
3. 이미 잘린 참조에 새 경계를 만들 때는 `Delete old boundary(s)? [Yes/No] <Yes>:`에 답합니다. **No**(아니요)를 선택하면 명령이 끝납니다.
4. 명령행에 모드가 표시됩니다(`Outside mode - Objects outside boundary will be hidden.`). `[Select polyline/Polygonal/Rectangular/Invert clip] <Rectangular>:`에서 경계를 지정하는 방법을 선택합니다.
5. 직사각형은 두 구석을 지정하고, 다각형은 점들을 지정한 뒤 Enter 키를 누르며, 폴리라인은 닫힌 폴리라인을 선택합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **New boundary**(새 경계) (`N`) | 새 자르기 경계를 그립니다. |
| **ON** / **OFF** | 기존 자르기를 제거하지 않고 켜거나 끕니다. |
| **Clipdepth**(자르기 깊이) (`C`) | 앞쪽과 뒤쪽 자르기 평면을 설정합니다. `Specify front clip point or [Distance/Remove]:`와 이어지는 뒤쪽 프롬프트에서 점을 지정하거나(경계에서 그 점까지의 높이가 사용됩니다), **Distance**(거리) (`D`)를 입력하여 경계에서의 거리를 입력하거나, **Remove**(제거) (`R`)를 입력하여 해당 평면을 해제합니다. |
| **Delete**(삭제) (`D`) | 자르기 경계를 제거합니다. |
| **generate Polyline**(폴리라인 생성) (`P`) | 기존 자르기 경계를 따라 폴리라인을 그립니다. |
| **Rectangular**(직사각형) (`R`) | 두 구석으로 경계를 지정합니다. |
| **Polygonal**(다각형) (`P`) | 세 개 이상의 점으로 경계를 지정합니다. **Undo**(실행 취소) (`U`)는 마지막 점을 제거합니다. |
| **Select polyline**(폴리라인 선택) (`S`) | 정점이 세 개 이상인 닫힌 폴리라인을 사용합니다. |
| **Invert clip**(자르기 반전) (`I`) | 경계 바깥쪽을 숨기는 방식과 안쪽을 숨기는 방식을 전환합니다. |

## 참고
- **ON**, **OFF**, **Clipdepth**(자르기 깊이), **Delete**(삭제), **generate Polyline**(폴리라인 생성)은 이미 자르기가 있는 참조에만 사용할 수 있습니다. 자르기가 없으면 `No clip boundary found.`가 표시됩니다.
- 뒤쪽 평면보다 뒤에 있는 앞쪽 평면은 적용되지 않습니다.
- 리본의 **Clip**(자르기) 도구는 [`CLIP`](CLIP.md)을 실행하며, 블록 참조를 선택하면 `XCLIP`으로 넘깁니다.
- [`XCLIPFRAME`](../sysvars/XCLIPFRAME.md)은 자르기 경계의 표시 여부를 제어합니다.
- 자르기 깊이에는 단위 이름과 산술식을 쓸 수 있습니다(`50cm`). [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
