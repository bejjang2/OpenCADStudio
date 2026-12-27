---
summary: 현재 도면의 INSUNITS가 0일 때, 삽입한 내용의 축척에 사용할 현재 도면의 단위를 설정합니다.
type: 정수(0~24)
saved: 프로그램 설정
default: 0
related: INSUNITS, INSUNITSDEFSOURCE, INSERT, UNITS
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 단위 없음: 단위가 없는 쪽은 변환되지 않으므로 축척이 조정되지 않습니다. |
| 1~24 | [`INSUNITS`](INSUNITS.md)의 단위입니다: 1 인치, 2 피트, 4 밀리미터, 6 미터 등. |

## 참고
- 이 값은 현재 도면의 [`INSUNITS`](INSUNITS.md)가 0(단위 없음)일 때 현재 도면에 사용됩니다. 이때 삽입된 참조의 축척은 자체 단위가 있는 내용과 마찬가지로 두 단위의 비율입니다.
- 기본값은 0이므로 단위 없는 블록은 크기를 유지합니다. 기준 응용프로그램(Reference Application)의 기본 동작처럼 축척을 조정하려면 1(인치)로 설정합니다.
- 같은 단위가 [`IMPORT`](../commands/IMPORT.md)로 이런 도면에 읽어 들이는 모델의 축척도 조정하며, [`PDFATTACH`](../commands/PDFATTACH.md), `DWFATTACH`, `DGNATTACH`의 **Unit**(단위) 옵션에서 첫 번째 선택 항목이 됩니다.
- **Options**(옵션) › **User Preferences**(사용자 기본 설정) › **Insertion scale**(삽입 축척) › **Target drawing units**(대상 도면 단위)에서 설정합니다.
