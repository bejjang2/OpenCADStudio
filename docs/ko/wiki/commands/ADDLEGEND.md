---
summary: 모델 공간에서 사용하는 선종류와 블록의 범례를 배치합니다. 항목마다 견본과 이름을 표시합니다.
related: SURVEYLABEL, SURVEYSYMBOLS, TOPOGRID, LINETYPE
---

## 사용법
1. 범례의 왼쪽 위 구석을 지정합니다.

스크립트에서는 한 줄로 지정할 수 있습니다: `ADDLEGEND 0,100`.

## 참고
- 모델 공간의 객체가 사용하는 선종류마다 한 행을 만듭니다. 행에는 해당 선종류로 그린 견본 선과 선종류의 이름을 넣고, 설명이 이름보다 많은 내용을 담고 있으면 설명의 문구도 넣습니다(문구 뒤의 무늬 표시는 제외합니다). ByLayer로 그린 객체는 해당 레이어의 선종류로 계산하며, Continuous는 제외됩니다.
- 모델 공간에 삽입된 블록마다 한 행을 만듭니다. 행에는 행 크기에 맞게 축척을 조정한 블록 견본과 블록 이름을 넣고, 블록에 설명이 있으면 설명도 넣습니다. 익명 블록과 외부 참조는 제외됩니다.
- 범례의 크기는 현재 문자 크기(TEXTSIZE)에 현재 주석 축척을 곱한 값을 따릅니다. 범례는 현재 레이어의 일반 객체로 만들어지며, 도면이 바뀌어도 갱신되지 않습니다.
- 함께 제공되는 선종류 카탈로그에 측량용 선종류(SURVEY_BOUNDARY, SURVEY_FENCE, SURVEY_WALL, SURVEY_POWER, SURVEY_WATER, SURVEY_SEWER, SURVEY_TELECOM, SURVEY_GAS)가 있습니다. Linetype Manager(선종류 관리자)에서 로드합니다.
