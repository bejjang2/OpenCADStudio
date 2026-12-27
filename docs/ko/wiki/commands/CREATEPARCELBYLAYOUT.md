---
summary: Parcel Layout Tools(필지 배치 도구) 도구막대를 열어 필지 경계선을 그리고 필지를 분할, 결합, 편집합니다.
related: CREATEPARCELFROMOBJECTS, CREATEPARCELROW, ADDPARCELSEGMENTLABEL, ADDPARCELTABLE, CREATESITE
---

## 사용법
1. 명령을 실행합니다(Civil › Design › Parcel › Parcel Creation Tools). **Parcel Layout Tools**(필지 배치 도구) 도구막대가 열리고 명령행에 `Select from the layout tools or [eXit]`가 표시됩니다.
2. 도구막대에서 도구를 선택합니다. 처음 사용하는 그리기 도구는 **Create Parcels - Layout**(필지 만들기 - 배치) 창을 엽니다. 이 창에서 새 필지 경계선의 사이트, 필지 스타일, 레이어, 레이블 스타일을 설정합니다([`CREATEPARCELFROMOBJECTS`](CREATEPARCELFROMOBJECTS.md)와 같은 설정). **Create Parcel**(필지 만들기) 버튼을 누르면 언제든지 이 창을 열 수 있습니다.
3. 도구의 프롬프트에 따라 진행합니다. 그리기 도구는 필지 경계선 하나를 그릴 때마다 다시 시작되어 다음 경계선을 그릴 수 있습니다.
4. `X`(eXit)를 입력하거나 Esc 키를 눌러 끝냅니다. 도구막대를 닫아도 명령이 끝납니다.

## 도구
| 도구 | 기능 |
|---|---|
| **Add Fixed Line - Two Points**(고정 선 추가 - 두 점) | 점을 하나씩 지정하여 필지 경계선을 그립니다(`Specify start point`, `Specify next point`). |
| **Fixed Curve (Three point)**(고정 곡선(세 점)) / **(Two points and radius)**(두 점과 반지름) | 세 점을 지나는 곡선 필지 경계선, 또는 두 점 사이를 반지름(또는 곡률도)과 방향(Clockwise(시계 방향) / cOunterclockwise(시계 반대 방향))으로 잇는 곡선 필지 경계선을 그립니다. |
| **Draw Tangent-Tangent with No Curves**(접선-접선 그리기(곡선 없음)) | 직선 세그먼트로 이루어진 필지 경계선을 그립니다. 경계선 하나를 그리면 도구 선택 프롬프트로 돌아갑니다. |
| **Slide Line - Create**(슬라이드 선 - 만들기) / **Edit**(편집) | 전면에 대해 일정한 각도(또는 방위/방위각)를 이루는 선으로 필지를 분할하며, 크기는 배치 매개변수로 정합니다. 편집은 부착된 선을 이동합니다. |
| **Swing Line - Create**(스윙 선 - 만들기) / **Edit**(편집) | 한 점을 중심으로 회전하는 선으로 필지를 분할합니다. |
| **Free Form Create**(자유 형식 만들기) | 경계 위의 부착점에서 경계에 직각으로 또는 지정한 방향으로, 만나는 경계까지 선을 그립니다. |
| **Insert PI**(PI 삽입) / **Delete PI**(PI 삭제) / **Break Apart PI**(PI 분리) | 필지 경계선의 정점을 추가하거나 제거하고, 정점에서 선을 지정한 거리만큼 떼어 놓습니다. |
| **Delete Sub-entity**(하위 요소 삭제) | 필지 경계선의 세그먼트 하나를 제거합니다. |
| **Parcel Union**(필지 병합) / **Dissolve Parcel Union**(필지 병합 해제) | 여러 필지를 대상 필지로 합치거나, 병합을 해제합니다. |
| **Pick Sub-entity**(하위 요소 선택) / **Sub-entity Editor**(하위 요소 편집기) | 필지 경계선 조각의 형상을 **Parcel Layout Parameters**(필지 배치 매개변수)에 표시합니다. |
| **Undo**(실행 취소) / **Redo**(다시 실행) | 도구막대로 수행한 편집을 한 단계씩 되돌리거나 다시 실행합니다. |

## 슬라이드 선과 스윙 선
1. `Select parcel to be subdivided or [Pick]`(필지 안쪽을 클릭하려면 **Pick**(선택)을 사용합니다).
2. `Select start point on frontage`와 `Select end point on frontage`: 전면은 두 점 사이에서 필지의 경계를 따라가며, 포인터로 표시한 쪽으로 돌아갑니다.
3. 슬라이드: `Specify angle or [Bearing/aZimuth]`. 스윙: `Specify swing point`.
4. 계산된 선이 치수와 함께 빨간색으로 표시됩니다. `Accept result? [Yes/No] <Yes>`.
5. 매개변수를 만족하는 해가 없으면 "해를 찾을 수 없습니다."라는 메시지와 함께 `Adjust parcel layout parameters or [Angle/eXit] <eXit>`가 표시됩니다.

## 배치 매개변수
도구막대의 화살표를 누르면 도구막대가 확장되어 크기 매개변수가 표시됩니다: Minimum Area(최소 면적), Minimum Frontage(최소 전면 길이), Use Minimum Frontage At Offset(간격띄우기 위치에서 최소 전면 길이 사용), Frontage Offset(전면 간격띄우기), Minimum Width(최소 폭), Minimum Depth(최소 깊이), Use Maximum Depth(최대 깊이 사용), Maximum Depth(최대 깊이), Multiple Solution Preference(여러 해의 우선순위), Automatic Mode(자동 모드), Remainder Distribution(나머지 분배). 슬라이드 도구와 스윙 도구는 이 매개변수로 새 필지의 크기를 정합니다.

## 참고
- 각 편집은 도면에서도 실행 취소 한 단계로 처리됩니다.
