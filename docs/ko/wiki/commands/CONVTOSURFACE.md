---
summary: 메시, 다각형 메시, 다면 메시, 3D 솔리드, 영역을 서피스 객체로 변환합니다.
related: CONVTOSOLID, THICKEN, SMOOTHMESHCONVERT
---

## 사용법
1. 변환할 객체를 선택한 다음 Enter 키를 누릅니다. 명령을 실행하기 전에 선택한 객체는 바로 사용됩니다.

## 참고
- 메시는 메시의 면으로 이루어진 서피스가 되며, [`SMOOTHMESHCONVERT`](../sysvars/SMOOTHMESHCONVERT.md)의 설정에 따라 부드럽거나 각진 면이 됩니다. 열린 메시도 변환됩니다.
- 솔리드 또는 영역은 모든 면으로 이루어진 하나의 서피스가 됩니다.
- 서피스는 각 객체의 레이어와 색상을 유지합니다. [`DELOBJ`](../sysvars/DELOBJ.md)가 0이 아니면 원래 객체는 삭제됩니다.
- 변환은 한 번에 실행 취소할 수 있습니다.
