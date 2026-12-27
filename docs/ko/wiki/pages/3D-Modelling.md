# 3D 모델링

Open CAD Studio는 정확한 솔리드(경계 표현, B-rep)를 만듭니다. 면, 모서리, 정점이 실제 평면, 원통, 원추, 구, 토러스, 스플라인 서피스 위에 놓입니다. 솔리드는 DWG와 DXF에 표준 3D 솔리드 객체로 저장되므로 이 형식을 읽는 다른 프로그램에서 열리고, 다른 프로그램에서 만든 솔리드도 여기에서 열립니다.

도구는 **Model**(모델) 탭에 있습니다. 궤도, 뷰, 비주얼 스타일은 [도면 탐색](Navigating-the-Drawing.md#궤도와-3d-뷰)을 참고하십시오.

3D 프롬프트에 입력하는 값에는 좌표를 입력할 때처럼 단위 이름과 산술식을 쓸 수 있습니다. 높이, 거리, 반지름에는 `2m+45cm`를, 각도에는 `5d`나 `0.1rad`를 입력할 수 있습니다. 개수(피라미드의 변 수, 메시 크기)나 비율(스윕 축척)에는 산술식을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. 특성 패널에 있는 솔리드 이력의 값도 마찬가지입니다. [숫자 입력](Precision-Drawing.md#숫자-입력)을 참고하십시오.

## 기본체

| | 솔리드 | 명령 |
|---|---|---|
| <img src="../../../../assets/icons/model/box.svg" width="24" alt=""> | Box(상자) 또는 정육면체 | `BOX` |
| <img src="../../../../assets/icons/model/cylinder.svg" width="24" alt=""> | Cylinder(원통) | `CYLINDER` (`CYL`) |
| <img src="../../../../assets/icons/model/cone.svg" width="24" alt=""> | Cone(원추) | `CONE` |
| <img src="../../../../assets/icons/model/sphere.svg" width="24" alt=""> | Sphere(구) | `SPHERE` |
| <img src="../../../../assets/icons/model/pyramid.svg" width="24" alt=""> | Pyramid(피라미드) | `PYRAMID` |
| <img src="../../../../assets/icons/model/wedge.svg" width="24" alt=""> | Wedge(쐐기) | `WEDGE` (`WE`) |
| <img src="../../../../assets/icons/model/torus.svg" width="24" alt=""> | Torus(토러스) | `TORUS` (`TOR`) |
| <img src="../../../../assets/icons/model/polysolid.svg" width="24" alt=""> | Polysolid(폴리솔리드): 경로를 따라가는 벽 | `POLYSOLID` (`PSOLID`) |

현재 UCS에 밑면을 그린 다음 높이를 지정합니다. [동적 UCS](Precision-Drawing.md#사용자-좌표계ucs)가 켜져 있으면 밑면이 커서 아래에 있는 면 위에 놓입니다.

## 2D 도형으로 솔리드 만들기

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/model/extrude.svg" width="24" alt=""> | Extrude(돌출) | `EXTRUDE` (`EXT`) | 닫힌 도형을 밀어 솔리드로 만들거나 열린 곡선을 밀어 서피스로 만듭니다. 높이, **Direction**(방향), **Path**(경로) 또는 **Taper angle**(테이퍼 각도)를 지정합니다. |
| <img src="../../../../assets/icons/model/revolve.svg" width="24" alt=""> | Revolve(회전) | `REVOLVE` (`REV`) | 도형을 축을 중심으로 돌립니다. |
| <img src="../../../../assets/icons/model/sweep.svg" width="24" alt=""> | Sweep(스윕) | `SWEEP` | 프로파일을 경로를 따라 이동합니다. 파이프, 난간 손잡이, 나선을 따라가는 나사산 등을 만들 수 있습니다. |
| <img src="../../../../assets/icons/model/loft.svg" width="24" alt=""> | Loft(로프트) | `LOFT` | 일련의 단면을 지나는 솔리드를 만듭니다. |
| <img src="../../../../assets/icons/model/presspull.svg" width="24" alt=""> | Press/Pull(눌러 당기기) | `PRESSPULL` | 닫힌 영역의 안쪽이나 면을 클릭하고 당깁니다. 그 부분이 돌출되거나 솔리드를 파냅니다. |
| <img src="../../../../assets/icons/model/thicken.svg" width="24" alt=""> | Thicken(두껍게 하기) | `THICKEN` | 서피스에 두께를 줍니다. |

Extrude(돌출)의 `MODE`에서 결과를 솔리드로 할지 서피스로 할지 선택합니다.

## 부울 연산

| | 도구 | 명령 | 결과 |
|---|---|---|---|
| <img src="../../../../assets/icons/model/union.svg" width="24" alt=""> | Union(합집합) | `UNION` (`UNI`) | 여러 솔리드를 하나로 합칩니다. |
| <img src="../../../../assets/icons/model/subtract.svg" width="24" alt=""> | Subtract(차집합) | `SUBTRACT` (`SU`) | 첫 번째 솔리드들에서 두 번째 솔리드들을 뺍니다. 구멍, 포켓, 따낸 부분을 만들 때 사용합니다. |
| <img src="../../../../assets/icons/model/intersect.svg" width="24" alt=""> | Intersect(교집합) | `INTERSECT` (`IN`) | 솔리드들이 공유하는 체적만 남깁니다. |
| <img src="../../../../assets/icons/model/interfere.svg" width="24" alt=""> | Interference(간섭) | `INTERFERE` (`INF`) | 먼저 솔리드 두 개를 선택합니다. 겹치는 부분을 새 솔리드로 만들고 원본 둘은 모두 유지합니다. |

같은 명령으로 2D 영역도 결합합니다.

## 모서리

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/model/fillet.svg" width="24" alt=""> | Fillet Edge(모서리 모깎기) | `FILLETEDGE` | 솔리드의 모서리를 하나씩 또는 연결된 체인 단위로 둥글게 만듭니다. |
| <img src="../../../../assets/icons/model/chamfer.svg" width="24" alt=""> | Chamfer Edge(모서리 모따기) | `CHAMFEREDGE` | 솔리드의 모서리를 비스듬히 깎습니다. |
| <img src="../../../../assets/icons/model/shell.svg" width="24" alt=""> | Shell(쉘) | `SHELL` | 상자, 원통, 구의 속을 비워 지정한 벽 두께만 남깁니다. 필요하면 일부 면을 열어 둘 수 있습니다. |

## 절단과 단면

Model(모델) 탭의 Section(단면) 패널과 **Draw › Section**(그리기 › 단면) 메뉴에는 Section Plane(단면 평면), Section(단면), Section Cull(단면 외부 제거), Flatshot(플랫샷)이 있습니다.

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/model/slice.svg" width="24" alt=""> | Slice(슬라이스) | `SLICE` (`SL`) | 솔리드를 평면으로 자릅니다. 평면은 세 점, 객체, 서피스, Z축, 뷰 또는 XY, YZ, ZX 평면으로 지정합니다. 한쪽만 남기거나 양쪽을 모두 남깁니다. |
| <img src="../../../../assets/icons/model/sectionplane.svg" width="24" alt=""> | Section Plane(단면 평면) | `SECTIONPLANE` | 모델의 뷰를 실시간으로 절단하는 단면 객체를 배치합니다. |
| <img src="../../../../assets/icons/model/section.svg" width="24" alt=""> | Section(단면) | `SECTION` (`SEC`) | X, Y 또는 Z축에 직교하는 평면이 솔리드를 자르는 곳의 외곽선을 선으로 그립니다. |
| <img src="../../../../assets/icons/model/sectioncull.svg" width="24" alt=""> | Section Cull(단면 외부 제거) | `SECTIONCULL` | 단면 객체 안쪽에 있는 것만 남기고 나머지를 제거합니다. |
| <img src="../../../../assets/icons/model/flatshot.svg" width="24" alt=""> | Flatshot(플랫샷) | `FLATSHOT` (`FSHOT`) | 솔리드의 모서리를 Z=0 평면에 수직으로 내려 투영하여 평평한 평면도를 만듭니다. |

## 솔리드 편집

- 솔리드의 면, 모서리 또는 정점을 Ctrl 키를 누른 채 클릭하면 그 부분만 선택됩니다. 그런 다음 그립으로 이동합니다.
- `3DROTATE`는 기준점을 지나는 축을 중심으로 객체를 회전합니다. `3DMIRROR`는 솔리드의 X, Y 또는 Z 평면에 대해 대칭 복사본을 추가합니다. `3DALIGN`은 원본 점 세 개가 대상 점 세 개에 맞도록 솔리드 하나를 이동하고 회전합니다. <img src="../../../../assets/icons/model/array3d.svg" width="24" alt=""> `3DARRAY`는 객체를 행, 열, 레벨로 복사합니다. `3DMOVE`는 `MOVE`와 같으며, 입력한 점이나 스냅한 점을 사용하면 3D에서도 작동합니다.
- `CONVTOSURFACE`는 객체를 서피스로 바꾸고, `EXPLODE`는 솔리드를 면으로 분해합니다.

## 측정

`MASSPROP`은 솔리드의 체적, 질량, 도심, 관성 모멘트, 회전 반지름을 보고합니다. 솔리드용 객체 스냅(정점, 모서리 중간점, 면 중심 등)은 **F4** 키로 켭니다. [정밀 작도](Precision-Drawing.md#3d-객체-스냅)를 참고하십시오.

## 내보내기

| 명령 | 기록하는 파일 |
|---|---|
| `EXPORTSTEP` (`STEPOUT`) | 다른 CAD 프로그램용 STEP 파일입니다. |
| `EXPORTSTL` (`STLOUT`) | 3D 프린팅용 STL 메시입니다. |
| `FBXEXPORT` | 시각화 도구용 FBX입니다. |

OBJ 메시와 SAT 솔리드를 가져올 수 있습니다. [파일과 형식](Files-and-Formats.md#가져오기와-내보내기)을 참고하십시오.
