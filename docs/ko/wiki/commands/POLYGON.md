---
summary: 길이가 같은 변이 3~1024개인 정다각형을 닫힌 폴리라인으로 그립니다. 크기는 원 또는 한 모서리로 지정합니다.
related: RECTANG, PLINE, PYRAMID
ribbon: 그리기(Draw) 탭 › 그리기(Draw) 패널 (도형 드롭다운)
---

## 사용법
1. `Enter number of sides <6>:`에서 3부터 1024까지의 숫자를 입력하거나, Enter 키를 눌러 표시된 값을 유지합니다.
2. `Specify center of polygon or [Edge]:`에서 중심을 지정하거나 `E`를 입력합니다.
3. `Enter an option [Inscribed in circle/Circumscribed about circle] <I>:`에서 `I` 또는 `C`를 입력하거나, Enter 키를 눌러 기본값을 사용합니다.
4. `Specify radius of circle:`에서 점을 지정하거나 반지름을 입력합니다.

**Edge**(모서리)를 선택한 경우 모서리의 첫 번째 끝점을 지정한 다음 두 번째 끝점을 지정합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Edge**(모서리) (`E`) | 한 모서리의 두 끝점으로 다각형을 만듭니다. |
| **Inscribed in circle**(원에 내접) (`I`) | 정점이 원 위에 놓입니다. 지정한 점이 정점이 됩니다. |
| **Circumscribed about circle**(원에 외접) (`C`) | 모서리가 원에 접합니다. 지정한 점이 모서리의 중간점이 됩니다. |

## 참고
- 반지름을 입력하면 다각형의 아래쪽 모서리가 수평이 되도록 배치됩니다. 점을 지정하면 회전 각도도 함께 설정됩니다.
- 변의 수와 내접 또는 외접 선택은 다음 다각형을 위해 기억됩니다.
- 첫 번째 프롬프트에서 점을 클릭하면 그 점이 중심이 되고 현재 변의 수가 유지됩니다.
- 리본 드롭다운에는 Polygon - Inscribed(내접), Polygon - Circumscribed(외접), Polygon - Edge(모서리)의 세 가지 변형이 있습니다.
- 결과는 현재 작도 평면에 놓인 닫힌 폴리라인입니다.
