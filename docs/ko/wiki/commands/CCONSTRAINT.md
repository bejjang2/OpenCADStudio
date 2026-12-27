---
summary: 두 점을 함께 있게 하거나 점을 곡선 위에 있게 하는 일치 구속조건을 추가합니다.
related: GEOMCONSTRAINT, AUTOCONSTRAIN, DELCONSTRAINT, GCCOINCIDENT
ribbon: 파라메트릭(Parametric) 탭 › 기하 구속(Geometric) 패널
---

## 사용법
1. `CCONSTRAINT`를 실행합니다.
2. "Select first point or [Object/Autoconstrain] <Object>:"에서 객체의 구속조건 점(끝점 등)을 선택하거나 곡선을 선택합니다.
3. 점을 선택했으면 두 번째 점 또는 객체를 선택합니다. 첫 번째 점이 여기에 구속됩니다.
4. 곡선을 선택했으면 그 곡선 위에 있어야 하는 점을 선택합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Object**(객체) (`O`) | 먼저 곡선을 선택한 다음 그 위에 있어야 하는 점(하나 또는 여러 개)을 선택합니다. 첫 번째 프롬프트에서 Enter 키를 눌러도 같습니다. |
| **Autoconstrain**(자동 구속) (`A`) | 여러 객체를 선택하고 Enter 키를 누릅니다. 점이 이미 만나 있는 모든 곳에 일치 구속조건이 추가됩니다. |
| **Multiple**(다중) (`M`) | 곡선을 선택한 뒤: 곡선 위에 놓을 점을 계속 선택합니다. 끝났으면 Enter 키를 누릅니다. |
| **Point**(점) (`P`) | 곡선을 선택한 뒤: 점을 하나만 선택합니다(기본값). |

## 참고
- 점을 놓을 수 있는 곡선은 선, 폴리라인, 원, 호, 타원, 스플라인입니다.
- [`GCCOINCIDENT`](GCCOINCIDENT.md)는 같은 명령을 실행합니다.
