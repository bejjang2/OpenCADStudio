---
summary: 3D 폴리라인을 선종류대로 그릴지, 연속선으로 유지할지를 설정합니다.
type: 켜짐/꺼짐(0/1)
saved: 프로그램 설정
default: 0(꺼짐)
related: LINETYPE3DPLINEON, LINETYPE3DPLINEOFF, LINETYPE, LTSCALE
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 3D 폴리라인을 선종류와 관계없이 연속선으로 그립니다. |
| 1 | 3D 폴리라인을 선종류(객체별, ByLayer 또는 ByBlock)대로 그리며, 패턴은 3D 길이를 따라 측정합니다. |

## 참고
- 열려 있는 모든 도면의 모델 공간, 배치 뷰포트, 플롯, PDF 출력에 적용됩니다.
- 폴리라인의 선종류 생성 특성이 꺼져 있으면 패턴이 정점마다 다시 시작하고, 켜져 있으면 정점을 지나 계속 이어집니다. 맞춤된 3D 폴리라인에서는 항상 이어집니다.
- [`LINETYPE3DPLINEON`](../commands/LINETYPE3DPLINEON.md)과 [`LINETYPE3DPLINEOFF`](../commands/LINETYPE3DPLINEOFF.md)로도 설정할 수 있습니다.
