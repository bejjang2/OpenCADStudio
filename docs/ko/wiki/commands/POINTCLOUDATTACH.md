---
summary: 포인트 클라우드 스캔(.rcs), 스캔 프로젝트(.rcp) 또는 LAS 파일(.las)을 도면에 부착하고 삽입점, 축척, 회전으로 배치합니다.
related: POINTCLOUDMANAGER, GEOGRAPHICLOCATION, POINTCLOUDCROP, POINTCLOUDSTYLIZE, POINTCLOUDCOLORMAP, SURFACEFROMPOINTCLOUD, EXTERNALREFERENCES
ribbon: 삽입(Insert) 탭 › 참조(Reference) 패널 (언더레이 부착(Attach Underlay) 드롭다운)
web: 웹 앱에서는 포인트 클라우드 파일을 부착할 수 없습니다.
---

## 사용법
1. 파일 브라우저에서 포인트 클라우드 파일을 선택합니다. 스캔 파일(.rcs), 프로젝트 파일(.rcp), 그리고 드론과 레이저 스캐너가 제공하는 LAS 파일(.las)을 사용할 수 있습니다.
2. Attach Point Cloud(포인트 클라우드 부착) 대화상자가 열립니다. 파일 세부 정보를 확인하고 경로 유형, 배치, 옵션을 설정합니다.
3. **Attach**(부착)을 클릭합니다.
4. **On screen**(화면에서 지정)으로 남겨 둔 배치 값마다 명령행 프롬프트에 답합니다:
   - `Specify insertion point or [Georeferencing] <0,0>:` 점을 지정하거나 입력합니다. Enter 키를 누르면 현재 UCS의 원점을 사용합니다. **Georeferencing**(지리참조)는 대화상자의 두 확인란에 해당하는 내용을 묻습니다.
   - `Specify scale factor <1>:` 양수 계수를 입력합니다. 산술식(`=1/2`)은 사용할 수 있지만 단위 이름은 사용할 수 없습니다. Enter 키를 누르면 1을 사용합니다.
   - `Specify rotation angle <0>:` 도면의 각도 단위로 각도를 입력하거나 단위를 붙여 입력합니다(`100g`). 두 번째 점을 지정해 삽입점에서의 각도를 줄 수도 있습니다. Enter 키를 누르면 0을 사용합니다.

명령행에 `1 point cloud attached`가 표시됩니다.

