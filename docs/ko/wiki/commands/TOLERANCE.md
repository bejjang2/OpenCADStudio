---
summary: 기하학적 공차 대화상자를 열고 형상 제어 프레임을 도면에 배치합니다.
related: DIMSTYLE, LEADER, QLEADER, MLEADER
ribbon: 주석(Annotate) 탭 › 치수(Dimensions) 패널 (확장 영역)
---

## 사용법
1. 기하학적 공차 대화상자를 작성합니다.
2. **OK**(확인)을 클릭합니다.
3. `Enter tolerance location:`에서 프레임을 놓을 점을 지정합니다. 프레임의 미리보기가 커서를 따라다닙니다.

위치 프롬프트에서 Enter 키 또는 Esc 키를 누르면 프레임을 배치하지 않고 취소합니다.

## 대화상자
| 필드 | 기능 |
|---|---|
| **Geometric characteristic**(기하학적 특성) | 첫 번째 칸의 기호입니다: None(없음), Straightness(진직도), Flatness(평면도), Circularity(진원도), Cylindricity(원통도), Profile of a surface(면의 윤곽도), Profile of a line(선의 윤곽도), Position(위치도), Concentricity(동심도), Symmetry(대칭도), Parallelism(평행도), Perpendicularity(직각도), Angularity(경사도), Circular runout(원주 흔들림), Total runout(온 흔들림). |
| **Tolerance 1 / Tolerance 2**(공차 1 / 공차 2) | **Diameter**(지름) 확인란, 공차 값, 재료 조건(None(없음), Maximum material condition(최대 실체 조건), Least material condition(최소 실체 조건), Regardless of feature size(형체 크기 무관))입니다. |
| **Datum 1 / Datum 2 / Datum 3**(데이텀 1 / 데이텀 2 / 데이텀 3) | 데이텀 문자와 그 재료 조건입니다. |
| **Projected height**(돌출 높이) | 돌출 공차역 값입니다. **Projected tolerance zone**(돌출 공차역) 확인란을 켜면 기호가 추가됩니다. |
| **Datum identifier**(데이텀 식별자) | 프레임 아래에 표시되는 데이텀 식별자입니다. |

## 참고
- 필드 중 하나라도 값이 있어야 **OK**(확인)을 사용할 수 있습니다.
- 프레임은 현재 레이어와 그 밖의 현재 객체 특성을 사용하며 현재 작업 평면에 배치됩니다.
- 기존 프레임을 편집하면 **Apply**(적용) 버튼이 추가된 같은 대화상자가 열립니다. 잠긴 레이어의 프레임은 편집할 수 없습니다.
