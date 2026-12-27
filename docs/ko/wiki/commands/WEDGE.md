---
summary: 직사각형 밑면과 높이로 솔리드 쐐기를 만듭니다.
related: BOX, CYLINDER, CONE, PYRAMID, SPHERE, TORUS
ribbon: 모델(Model) 탭 › 작성(Create) 패널 (상자(Box) 드롭다운 › 쐐기(Wedge))
---

## 사용법
1. `WEDGE  Specify first corner or [Center]:`에서 밑면의 첫 번째 구석점을 지정합니다.
2. `WEDGE  Specify other corner or [Cube/Length]:`에서 반대 구석점을 지정합니다.
3. `WEDGE  Specify height or [2Point] <...>:`에서 높이를 지정하거나, Enter 키를 눌러 표시된 값을 사용합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Center**(중심) (`C`) | 밑면의 중심부터 시작합니다. `Specify center point:` 다음에 다른 구석점을 지정합니다. |
| **Cube**(정육면체) (`C`) | `Specify cube length:`를 묻고 그 값을 길이, 폭, 높이에 사용합니다. |
| **Length**(길이) (`L`) | 두 번째 구석점 대신 `Specify length:`와 `Specify width:`를 묻습니다. |
| **2Point**(2점) (`2P`) | 지정한 두 점 사이의 거리를 높이로 설정합니다. |

## 참고
- 경사진 면은 밑면의 길이 방향을 따라 낮아집니다. 첫 번째 구석점 쪽에서 전체 높이이고 먼 쪽 끝에서 0이 됩니다.
- 기본 높이는 세션에서 마지막으로 만든 쐐기의 높이입니다.
- 쐐기 미리보기가 커서를 따라 움직입니다.
- 꺾쇠괄호 안의 기본 높이는 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다. 십진 도면에서 `<18.0000>`으로 표시되는 값이 건축 도면에서는 `<1'-6">`으로 표시됩니다.
