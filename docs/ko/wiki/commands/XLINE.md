---
summary: 양방향으로 무한히 이어지는 구성선을 만듭니다.
related: RAY, LINE, OFFSET
ribbon: 그리기(Draw) 탭 › 그리기(Draw) 패널 (확장 영역, 구성선(Construction Line))
---

## 사용법
1. `XLINE  Specify a point or [Hor/Ver/Ang/Bisect/Offset]:`에서 선이 지나는 점을 지정합니다.
2. `XLINE  Specify through point:`에서 두 번째 점을 지정합니다. 구성선이 만들어집니다.
3. 통과점을 계속 지정하면 같은 점을 지나는 선이 추가됩니다. Enter 키 또는 Esc 키를 눌러 끝냅니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Hor**(수평) (`H`) | 지정하는 각 점을 지나는 수평선(현재 X축 방향)을 만듭니다. |
| **Ver**(수직) (`V`) | 지정하는 각 점을 지나는 수직선(현재 Y축 방향)을 만듭니다. |
| **Ang**(각도) (`A`) | `Enter angle of xline <0> or [Reference]:`를 표시한 다음, 지정하는 각 점을 지나는 그 각도의 선을 만듭니다. **Reference**(참조) (`R`)는 선, 광선 또는 구성선을 선택하게 하며, 각도는 선택한 객체를 기준으로 측정됩니다. |
| **Bisect**(이등분) (`B`) | 각도의 정점, 시작점, 끝점을 차례로 묻습니다. 선은 정점을 지나며 각도를 이등분합니다. 끝점을 더 지정하면 이등분선이 추가됩니다. |
| **Offset**(간격띄우기) (`O`) | `Specify offset distance or [Through] <Through>:`를 표시한 다음 `Select a line object:`(선, 광선 또는 구성선)와 간격을 띄울 방향을 묻습니다. **Through**(통과점) (`T`)을 사용하면 대신 평행선이 지나는 점을 지정합니다. |

## 참고
- 각도와 거리는 동적 입력으로도 지정할 수 있습니다.
