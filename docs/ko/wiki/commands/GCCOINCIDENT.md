---
summary: 두 점을 함께 있게 하거나 점을 곡선 위에 있게 하는 일치 구속조건을 적용합니다.
related: CCONSTRAINT, GEOMCONSTRAINT, AUTOCONSTRAIN, DELCONSTRAINT
ribbon: 파라메트릭(Parametric) 탭 › 기하 구속(Geometric) 패널
---

## 사용법
1. `GCCOINCIDENT`를 입력합니다.
2. `Select first point or [Object/Autoconstrain] <Object>:`에서 끝점 같은 구속조건 점을 클릭하거나 곡선을 클릭합니다.
3. 점을 클릭했으면 `Select second point or object:`에서 다른 점을 클릭하거나, 첫 번째 점이 놓일 곡선을 클릭합니다.
4. 구속조건이 적용됩니다.

곡선부터 시작하면(또는 `O`를 입력하고 곡선을 선택하면) 명령이 `Select point or [Multiple]:`로 그 곡선 위에 놓을 점을 묻습니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Object**(객체) (`O`) | 먼저 곡선을 선택한 다음 그 위에 있어야 하는 점을 선택합니다. |
| **Multiple**(다중) (`M`) | 곡선을 선택한 뒤: 곡선 위에 점을 여러 개 놓습니다. 끝났으면 Enter 키를 누릅니다. |
| **Autoconstrain**(자동 구속) (`A`) | 객체를 선택하고 Enter 키를 누릅니다. 점이 이미 만나 있는 모든 곳에 일치 구속조건이 추가됩니다. |

## 참고
- 사용할 수 있는 곡선: 선, 폴리라인, 원, 호, 타원, 스플라인.
- [`CCONSTRAINT`](CCONSTRAINT.md)와 같습니다.
