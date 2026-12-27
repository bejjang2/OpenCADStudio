---
summary: TIN 서피스에 점을 추가합니다. 편집은 서피스의 정의에 저장됩니다.
related: SURFACEDELETEPOINT, SURFACESWAPEDGE, SURFACERAISE
---

## 사용법
1. `Pick a point on the surface`: 점을 추가할 위치를 클릭합니다.
2. `Elevation of the new point`: 표고를 입력하거나, Enter 키를 눌러 그 위치의 서피스 표고를 유지합니다.

편집은 서피스 정의의 끝에 추가되고 서피스가 다시 작성됩니다. 실행 취소하면 제거됩니다.

## 참고
- 프로그램에서 정의를 다시 작성할 수 없는 서피스(예: 표고 분석 범위를 유지하는 서피스나, 도면에 없는 파일로 만든 서피스)는 변경하지 않고, 명령행에 이유를 표시합니다.
