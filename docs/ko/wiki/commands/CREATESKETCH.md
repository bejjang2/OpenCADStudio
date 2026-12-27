---
summary: 평면에서 스케치를 엽니다. 스케치를 마칠 때까지 그 평면을 UCS로 설정하고, 뷰를 평면의 정면으로 돌리고, 스냅을 켭니다.
related: FINISHSKETCH, EXTRUDE, UCS, PLAN, BROWSER
---

## 사용법
1. 현재 UCS에 스케치하려면 `CREATESKETCH`를 입력합니다. 원점 평면에 스케치하려면 `CREATESKETCH XY`, `CREATESKETCH XZ` 또는 `CREATESKETCH YZ`를 입력합니다.
2. 뷰가 평면을 정면으로 보도록 회전하고, 스케치가 열렸다는 메시지(Sketch1, Sketch2, ...)가 명령행에 표시됩니다.
3. 일반 그리기 명령으로 프로파일을 그립니다.
4. [`FINISHSKETCH`](FINISHSKETCH.md)를 실행하여 스케치를 닫습니다.

## 참고
- 스케치는 별도의 객체가 아니라 모드입니다. 그린 내용은 일반 모델 공간 형상입니다.
- 스케치를 마치면 이전 UCS와 스냅 설정이 복원되고, 그린 객체는 이전 선택(Previous)이 됩니다. 그러면 [`EXTRUDE`](EXTRUDE.md)의 Previous(이전) 옵션으로 그 객체를 사용할 수 있습니다.
- 스케치는 한 번에 하나만 열 수 있습니다.
- 명령 이름 뒤에 다른 단어를 입력하면 사용 방법이 표시되고 아무 작업도 하지 않습니다.
