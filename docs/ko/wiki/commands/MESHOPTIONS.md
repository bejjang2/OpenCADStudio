---
summary: 솔리드, 서피스, 영역을 메시로 변환할 때의 분할 방식을 설정합니다.
related: MESHSMOOTH, MESHPRIMITIVEOPTIONS
---

## 사용법
1. 변경할 옵션을 선택한 다음 Enter 키를 눌러 적용합니다.

## 옵션
- **Mesh type**(메시 유형): 0은 최적화(평평한 부분은 하나의 면이 됩니다), 1은 대부분 사각형, 2는 삼각형입니다([`FACETERMESHTYPE`](../sysvars/FACETERMESHTYPE.md)).
- **Max distance**(최대 거리): 메시가 원래 표면에서 떨어질 수 있는 거리로, 도면 단위의 길이입니다([`FACETERDEVSURFACE`](../sysvars/FACETERDEVSURFACE.md)).
- **Max angle**(최대 각도): 새로 만든 이웃한 면 사이의 가장 큰 각도(도)입니다([`FACETERDEVNORMAL`](../sysvars/FACETERDEVNORMAL.md)).
- **Smoothness**(부드럽기): 변환된 메시에 적용할 부드럽기 수준입니다([`FACETERSMOOTHLEV`](../sysvars/FACETERSMOOTHLEV.md)).
