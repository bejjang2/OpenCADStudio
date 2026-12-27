---
summary: 복사한 객체를 새 블록 하나로 붙여넣고, 지정한 점에 그 블록 참조를 배치합니다.
related: PASTECLIP, PASTEORIG, COPYCLIP, BLOCK, INSERT, EXPLODE
ribbon: 그리기(Draw) 탭 › 클립보드(Clipboard) 패널
---

## 사용법
1. [`COPYCLIP`](COPYCLIP.md), [`CUTCLIP`](CUTCLIP.md), [`COPYBASE`](COPYBASE.md) 또는 [`CUTBASE`](CUTBASE.md)로 객체를 복사하거나 잘라냅니다.
2. `PASTEBLOCK`을 시작합니다. 복사한 객체로 새 블록 정의가 만들어집니다.
3. 블록의 삽입점을 지정하거나 옵션을 입력합니다. 미리보기가 커서를 따라갑니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Scale**(축척) (`S`) | 배치하기 전에 블록 참조의 축척을 설정합니다. |
| **Rotate**(회전) (`R`) | 배치하기 전에 블록 참조의 회전을 설정합니다. |

## 참고
- 블록에는 `Block1`, `Block2` 등의 형식으로 사용하지 않는 다음 이름이 지정됩니다. 필요하면 [`RENAME`](RENAME.md)으로 이름을 바꿉니다.
- 블록의 기준점은 복사한 객체의 기준점(객체의 왼쪽 아래 구석 또는 `COPYBASE`나 `CUTBASE`로 지정한 점)입니다.
- 복사한 객체가 사용하는 블록, 다중지시선 스타일, 자르기(clip) 설정도 함께 가져오므로 내포된 블록의 내용이 유지됩니다.
- 클립보드가 비어 있으면 오류가 표시되고 아무것도 변경되지 않습니다.
