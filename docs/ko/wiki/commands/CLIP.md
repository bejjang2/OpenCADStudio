---
summary: 블록 참조, 언더레이, 래스터 이미지 또는 배치 뷰포트를 경계에 맞게 자릅니다.
related: XCLIP, IMAGECLIP, PDFCLIP, DWFCLIP, DGNCLIP, VPCLIP
ribbon: 삽입(Insert) 탭 › 참조(Reference) 패널
---

## 사용법
1. `CLIP`을 실행합니다.
2. "Select Object to clip:"에서 객체를 선택합니다.
3. 해당 객체에 맞는 자르기(clip) 명령의 프롬프트를 따라 계속합니다.

## 참고
- 블록 참조나 외부 참조이면 `CLIP`은 [`XCLIP`](XCLIP.md)으로 이어집니다.
- PDF, DWF 또는 DGN 언더레이이면 언더레이 자르기([`PDFCLIP`](PDFCLIP.md), [`DWFCLIP`](DWFCLIP.md), [`DGNCLIP`](DGNCLIP.md))로 이어집니다.
- 래스터 이미지이면 [`IMAGECLIP`](IMAGECLIP.md)으로 이어집니다.
- 배치 뷰포트이면 [`VPCLIP`](VPCLIP.md)으로 이어집니다. 배치 자체의 용지 뷰포트는 자를 수 없습니다.
- 다른 객체를 선택하면 "*Invalid selection*"이 표시됩니다. 명령을 끝내려면 선택하기 전에 Enter 키를 누릅니다.
