# 토목

**Civil**(토목) 탭에는 토지, 도로, 부지 설계 도구가 있습니다. 측량점, 지반 서피스, 도로 중심선과 그 종단 및 횡단면, 필지, 관망을 다룹니다. 이 객체들은 도면에 고유 설계 객체로 보관됩니다. 따라서 이런 객체가 이미 들어 있는 DWG 파일은 객체를 그대로 유지한 채 열리고, 새로 만든 객체도 같은 방식으로 저장됩니다.

이 페이지에서는 각 객체가 무엇인지, 일반적인 작업 순서는 어떤지, 탭에 있는 모든 명령이 무엇을 하는지 설명합니다.

## 객체

| 객체 | 설명 |
|---|---|
| **COGO point**(COGO 점) | 번호, 표고, 이름, 설명이 있는 측량점입니다. COGO 점은 도면의 점 데이터베이스에 보관됩니다. |
| **Point group**(점 그룹) | 번호, 표고, 이름, 설명 또는 조회로 고른 COGO 점의 명명된 집합입니다. 그룹은 규칙을 유지하므로, 규칙에 맞는 새 점은 그룹에 포함됩니다. |
| **TIN surface**(TIN 서피스) | 점 사이를 삼각형으로 이은 지반 모형이며, 브레이크라인과 경계를 포함합니다. 대부분의 서피스 도구(등고선, 경사, 물 흐름 경로, 토량)는 TIN 서피스에서 작동합니다. |
| **Grid surface**(그리드 서피스) | 규칙적인 격자로 이루어진 지반 모형입니다. 예를 들어 DEM 파일로 만듭니다. |
| **Alignment**(선형) | 선, 곡선, 완화곡선으로 이루어진 평면상의 경로이며, 보통 도로나 관로의 중심선입니다. 선형을 따라 잰 위치를 *측점*이라고 합니다. 설계 속도, 측점 방정식, 편경사를 지정할 수 있습니다. |
| **Profile**(종단) | 선형을 따라가는 표고입니다. *서피스 종단*은 서피스에서 샘플링하고, *계획 종단*은 PVI(종단 교점)와 종단곡선으로 설계합니다. |
| **Profile view**(종단 뷰) | 가로축에 측점, 세로축에 표고를 두고 선형의 종단을 그리는 그래프입니다. 아래쪽에 데이터 밴드를 추가할 수 있습니다. |
| **Assembly**(어셈블리) | 도로의 표준 횡단면입니다. 차로, 길어깨, 포장 두께, 비탈면으로 이루어집니다. |
| **Corridor**(코리더) | 선형과 그 종단을 따라 어셈블리를 적용한 것입니다. 코리더는 3D 도로 모형을 만들고, 상단 서피스와 기준면 서피스를 제공할 수 있습니다. |
| **Sample lines and section views**(단면 검토선과 횡단 뷰) | 단면 검토선은 선형을 일정한 간격으로 가로지르고, 횡단 뷰는 자른 곳마다 서피스를 그립니다. 토적곡선은 선형을 따라 절토량과 성토량을 표시합니다. |
| **Feature line**(피처 라인) | 점마다 표고가 있는 3D 선입니다. 연석, 연못, 부지(패드), 브레이크라인에 사용합니다. |
| **Site**(사이트) | 필지, 필지 경계선, 피처 라인을 담는 컨테이너입니다. 한 사이트에 있는 객체는 서로 영향을 줍니다. 필지 경계선은 함께 필지를 이루고, 피처 라인은 서로 교차하면 안 됩니다. |
| **Lot line and parcel**(필지 경계선과 필지) | 필지 경계선은 사이트를 나눕니다. 경계선으로 둘러싸인 영역은 모두 면적 레이블이 있는 필지가 됩니다. |
| **Grading**(정지) | 피처 라인에서 투영한 비탈면입니다. 정지는 정지 그룹으로 묶입니다. 정지가 이미 들어 있는 도면에서는 정지가 표시되지만, 아직 새로 만들 수는 없습니다. |
| **Pipe network**(관망) | 구조물(맨홀, 유입구) 사이를 잇는 중력관입니다. |
| **Pressure network**(압력 관망) | 일련의 점을 지나는 압력관입니다. |
| **Survey figure**(측량 피겨) | 연석이나 건물 외곽선처럼 측량 작업에서 얻은 선이며, 측량 데이터와 함께 보관됩니다. |
| **Traverse**(트래버스) | 기지점에서 시작하여 차례로 측정한 변(각도와 거리)의 연속입니다. 트래버스 편집기에서 입력하고 폐합되도록 조정합니다. |

