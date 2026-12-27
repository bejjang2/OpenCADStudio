---
summary: 측점과 누가토량의 쌍으로 단면 검토선 그룹의 토적곡선(mass haul line)을 만듭니다.
related: CREATESAMPLELINES, CREATESECTIONVIEWS, SURFACEBOUNDEDVOLUME
---

## 사용법
1. `Select a sample line group for the mass haul line`.
2. `Specify station,cumulative volume or press Enter to end`: 한 줄에 한 쌍씩 입력합니다(예: `0,0`, `100,250`, `200,-80`). 마지막 쌍을 입력한 뒤 Enter 키를 누릅니다.
3. `Press Enter to create the mass haul line or [Free haul]`: Enter 키를 누르거나, 먼저 `F`를 입력하여 무대(free haul) 운반 거리를 설정합니다(지정하지 않으면 0).

## 참고
- 쌍은 기록하기 전에 측점 순서로 정렬됩니다. 입력한 쌍이 없으면 토적곡선을 만들지 않고 명령이 끝납니다.
- 토적곡선의 이름은 `Mass Haul Line <n>`이며 현재 레이어에 놓입니다.
- 도면에 토적곡선 스타일이 있어야 합니다. 없으면 메시지를 표시하고 명령을 중단합니다.
- 토량은 입력한 값입니다. 명령이 횡단면에서 토량을 계산하지는 않습니다.
