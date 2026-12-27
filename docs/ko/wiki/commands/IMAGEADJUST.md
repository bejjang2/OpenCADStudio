---
summary: 미리보기가 있는 창에서 선택한 래스터 이미지의 밝기, 대비, 페이드를 설정합니다.
related: IMAGEATTACH, IMAGECLIP, ADJUST, TRANSPARENCY
---

## 사용법
1. 이미지를 먼저 선택하거나, 명령을 실행하고 `Select image(s):`에서 선택합니다. 래스터 이미지만 선택할 수 있습니다.
2. **Image Adjust**(이미지 조정) 창이 열리고 첫 번째 이미지의 **Before**(이전)과 **After**(이후) 미리보기가 표시됩니다.
3. **Brightness**(밝기), **Contrast**(대비), **Fade**(페이드)를 설정합니다. 막대를 클릭하거나 끌고, − / +로 한 단계씩 조정하거나, 0부터 100까지의 정수를 입력합니다.
4. **Restore defaults**(기본값 복원)은 세 값을 재설정합니다.
5. **Apply**(적용)을 클릭합니다. 값이 선택한 모든 이미지에 적용되며, 실행 취소 단계는 하나입니다.

## 명령행 형식
`-IMAGEADJUST`는 명령행에서 값을 물으며 스크립트에 적합합니다.

1. `Select image(s):`
2. `Enter image option [Contrast/Fade/Brightness] <Brightness>:`
3. 0부터 100까지의 값을 입력합니다. 기본값은 첫 번째 이미지의 현재 값입니다.

| 옵션 | 기능 |
|---|---|
| **Contrast**(대비) (`C`) | 대비를 설정합니다. |
| **Fade**(페이드) (`F`) | 페이드를 설정합니다. |
| **Brightness**(밝기) (`B`) | 밝기를 설정합니다. |

## 참고
- 잠긴 레이어의 이미지는 변경되지 않습니다.
