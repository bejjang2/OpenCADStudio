---
summary: 측량점 기호를 바로 삽입할 수 있는 블록으로 도면에 추가합니다.
related: ADDLEGEND, SURVEYLABEL, PROCESSLINEWORK, INSERT
---

## 사용법
1. SURVEYSYMBOLS를 실행합니다. 프롬프트는 없습니다.
2. 블록 팔레트에서 또는 -INSERT로 기호를 삽입합니다.

## 참고
- 기호는 CONTROL(기준점), BENCHMARK(수준점), BOUNDARY(경계점), SPOT(표고점), TREE(나무), POLE(전주), LAMP(가로등), MANHOLE(맨홀), VALVE(밸브), HYDRANT(소화전)입니다. 각 기호의 크기는 도면 단위 1이고 측량한 점이 기준점에 놓이므로, 삽입 축척이 곧 기호의 크기입니다.
- 도면에 같은 이름의 블록이 이미 있는 기호는 그대로 둡니다.
- PROCESSLINEWORK는 코드 표에 지정된 기호의 블록이 도면에도 표의 라이브러리에도 없으면 여기에서 가져옵니다.
- ADDLEGEND는 삽입된 각 기호를 설명과 함께 나열합니다.
