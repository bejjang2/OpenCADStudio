---
summary: 객체로 솔리드나 서피스를 만들 때 원본 객체를 삭제할지 제어합니다.
type: 정수
saved: 프로그램 설정
default: 1
related: EXTRUDE, REVOLVE, SWEEP, LOFT, SPLINEDIT, SURFACEASSOCIATIVITY
---

## 값
| 값 | 의미 |
|---|---|
| 0 | 모든 원본 객체를 유지합니다. |
| 1 | 프로파일과 단면을 삭제합니다. 스윕 경로와 로프트 안내 곡선은 유지합니다. |
| 2 | 프로파일과 단면을 삭제하고, 스윕 경로와 로프트 안내 곡선도 삭제합니다. |
| 3 | 프로파일과 단면을 삭제합니다. 경로와 안내 곡선은 결과가 서피스가 아니라 솔리드일 때만 삭제합니다. |

## 참고
- [`EXTRUDE`](../commands/EXTRUDE.md), [`REVOLVE`](../commands/REVOLVE.md), [`SWEEP`](../commands/SWEEP.md), [`LOFT`](../commands/LOFT.md)와 서피스로의 변환에서 사용합니다. [`SPLINEDIT`](../commands/SPLINEDIT.md)로 스플라인을 변환할 때는 0이 아닌 모든 값에서 원본이 삭제됩니다.
- 연관 서피스([`SURFACEASSOCIATIVITY`](SURFACEASSOCIATIVITY.md) 참고)는 자신이 종속된 경로를 유지합니다.