## 일반적인 작업 순서

1. **지반 데이터.** [`CREATEPOINTS`](../commands/CREATEPOINTS.md)로 측량점을 도면에 넣고 [`CREATEPOINTGROUP`](../commands/CREATEPOINTGROUP.md)으로 그룹을 만들거나, [`TRAVERSEEDITOR`](../commands/TRAVERSEEDITOR.md)에서 트래버스를 입력합니다.
2. **서피스.** 점과 브레이크라인에서 [`-CREATESURFACE`](../commands/CREATESURFACE.md)로 원지반 서피스를 작성하거나, DEM 파일이나 포인트 클라우드로 작성합니다. 등고선([`SURFACEEXTRACT`](../commands/SURFACEEXTRACT.md)), 경사 구간과 표고 구간, 물 흐름 경로로 서피스를 확인합니다.
3. **선형.** 중심선을 폴리라인으로 그린 다음 [`CREATEALIGNMENT`](../commands/CREATEALIGNMENT.md)로 선형으로 바꿉니다.
4. **종단.** [`CREATESURFACEPROFILE`](../commands/CREATESURFACEPROFILE.md)로 선형을 따라 지반을 샘플링하고, [`CREATEPROFILEVIEW`](../commands/CREATEPROFILEVIEW.md)로 종단 뷰에 표시한 다음, [`CREATEPROFILE`](../commands/CREATEPROFILE.md)로 도로의 계획고를 설계합니다.
5. **어셈블리.** [`CREATEASSEMBLY`](../commands/CREATEASSEMBLY.md)로 표준 횡단면을 만듭니다.
6. **코리더.** [`CREATECORRIDOR`](../commands/CREATECORRIDOR.md)로 선형과 종단을 따라 어셈블리를 적용하고, [`CORRIDOREXTRACTSURFACES`](../commands/CORRIDOREXTRACTSURFACES.md)로 코리더의 서피스를 추출합니다.
7. **횡단면과 토량.** [`CREATESAMPLELINES`](../commands/CREATESAMPLELINES.md)로 단면 검토선을 배치하고, [`CREATESECTIONVIEWS`](../commands/CREATESECTIONVIEWS.md)로 횡단 뷰를 그리고, [`CREATEMASSHAULLINE`](../commands/CREATEMASSHAULLINE.md)으로 토적곡선을 추가합니다. [`SURFACEBOUNDEDVOLUME`](../commands/SURFACEBOUNDEDVOLUME.md)은 외곽선 안의 절토량과 성토량을 보고합니다.

필지, 피처 라인, 관망은 프로젝트에서 필요한 단계에 넣으면 됩니다. 시공 후에는 Conformance(적합성) 패널에서 실측점을 설계와 비교하여 검사하고, Machine Control(머신 컨트롤)에서 현장 장비용으로 설계를 내보냅니다.

## 지반 데이터 작성

