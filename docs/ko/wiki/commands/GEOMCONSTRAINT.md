---
summary: 적용할 기하학적 구속조건을 물은 다음 해당 구속조건 명령을 실행합니다.
related: GCHORIZONTAL, GCVERTICAL, GCPARALLEL, GCPERPENDICULAR, GCTANGENT, GCCOINCIDENT, GCFIX
---

## 사용법
1. 구속조건 유형 입력: 옵션 중 하나를 입력하거나, Enter 키를 눌러 꺾쇠괄호 안에 표시된 유형을 반복합니다.
2. 선택한 구속조건의 프롬프트를 따릅니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Horizontal**(수평) (`H`) | [`GCHORIZONTAL`](GCHORIZONTAL.md)을 실행합니다. |
| **Vertical**(수직) (`V`) | [`GCVERTICAL`](GCVERTICAL.md)을 실행합니다. |
| **Perpendicular**(직교) (`P`) | [`GCPERPENDICULAR`](GCPERPENDICULAR.md)를 실행합니다. |
| **Parallel**(평행) (`PA`) | [`GCPARALLEL`](GCPARALLEL.md)을 실행합니다. |
| **Tangent**(접선) (`T`) | [`GCTANGENT`](GCTANGENT.md)를 실행합니다. |
| **Smooth**(부드럽게) (`SM`) | [`GCSMOOTH`](GCSMOOTH.md)를 실행합니다. |
| **Coincident**(일치) (`C`) | [`GCCOINCIDENT`](GCCOINCIDENT.md)를 실행합니다. |
| **Concentric**(동심) (`CON`) | [`GCCONCENTRIC`](GCCONCENTRIC.md)을 실행합니다. |
| **Collinear**(동일선상) (`COL`) | [`GCCOLLINEAR`](GCCOLLINEAR.md)를 실행합니다. |
| **Symmetric**(대칭) (`SY`) | [`GCSYMMETRIC`](GCSYMMETRIC.md)을 실행합니다. |
| **Equal**(같음) (`E`) | [`GCEQUAL`](GCEQUAL.md)을 실행합니다. |
| **Fix**(고정) (`F`) | [`GCFIX`](GCFIX.md)를 실행합니다. |

## 참고
- 기본 유형은 마지막으로 사용한 기하학적 구속조건입니다. 여기에서 선택했든 직접 실행했든 마찬가지입니다. 처음에는 Coincident(일치)입니다.
- 시작하기 전에 선택한 객체는 선택된 상태로 유지되므로 선택한 구속조건에서 사용할 수 있습니다.
