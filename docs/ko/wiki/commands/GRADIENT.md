---
summary: 둘러싸인 영역이나 선택한 닫힌 객체를 한 가지 색상 또는 두 가지 색상의 그라데이션으로 채웁니다.
related: HATCH, HATCHEDIT, BOUNDARY, HATCHTOBACK
ribbon: 그리기(Draw) 탭 › 그리기(Draw) 패널
---

## 사용법
`GRADIENT`는 [`HATCH`](HATCH.md)와 같은 방식으로 작동하며, 처음부터 그라데이션 채우기가 선택되어 있습니다.

1. Pick internal point or [Select objects/Draw/Undo/seTtings]: 채울 영역마다 안쪽을 클릭합니다.
2. 영역을 더 지정하거나 옵션을 입력합니다.
3. Enter 키를 눌러 수락하고 채우기를 작성합니다.

## 옵션
옵션은 [`HATCH`](HATCH.md)와 같습니다: **Select objects**(객체 선택) (`S`), **picK internal point**(내부 점 지정) (`K`), **Draw**(그리기) (`D`), **Undo**(실행 취소) (`U`), **seTtings**(설정) (`T`).

## 참고
- 설정 패널에서 그라데이션 모양, **Color 1**(색상 1)과 **Color 2**(색상 2), 각도, 그 밖의 채우기 설정을 선택합니다.
- [`HATCH`](HATCH.md)와 달리 시작하기 전에 선택한 객체는 사용하지 않으며, 선택한 해치를 복사하지도 않습니다.
- 경계는 표준 좌표계(WCS)의 XY 평면에서 찾습니다.
