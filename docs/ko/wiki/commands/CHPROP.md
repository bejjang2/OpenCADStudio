---
summary: 명령행에서 선택한 객체의 레이어, 색상, 선종류, 선종류 축척, 선가중치 또는 투명도를 변경합니다.
related: PROPERTIES, MATCHPROP, SETBYLAYER
---

## 사용법
1. 객체를 선택하거나, `CHPROP`를 실행하고 객체를 선택한 다음 Enter 키를 누릅니다.
2. "CHPROP  property  [Layer / Color / Linetype / LtScale / LWeight / Transparency]:"에서 특성을 입력합니다.
3. 새 값을 입력하고 Enter 키를 누릅니다. 업데이트된 객체의 개수가 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Layer**(레이어) (`LAYER`) | 객체를 지정한 이름의 레이어로 이동합니다. |
| **Color**(색상) (`COLOR`) | 색상을 색상 번호로 설정합니다. 1–255를 사용하며, 256은 ByLayer, 0은 ByBlock입니다. |
| **Linetype**(선종류) (`LINETYPE`, `LT`) | 지정한 이름의 선종류를 설정합니다. |
| **LtScale**(선종류 축척) (`LTSCALE`) | 객체의 선종류 축척을 설정합니다. |
| **LWeight**(선가중치) (`LWEIGHT`) | 선가중치를 `0.5`처럼 밀리미터로 설정하거나 ByLayer, ByBlock 또는 Default로 설정합니다. 표준 선가중치만 사용할 수 있습니다. |
| **Transparency**(투명도) (`TRANSPARENCY`) | 투명도를 0에서 90퍼센트 사이로 설정합니다. |

## 명령행 형식
`CHPROP COLOR 1` 또는 `CHPROP LAYER Walls`처럼 특성과 값을 한 줄로 지정할 수 있습니다. 이 형식은 선택되어 있는 객체에 적용되며 스크립트에 적합합니다. 같은 글자로 시작하는 다른 특성이 없으면 `CHPROP C 1`처럼 특성 이름을 줄여 쓸 수 있습니다.

## 참고
- 잠긴 레이어의 객체는 변경되지 않습니다.
- Color 프롬프트에 색상 이름을 입력하는 것처럼 잘못된 값을 입력하면 오류가 표시되고 아무것도 변경되지 않습니다.
- 변경은 [`UNDO`](UNDO.md)로 실행 취소할 수 있습니다.
