---
summary: 래스터 이미지를 직사각형 또는 다각형 경계로 자르거나, 자르기를 켜거나 끄거나 제거합니다.
related: IMAGEATTACH, IMAGEADJUST, CLIP, XCLIP, PDFCLIP
---

## 사용법
1. `Select image to clip:`에서 래스터 이미지를 선택합니다.
2. `Enter image clipping option [ON/OFF/Delete/New boundary] <New>:`에서 옵션을 선택하거나, Enter 키를 눌러 새 경계를 사용합니다.
3. 이미지가 이미 잘려 있으면 `Delete old boundary? [No/Yes] <Yes>:`에 답합니다. **No**(아니요)를 선택하면 이전 경계를 유지하고 명령이 끝납니다.
4. 명령행에 자르기 모드(바깥쪽 또는 안쪽)가 표시된 다음 `[Select polyline/Polygonal/Rectangular/Outline/Invert clip] <Rectangular>:`를 묻습니다.
5. 경계를 그립니다:
   - **Rectangular**(직사각형): 첫 번째 구석과 반대쪽 구석을 지정합니다.
   - **Polygonal**(다각형): 점을 지정합니다. 세 점을 지정한 뒤 `C`를 입력하거나 Enter 키를 눌러 닫습니다. `U`는 마지막 점을 제거합니다.
   - **Select polyline**(폴리라인 선택): 정점이 세 개 이상인 폴리라인을 선택합니다.
   - **Outline**(윤곽선): 사진의 가장자리를 찾아 바로 자르며, 사진 둘레에 칠해진 흰색이나 검은색을 제외합니다. 사진 안의 흰 지붕과 검은 그림자는 그대로 남고, 사진의 5% 이상인 빈틈만 함께 잘라 냅니다. 이미지 탭의 **Clip to Photo**(사진에 맞게 자르기)는 선택한 모든 이미지에 같은 작업을 합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **ON** (`ON`) | 기존 자르기 경계를 켭니다. |
| **OFF** (`OFF`) | 자르기를 끕니다. 경계는 유지됩니다. |
| **Delete**(삭제) (`D`) | 경계를 제거합니다. 이미지 전체가 다시 표시됩니다. |
| **New boundary**(새 경계) (`N`) | 새 경계를 그립니다. |
| **Invert clip**(자르기 반전) (`I`) | 경계의 바깥쪽을 숨길지 안쪽을 숨길지 전환합니다. |
| **Close**(닫기) (`C`) | 다각형 경계를 닫습니다. |
| **Undo**(실행 취소) (`U`) | 다각형의 마지막 점을 제거합니다. |

## 참고
- 이미지가 아닌 객체를 선택하면 이미지를 다시 묻습니다.
- [`CLIP`](CLIP.md)에서 이미지를 선택해도 이미지를 자를 수 있습니다.
