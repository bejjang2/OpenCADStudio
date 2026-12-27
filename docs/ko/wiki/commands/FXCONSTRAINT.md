---
summary: 점 또는 객체 전체를 현재 위치에 고정하는 고정 구속조건을 적용합니다.
related: GCFIX, GEOMCONSTRAINT, DELCONSTRAINT, AUTOCONSTRAIN
ribbon: 파라메트릭(Parametric) 탭 › 기하 구속(Geometric) 패널
---

## 사용법
1. `FXCONSTRAINT`를 입력합니다.
2. `Select point or [Object] <Object>:`에서 끝점, 중간점, 중심 같은 구속조건 점을 클릭합니다.
3. 점이 제자리에 고정됩니다.

객체 전체를 고정하려면 `O`를 입력하거나 Enter 키를 누른 다음, `Select object:`에서 객체를 클릭합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Object**(객체) (`O`) | 점 하나 대신 선, 폴리라인 세그먼트, 원, 호, 타원 또는 스플라인 전체를 고정합니다. |

## 참고
- 명령을 시작할 때 선, 원, 호, 타원, 스플라인 또는 세그먼트가 하나인 폴리라인이 정확히 하나 선택되어 있으면 바로 고정됩니다.
- 구속조건 점이 없는 곳을 클릭하면 `No valid constraint point found.`가 표시되고 다시 묻습니다.
- [`GCFIX`](GCFIX.md)와 같습니다.
