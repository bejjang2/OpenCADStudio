---
summary: 화살촉이 있는 지시선을 그리고, 끝에 선택적으로 문자 주석을 넣습니다.
related: QLEADER, MLEADER, MTEXT, DIMSTYLE
ribbon: 그리기(Draw) 탭 › 주석(Annotation) 패널
---

## 사용법
1. `Specify leader start point:`에서 화살표가 가리킬 점을 지정합니다.
2. `Specify next point:`에서 지시선의 다음 점을 지정합니다.
3. 점을 더 지정하거나 옵션을 입력합니다. 주석으로 넘어가려면 Enter 키를 누릅니다.
4. `Enter first line of annotation text or <options>:`에서 문자 한 줄을 입력하고 Enter 키를 누릅니다. 줄을 더 입력한 다음, 빈 줄에서 Enter 키를 눌러 끝냅니다.
5. 또는 첫 번째 문자 줄에서 Enter 키를 누르면 주석 옵션이 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Annotation**(주석) (`A`) | 주석 문자로 넘어갑니다. Enter 키를 누르는 것과 같습니다. |
| **Format**(형식) (`F`) | 지시선 형식을 묻습니다. 아래를 참고하십시오. |
| **Undo**(실행 취소) (`U`) | 마지막 점을 제거합니다. |

**Format**은 `Enter leader formatting option [Spline/Straight/Arrow/None] <exit>:`에서 다음 선택 항목을 제공합니다. 점 지정으로 돌아가려면 Enter 키를 누릅니다.

| 옵션 | 기능 |
|---|---|
| **Spline**(스플라인) (`S`) | 지시선을 부드러운 곡선으로 그립니다. |
| **Straight**(직선) (`ST`) | 지시선을 직선 세그먼트로 그립니다. |
| **Arrow**(화살표) (`A`) | 시작점에 화살촉을 그립니다. |
| **None**(없음) (`N`) | 화살촉을 그리지 않습니다. |

`Enter an annotation option [None/Mtext]:`에서 다음을 선택할 수 있습니다:

| 옵션 | 기능 |
|---|---|
| **None**(없음) (`N`) | 문자 없이 지시선을 끝냅니다. |
| **Mtext**(여러 줄 문자) (`M`) | 지시선 끝에 빈 여러 줄 문자를 배치하고, 내용을 입력할 수 있도록 문자 편집기를 엽니다. |

## 참고
- 화살표 크기, 문자 스타일, 문자 높이는 현재 치수 스타일을 따릅니다.
- 문자는 지시선에 연결되어 있으므로 편집할 때 함께 유지됩니다.
- **Mtext** 옵션에서는 `UNDO` 한 번으로 지시선과 편집기에서 입력한 문자가 함께 제거됩니다.
- 다중지시선을 그리려면 [`MLEADER`](MLEADER.md)를 사용합니다.
