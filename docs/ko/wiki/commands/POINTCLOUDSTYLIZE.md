---
summary: 선택한 포인트 클라우드에 색상을 입히는 방식을 설정합니다. 스캔 색상, 객체 색상, 강도, 고도 또는 법선을 기준으로 할 수 있습니다.
related: POINTCLOUDCOLORMAP, POINTCLOUDMANAGER, POINTCLOUDATTACH, POINTCLOUDCLASSIFY
---

## 사용법
1. `Select point cloud objects:`에서 포인트 클라우드를 하나 이상 선택하고 Enter 키를 누릅니다. 선택한 항목 중 다른 객체는 무시됩니다.
2. `Enter a stylization option [RGB/Object color/Intensity/Elevation/Normal/Classification] <RGB>:`에서 옵션을 입력하거나, Enter 키를 눌러 기본값을 사용합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **RGB** (`R`) | 스캔에 저장된 색상을 사용합니다. |
| **Object color**(객체 색상) (`O`) | 포인트 클라우드 자체의 색상을 사용합니다. |
| **Intensity**(강도) (`I`) | 강도 색상 구성표를 사용하여 강도별로 색상을 입힙니다. |
| **Elevation**(고도) (`E`) | 고도 색상 구성표를 사용하여 높이별로 색상을 입힙니다. |
| **Normal**(법선) (`N`) | 각 점이 향하는 방향별로 색상을 입힙니다. |
| **Classification**(분류) (`C`) | 각 점을 분류별로 색칠합니다. 지면은 갈색, 낮은·중간·높은 식생은 세 가지 녹색, 건물은 주황빛 빨간색, 낮은 노이즈는 자홍색, 높은 노이즈는 보라색, 분류되지 않은 점은 밝은 회색입니다. LAS 파일의 분류나 [`POINTCLOUDCLASSIFY`](POINTCLOUDCLASSIFY.md)로 찾은 분류가 있어야 합니다. |

## 참고
- 마지막으로 선택한 옵션이 다음 기본값이 됩니다.
- 파일에 필요한 데이터가 없는 클라우드(예: 강도나 법선이 없음)는 변경되지 않으며, 명령행에 그 이름이 표시됩니다.
- 잠긴 레이어의 클라우드는 건너뜁니다.
- 강도 및 고도 구성표는 [`POINTCLOUDCOLORMAP`](POINTCLOUDCOLORMAP.md)으로 편집합니다.
- 변경은 한 번에 실행 취소할 수 있습니다.