| 명령 | 기능 |
|---|---|
| [`CREATEPOINTS`](../commands/CREATEPOINTS.md) | **Create Points**(점 만들기)는 점 도구 메뉴를 엽니다. 이 명령은 클릭하거나 입력한 위치에 COGO 점을 만듭니다. |
| [`CREATEPOINTGROUP`](../commands/CREATEPOINTGROUP.md) | 번호, 표고, 이름, 설명 또는 조회로 점 그룹을 만듭니다. |
| [`CREATEPOINTLABELSTYLE`](../commands/CREATEPOINTLABELSTYLE.md) | 점 레이블 스타일을 만들어 COGO 점에 적용합니다. |
| **Surfaces**(서피스) 목록 | |
| [`CREATESURFACE`](../commands/CREATESURFACE.md) | Create Surface(서피스 만들기) 창에서 빈 서피스를 만듭니다. |
| [`-CREATESURFACE`](../commands/CREATESURFACE.md) | 명령행에서 점, 브레이크라인, 경계로 TIN 서피스를 작성합니다. |
| [`CREATESURFACEGRIDFROMDEM`](../commands/CREATESURFACEGRIDFROMDEM.md) | DEM 파일로 그리드 서피스를 만듭니다. |
| [`SURFACEFROMPOINTCLOUD`](../commands/SURFACEFROMPOINTCLOUD.md) | 포인트 클라우드의 점으로 TIN 서피스를 만듭니다. |
| Create Surface from TIN(TIN으로 서피스 만들기) | 아직 사용할 수 없습니다. |
| Create Surface from GIS Data(GIS 데이터로 서피스 만들기) | 아직 사용할 수 없습니다. |
| [`CREATEDETACHEDGRADINGSURF`](../commands/CREATEDETACHEDGRADINGSURF.md) | 정지 그룹의 서피스로 정적 서피스를 만듭니다. |
| [`CORRIDOREXTRACTSURFACES`](../commands/CORRIDOREXTRACTSURFACES.md) | 코리더의 서피스로 정적 서피스를 만듭니다. |
| [`SURFACETIE`](../commands/SURFACETIE.md) | 기준선에서 서피스까지 비탈면을 연장하고, 비탈면이 서피스와 만나는 곳을 그립니다. |
| [`CREATECROPSURFACE`](../commands/CREATECROPSURFACE.md) | 다른 서피스에서 자르기 영역 안에 있는 부분으로 서피스를 만듭니다. |
| [`SURFACEINTERSECT`](../commands/SURFACEINTERSECT.md) | 두 TIN 서피스가 교차하는 곳을 그립니다. |
| [`WATERDROP`](../commands/WATERDROP.md) | 물이 서피스를 따라 흘러내리는 경로를 그립니다. |
| [`SURFACEWATERSHEDS`](../commands/SURFACEWATERSHEDS.md) | 서피스의 각 유역 외곽선을 그립니다. |
| [`SURFACECATCHMENT`](../commands/SURFACECATCHMENT.md) | 지정한 점과 같은 곳으로 물이 흘러가는 영역의 외곽선을 그립니다. |
| [`SURFACESLOPEBANDS`](../commands/SURFACESLOPEBANDS.md) | 서피스에서 경사 구간별로 해당하는 부분의 외곽선을 그립니다. |
| [`SURFACEELEVATIONBANDS`](../commands/SURFACEELEVATIONBANDS.md) | 서피스에서 표고 구간별로 해당하는 부분의 외곽선을 그립니다. |
| [`SURFACEASPECTS`](../commands/SURFACEASPECTS.md) | 서피스에서 각 방위를 향하는 부분의 외곽선을 그립니다. |
| [`SURFACESLOPEARROWS`](../commands/SURFACESLOPEARROWS.md) | 모든 삼각형에 내리막 방향 화살표를 그립니다. |
| [`SURFACEEXTRACT`](../commands/SURFACEEXTRACT.md) | 서피스의 외곽선과 등고선을 3D 폴리라인으로 그립니다. |
| [`SURFACEDRAPE`](../commands/SURFACEDRAPE.md) | 선과 폴리라인을 서피스에 드리웁니다. |
| [`ADDSURFACEBREAKLINES`](../commands/ADDSURFACEBREAKLINES.md) | 선과 폴리라인을 서피스에 추가합니다. 빈 서피스에도 추가할 수 있습니다. |
| [`ADDSURFACEBOUNDARIES`](../commands/ADDSURFACEBOUNDARIES.md) | 서피스에 경계를 추가합니다. |
| [`SURFACEADDPOINT`](../commands/SURFACEADDPOINT.md) | 서피스에 점을 추가합니다. |
| [`SURFACEDELETEPOINT`](../commands/SURFACEDELETEPOINT.md) | 서피스의 점을 삭제합니다. |
| [`SURFACESWAPEDGE`](../commands/SURFACESWAPEDGE.md) | 서피스의 모서리를 바꿉니다. |
| [`SURFACERAISE`](../commands/SURFACERAISE.md) | 서피스 전체를 올리거나 내립니다. |
| [`SURFACEBOUNDEDVOLUME`](../commands/SURFACEBOUNDEDVOLUME.md) | 닫힌 폴리라인 안의 절토, 성토, 순 토량을 보고합니다. |
| [`SURFACESMOOTH`](../commands/SURFACESMOOTH.md) | 서피스를 부드럽게 만든 사본을 추가합니다. |
| [`SURFACESIMPLIFY`](../commands/SURFACESIMPLIFY.md) | 점의 수를 줄인 서피스 사본을 추가합니다. |
| **Traverse**(트래버스) 목록 | |
| [`TRAVERSEEDITOR`](../commands/TRAVERSEEDITOR.md) | 트래버스를 한 행씩 입력하고 그립니다. |
| [`TRAVERSEADJUSTMENT`](../commands/TRAVERSEADJUSTMENT.md) | 저장된 트래버스를 폐합되도록 조정합니다. |
| [`CREATESITE`](../commands/CREATESITE.md) | 빈 사이트를 만듭니다. |
| [`CREATESURVEYFIGURE`](../commands/CREATESURVEYFIGURE.md) | 닫힌 폴리라인으로 측량 피겨를 만듭니다. |

