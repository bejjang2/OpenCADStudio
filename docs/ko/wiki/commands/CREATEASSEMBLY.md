---
summary: 도로의 좌우 반단면으로 이루어진 어셈블리를 만듭니다.
related: CREATECORRIDOR, CREATEALIGNMENT, CREATEPROFILE
---

## 사용법
1. 어셈블리 기준선(baseline)의 위치를 지정합니다.
2. Enter 키를 누르거나, 먼저 옵션을 설정합니다: **Lane width**(차로 폭), **Lane slope**(차로 경사), **Shoulder width**(길어깨 폭), **Shoulder slope**(길어깨 경사), **Pavement depth**(포장 두께), **Side slope width**(비탈면 폭), **Side slope**(비탈면 경사).

## 참고
- 한쪽은 OpenCAD Studio 자체 패키지의 서브어셈블리 세 개로 이루어집니다. 기준선에서 시작하는 차로, 차로의 바깥쪽 끝에 붙는 길어깨, 길어깨의 바깥쪽 끝에 붙는 비탈면이며, 차로와 길어깨 아래에는 포장이 있습니다.
- 경사는 수평 거리에 대한 수직 높이의 비율입니다. -0.02는 기준선에서 멀어지면서 2% 내려가고, -0.5는 1:2로 내려갑니다.
- 패키지는 사용자의 Documents(문서) 폴더 아래 `OpenCAD Studio/Subassemblies`에 저장됩니다(`OCSLane.pkt`, `OCSShoulder.pkt`, `OCSSideSlope.pkt`). 도면은 각 패키지를 이 위치로 기록하므로(사용자 프로필 폴더 아래에 있으면 프로필 기준 상대 경로), 다른 컴퓨터에서도 파일을 같은 폴더에 복사하면 찾을 수 있습니다.
- 어셈블리는 CREATECORRIDOR에서 사용합니다. 코리더는 다시 작성할 때 작성됩니다.