## Attach Point Cloud(포인트 클라우드 부착) 대화상자
| 영역 | 기능 |
|---|---|
| **Preview**(미리보기) | 파일에 미리보기 그림이 있으면 프로젝트의 미리보기 그림을 표시합니다. 없으면 위에서 본 클라우드를 표시합니다. |
| **File details**(파일 세부 정보) | 스캔과 점의 개수, 파일에 들어 있는 데이터(RGB, 강도, 법선, 분류), 크기, 단위, 파일을 찾은 위치를 표시합니다. **Browse...**(찾아보기)로 다른 파일을 선택합니다. |
| **Path type**(경로 유형) | **Full path**(전체 경로), **Relative path**(상대 경로) 또는 **No path**(경로 없음)(파일 이름만)입니다. 저장될 경로가 아래에 표시됩니다. |
| **Georeferencing**(지리참조) | **Georeferenced**(지리참조됨)과 **Scaled to grid**(그리드 축척 적용됨)이며, 처음에는 둘 다 선택되어 있습니다. [아래](#georeferenced지리참조됨과-scaled-to-grid그리드-축척-적용됨)를 참고하십시오. |
| **Placement**(배치) | 삽입점(X, Y, Z), 축척, 회전입니다. 각 값은 여기에 입력하거나, **On screen**(화면에서 지정)을 선택해 명령행에서 지정합니다. |
| **Options**(옵션) | **Lock point cloud**(포인트 클라우드 잠금)은 잠긴 상태로 부착합니다. **Zoom to point cloud**(포인트 클라우드로 줌)은 배치한 뒤 클라우드로 줌합니다(기본적으로 켜져 있습니다). **Use geographic location**(지리적 위치 사용)은 표시되지만 사용할 수 없습니다. |

## 명령행 형식
`-POINTCLOUDATTACH`는 파일 브라우저와 대화상자를 건너뜁니다. 모든 값을 명령행에서 물으므로 스크립트에 적합합니다:
1. `Path to point cloud file to attach:` 파일 경로를 입력합니다. 파일이 없으면 다시 묻습니다.
2. `Specify insertion point or [Georeferencing] <0,0>:`
3. `Specify scale factor <1>:`
4. `Specify rotation angle <0>:`

`POINTCLOUDATTACH` 뒤에 파일 이름을 입력하거나 [`FILEDIA`](../sysvars/FILEDIA.md)를 0으로 설정한 경우에도 이 프롬프트를 사용합니다.

클라우드가 지리참조되지 않았거나 축척이 적용되지 않았음을 알리려면 삽입점 프롬프트에서 `G`(**Georeferencing**(지리참조))를 입력합니다. 이 옵션을 사용하지 않는 스크립트는 두 질문에 모두 Yes로 답한 것처럼 부착합니다. 옵션은 다음을 묻습니다:
1. `Is the point cloud georeferenced? [Yes/No] <Yes>:`
2. `Is it scaled to grid? [Yes/No] <Yes>:`
3. 차례로 Yes와 No로 답한 경우에만: `Specify combined scale factor (grid and height) <from its position>:` 계수를 입력하거나, Enter 키를 눌러 계산하게 합니다. 도면에 좌표계가 없으면 반드시 입력해야 합니다.
4. 그다음: `Specify the point that stays in place, such as the scanner <middle of the cloud>:`

그 뒤에 삽입점을 다시 묻습니다.

## Georeferenced(지리참조됨)과 Scaled to grid(그리드 축척 적용됨)
측량 좌표에 맞춰 설치한 스캐너의 클라우드는 측량 위치에 놓입니다. 길이가 지상에서 측정한 값 그대로이면 평면이 지도 투영의 그리드에 비해 조금 크거나 작습니다. 스캐너 자체 좌표로 된 클라우드는 따로 배치해야 합니다.

| Georeferenced(지리참조됨) | Scaled to grid(그리드 축척 적용됨) | 결과 |
|---|---|---|
| Yes | Yes | 클라우드를 그대로 부착합니다. |
| Yes | No | 클라우드는 제자리에 있고, 평면에 통합 축척 계수를 곱합니다. |
| No | Yes 또는 No | 클라우드를 실제 크기로 부착하며 축척을 절대 적용하지 않습니다. 이를 알리는 경고가 표시되고, 포인트 클라우드 관리자에서 **Floating**(유동)에 나열됩니다. |

- **The combined factor**(통합 축척 계수)는 클라우드 중앙에서 구한 도면 좌표계([`GEOGRAPHICLOCATION`](GEOGRAPHICLOCATION.md))의 점 축척에 그 위치의 높이 계수를 곱한 값입니다. 높이 계수는 타원체의 평균 반지름을 그 반지름에 높이를 더한 값으로 나눈 것입니다. 대화상자에는 두 계수, 그 곱, 계산에 사용한 높이가 표시됩니다. 이 높이는 도면에 있는 클라우드 중앙의 표고입니다. 해발 높이와 타원체고는 지오이드고만큼 다르며, 지오이드고 50 m는 계수를 100만분의 8만큼 바꿉니다.
- **Type over the factor**(계수를 덮어써서 입력)하면 다른 계수를 사용할 수 있습니다. 도면에 좌표계가 없으면 계수를 계산할 수 없으므로 반드시 입력해야 합니다.
- **Only east and north are scaled.**(동거와 북거에만 축척이 적용됩니다.) 모든 점의 표고는 그대로 유지됩니다.
- **The point that stays in place**(제자리에 고정되는 점)은 클라우드의 중앙입니다. 스캔은 스캐너를 기준으로 축척을 적용해야 하지만 LAS 파일에는 스캐너 위치가 없습니다. 동거와 북거를 알고 있으면 입력합니다. 계수가 0.9996일 때 점이 50 m 벗어나면 클라우드가 20 mm 이동합니다.
- 축척이 적용되지 않은 **Several stations in one file**(한 파일에 든 여러 스캔 기계점)은 계수 하나와 점 하나로는 모두 맞출 수 없습니다. 기계점마다 파일 하나씩 스캔을 내보내십시오.
- 피트 도면은 피트로 계산합니다. 피트나 미터가 아닌 단위에서는 좌표를 좌표계의 단위로 간주합니다.
- 지리참조되었다고 지정한 클라우드의 중앙이 0,0에서 1 km 미만에 있으면, 실제로 그런지 묻는 경고가 표시됩니다.
- 답변, 계수, 높이는 `OCS_POINTCLOUD_STATE`라는 이름의 확장 데이터로 클라우드와 함께 저장되며, 특성 팔레트에 표시됩니다. 두 확인란을 모두 선택하면 아무것도 저장하지 않으며, 이 데이터가 없는 클라우드는 지리참조되고 축척이 적용된 것으로 간주합니다.
- [`SURFACEFROMPOINTCLOUD`](SURFACEFROMPOINTCLOUD.md), [`STOCKPILEVOLUME`](STOCKPILEVOLUME.md), [`QUICKPROFILE`](QUICKPROFILE.md)은 지리참조되지 않은 클라우드를 사용할 때 이를 알려 줍니다.

특성 팔레트에는 클라우드의 **Plan scale**(평면 축척)과 **Height scale**(높이 축척)이 있습니다. 하나를 입력해도 다른 하나는 바뀌지 않습니다.

## LAS 파일
점 형식 0~10을 사용하는 버전 1.0~1.4를 읽습니다. 각 점의 위치, 색상, 강도, 클래스를 읽습니다.

- 점은 측량 좌표에 있으므로 대화상자는 삽입점으로 0,0,0을, 회전으로 없음을 제안하고, 축척으로는 파일 단위를 도면 단위로 바꾸는 계수를 제안합니다(파일에 단위가 없으면 1입니다). 이대로 부착하면 클라우드가 측량 위치에 놓입니다.
- 파일에 좌표계와 단위가 있으면 명령행에 표시됩니다. 도면의 좌표계가 다르거나([`GEOGRAPHICLOCATION`](GEOGRAPHICLOCATION.md)) 높이의 단위가 평면과 다르면 경고합니다. 점은 변환하지 않습니다.
- 파일의 클래스는 [`POINTCLOUDSTYLIZE`](POINTCLOUDSTYLIZE.md) › Classification(분류)에서 클라우드의 색상을 정하는 데 쓰이며, 먼저 [`POINTCLOUDCLASSIFY`](POINTCLOUDCLASSIFY.md)를 실행하지 않아도 [`SURFACEFROMPOINTCLOUD`](SURFACEFROMPOINTCLOUD.md)와 [`STOCKPILEVOLUME`](STOCKPILEVOLUME.md)에 지면 점을 제공합니다.
- 파일에서 제외(withheld)로 표시된 점은 읽지 않습니다.
- 최대 50,000,000점을 읽습니다. 파일이 더 크면 두 점마다 하나, 또는 세 점마다 하나 식으로 읽으며, 이를 명령행에 알립니다.
- 압축 파일(.laz)은 아직 읽을 수 없습니다.

## 참고
- 대화상자에서 삽입점에는 단위 이름을 붙인 길이와 산술식을, 축척에는 계수를, 회전에는 각도를 입력합니다. 읽을 수 없는 값이 입력된 상자는 가장자리가 빨간색으로 표시됩니다. 포인터를 올려 두면 이유를 볼 수 있습니다.
- 명령행 형식은 도면을 기준으로 한 상대 경로를 저장합니다. 도면이 아직 저장되지 않았으면 전체 경로를 저장하고, 처음 저장할 때 상대 경로로 바꿉니다.
- 명령행에서 부착할 때 `POINTCLOUDLOCK` 변수가 1이면 클라우드가 잠깁니다.
- 점은 3D 비주얼 스타일에서 표시됩니다. 새 도면이 시작되는 2D 와이어프레임에서는 클라우드의 상자만 표시됩니다([`POINTCLOUD2DVSDISPLAY`](../sysvars/POINTCLOUD2DVSDISPLAY.md)). [`VS`](VS.md)로 다른 스타일을 선택합니다.
- 파일을 읽을 수 없으면 명령행에 `All scans are not found or invalid.`가 표시되고 아무것도 부착되지 않습니다.
- 부착은 실행 취소 한 단계입니다.