### 서피스의 모양

서피스를 선택하고 [`PROPERTIES`](../commands/PROPERTIES.md)를 엽니다:

- **Style**(스타일)에는 도면의 서피스 스타일이 나열됩니다. **Triangles**(삼각형), **Border**(테두리), **Contours**(등고선)은 평면에서 스타일의 해당 부분을 표시하거나 숨깁니다.
- **Minor contour interval**(주곡선 간격)과 **Major contour interval**(계곡선 간격)은 등고선 사이의 높이를 도면 단위로 설정합니다. 계곡선 간격은 주곡선 간격의 정수배입니다. 새 주곡선 간격으로 계곡선 간격이 나누어떨어지지 않으면 계곡선 간격은 주곡선 간격의 다섯 배가 됩니다.
- 서피스는 스타일을 공유하므로, 변경하면 스타일이 같은 모든 서피스에 나타나며 명령행에 그 사실이 표시됩니다. 서피스 하나만 변경하려면 먼저 **Style** 목록에서 **\<Copy of this style for this surface>**(이 서피스용 스타일 사본)을 선택합니다.

## 설계

| 명령 | 기능 |
|---|---|
| **Parcel**(필지) 목록 | |
| [`CREATEPARCELBYLAYOUT`](../commands/CREATEPARCELBYLAYOUT.md) | **Parcel Creation Tools**(필지 만들기 도구): 필지 경계선을 그리고 필지를 분할, 결합, 편집합니다. |
| [`CREATEPARCELFROMOBJECTS`](../commands/CREATEPARCELFROMOBJECTS.md) | 선, 호, 폴리라인을 필지 경계선과 필지로 변환합니다. |
| [`CREATEPARCELROW`](../commands/CREATEPARCELROW.md) | 선형을 따라 도로 용지(right of way) 필지를 만듭니다. |
| [`ADDPARCELTABLE`](../commands/ADDPARCELTABLE.md) | 필지 면적표를 배치합니다. |
| **Feature Line**(피처 라인) 목록 | |
| [`DRAWFEATURELINE`](../commands/DRAWFEATURELINE.md) | 경사와 표고를 지정하면서 피처 라인을 점별로 그립니다. |
| [`CREATEFEATURELINES`](../commands/CREATEFEATURELINES.md) | 선, 호, 폴리라인을 피처 라인으로 변환합니다. |
| [`CREATEFEATURELINEFROMALIGN`](../commands/CREATEFEATURELINEFROMALIGN.md) | 선형과 그 종단을 따라 피처 라인을 만듭니다. |
| [`FEATURELINESFROMCORRIDOR`](../commands/FEATURELINESFROMCORRIDOR.md) | 코리더에서 피처 라인을 추출합니다. |
| [`OFFSETFEATURE`](../commands/OFFSETFEATURE.md) | 다른 피처 라인을 간격띄우기하고 높이거나 낮춘 피처 라인을 만듭니다. |
| [`CREATEALIGNMENT`](../commands/CREATEALIGNMENT.md) | 선 또는 폴리라인으로 선형을 만듭니다. |
| [`CREATEOFFSETALIGNMENT`](../commands/CREATEOFFSETALIGNMENT.md) | 다른 선형을 일정한 거리로 따라가는 선형을 만듭니다. |
| [`ADDDESIGNSPEEDS`](../commands/ADDDESIGNSPEEDS.md) | 선형에 설계 속도를 추가합니다. |
| [`ADDSTATIONEQUATIONS`](../commands/ADDSTATIONEQUATIONS.md) | 선형에 측점 방정식을 추가합니다. |
| [`ADDSUPERELEVATION`](../commands/ADDSUPERELEVATION.md) | 선형의 곡선에 편경사를 추가합니다. |
| [`CREATEPROFILE`](../commands/CREATEPROFILE.md) | PVI로 계획 종단을 만듭니다. |
| [`CREATESURFACEPROFILE`](../commands/CREATESURFACEPROFILE.md) | 서피스에서 샘플링한 종단을 만듭니다. |
| [`CREATEOFFSETPROFILE`](../commands/CREATEOFFSETPROFILE.md) | 간격띄우기 선형의 종단을 만듭니다. |
| [`CREATEPROFILEVIEW`](../commands/CREATEPROFILEVIEW.md) | 선형의 종단 뷰를 만듭니다. |
| [`EDITPROFILEGEOMETRY`](../commands/EDITPROFILEGEOMETRY.md) | 종단 뷰에서 종단의 PVI를 이동합니다. |
| [`EDITALIGNMENTGEOMETRY`](../commands/EDITALIGNMENTGEOMETRY.md) | 선형의 PI를 이동합니다. |
| [`EDITFEATURELINE`](../commands/EDITFEATURELINE.md) | 피처 라인의 점을 삽입하거나, 설정하거나, 삭제합니다. |
| [`CREATEASSEMBLY`](../commands/CREATEASSEMBLY.md) | 도로 어셈블리를 만듭니다. |
| [`CREATECORRIDOR`](../commands/CREATECORRIDOR.md) | 선형을 따라 어셈블리로 코리더를 만듭니다. |
| [`REBUILDCORRIDOR`](../commands/REBUILDCORRIDOR.md) | 코리더를 다시 계산하고 그립니다. |
| [`EDITCORRIDORPROPERTIES`](../commands/EDITCORRIDORPROPERTIES.md) | 코리더의 구간, 어셈블리 적용 간격, 대상을 변경합니다. |
| [`VIEWEDITCORRIDORSECTION`](../commands/VIEWEDITCORRIDORSECTION.md) | 코리더의 횡단면을 측점별로 표시합니다. |
| [`CREATESAMPLELINES`](../commands/CREATESAMPLELINES.md) | 선형을 따라 단면 검토선을 만듭니다. |
| [`CREATESECTIONVIEWS`](../commands/CREATESECTIONVIEWS.md) | 단면 검토선 그룹의 횡단 뷰를 만듭니다. |
| [`CREATEINTERSECTION`](../commands/CREATEINTERSECTION.md) | 두 선형의 교차로를 만듭니다. |
| [`CREATECURBRETURN`](../commands/CREATECURBRETURN.md) | 두 도로 사이의 가각을 만듭니다. |
| [`CREATEMASSHAULLINE`](../commands/CREATEMASSHAULLINE.md) | 단면 검토선 그룹의 토적곡선을 만듭니다. |
| [`ADDALIGNMENTLABELGROUP`](../commands/ADDALIGNMENTLABELGROUP.md) | 선형을 따라 측점 레이블 또는 형상 점 레이블을 추가합니다. |
| [`ADDPROFILELABELGROUP`](../commands/ADDPROFILELABELGROUP.md) | 뷰에 있는 종단에 측점 레이블 또는 곡선 레이블을 추가합니다. |
| [`ADDSECTIONBAND`](../commands/ADDSECTIONBAND.md) | 횡단 뷰 아래에 데이터 밴드를 추가합니다. |
| [`ADDSEGMENTLABEL`](../commands/ADDSEGMENTLABEL.md) | 피처 라인에 세그먼트 레이블을 추가합니다. |
| [`ADDPARCELSEGMENTLABEL`](../commands/ADDPARCELSEGMENTLABEL.md) | 필지 경계선의 세그먼트에 레이블을 추가합니다. |
| [`CREATEGRADINGGROUP`](../commands/CREATEGRADINGGROUP.md) | 정지 그룹을 만듭니다. |

## 관망

| 명령 | 기능 |
|---|---|
| [`CREATEPIPENETWORK`](../commands/CREATEPIPENETWORK.md) | 구조물과 관으로 이루어진 중력식 관망을 만듭니다. |
| [`CREATEPRESSURENETWORK`](../commands/CREATEPRESSURENETWORK.md) | 관으로 이루어진 압력 관망을 만듭니다. |
| [`ADDPRESSUREPART`](../commands/ADDPRESSUREPART.md) | 압력 관망에 이음관 또는 부속 시설을 추가합니다. |
| [`ADDNETWORKPARTPLANLABEL`](../commands/ADDNETWORKPARTPLANLABEL.md) | 평면도에서 관과 구조물에 레이블을 붙입니다. |
| [`ADDSPANNINGPIPEPLANLABEL`](../commands/ADDSPANNINGPIPEPLANLABEL.md) | 여러 관에 걸치는 레이블을 추가합니다. |
| [`ADDNETWORKPARTPROFLABEL`](../commands/ADDNETWORKPARTPROFLABEL.md) | 종단 뷰에서 관과 구조물에 레이블을 붙입니다. |

## 적합성

| 명령 | 기능 |
|---|---|
| [`CONFORMSURFACE`](../commands/CONFORMSURFACE.md) | 실측점을 설계 서피스와 비교하여 검사합니다. |
| [`CONFORMSTRING`](../commands/CONFORMSTRING.md) | 실측점을 설계 스트링과 비교하여 검사합니다. |
| [`CONFORMDRAINAGE`](../commands/CONFORMDRAINAGE.md) | 실측한 관과 집수정을 설계와 비교하여 검사합니다. |
| [`CONFORMPOINT`](../commands/CONFORMPOINT.md) | 실측점을 설계점과 비교하여 검사합니다. |

## 머신 컨트롤

| 명령 | 기능 |
|---|---|
| [`MCEXPORT`](../commands/MCEXPORT.md) | 머신 컨트롤용으로 서피스와 3D 선을 LandXML과 DXF로 기록합니다. |

## 함께 보기

- [리본 레퍼런스](Ribbon-Reference.md#토목civil)
- [명령어 레퍼런스](../commands/README.md)
- 포인트 클라우드 부착은 [참조와 언더레이](References-and-Underlays.md)를 참고하십시오
