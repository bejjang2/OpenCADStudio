# 리본 레퍼런스

리본의 모든 탭과 패널을 화면에 나오는 순서대로, 그 안의 명령과 함께 정리했습니다. 명령을 클릭하면 해당 페이지로 이동합니다. 화살표가 있는 버튼은 관련 도구 목록을 열며, 마지막으로 사용한 도구가 그 버튼이 됩니다.

상황에 따라서만 나타나는 탭도 있습니다. **Block Editor**(블록 편집기)는 블록을 편집하는 동안, **Table Cell**(표 셀)은 표 셀을 선택한 동안 나타납니다. 플러그인은 자체 탭을 추가할 수 있고, `CUI`는 직접 만든 패널이 들어가는 **My Tools**(내 도구) 탭을 추가합니다.

## 그리기(Draw)

![그리기 탭](../../../wiki/images/screens/ribbon-draw.png)

| 패널 | 명령 |
|---|---|
| Draw(그리기) | [`LINE`](../commands/LINE.md) · [`PLINE`](../commands/PLINE.md) · [`CIRCLE`](../commands/CIRCLE.md) 목록 · [`ARC`](../commands/ARC.md) 목록 · [`RECTANG`](../commands/RECTANG.md) / [`POLYGON`](../commands/POLYGON.md) 목록 · [`ELLIPSE`](../commands/ELLIPSE.md) 목록 · [`HATCH`](../commands/HATCH.md) 목록. 확장 영역에는 점, 스플라인, 구성선, 광선, 영역(REGION), 가리기(WIPEOUT), 구름형 수정 기호, 도넛 등이 더 있습니다. |
| Modify(수정) | [`MOVE`](../commands/MOVE.md) · [`COPY`](../commands/COPY.md) · [`STRETCH`](../commands/STRETCH.md) · [`ROTATE`](../commands/ROTATE.md) · [`MIRROR`](../commands/MIRROR.md) · [`SCALE`](../commands/SCALE.md) · [`TRIM`](../commands/TRIM.md) / [`EXTEND`](../commands/EXTEND.md) · [`FILLET`](../commands/FILLET.md) / [`CHAMFER`](../commands/CHAMFER.md) · [`ARRAY`](../commands/ARRAY.md) 목록 · [`ERASE`](../commands/ERASE.md) · [`EXPLODE`](../commands/EXPLODE.md) · [`OFFSET`](../commands/OFFSET.md). 확장 영역에는 끊기, 결합, 길이 조정, 정렬, 그리기 순서와 폴리라인 및 스플라인 편집기가 더 있습니다. |
| Annotation(주석) | [`MTEXT`](../commands/MTEXT.md) / [`TEXT`](../commands/TEXT.md) · [`DIMLINEAR`](../commands/DIMLINEAR.md)와 그 밖의 치수 · [`MLEADER`](../commands/MLEADER.md) / [`LEADER`](../commands/LEADER.md) |
| Layers(레이어) | [`LAYERS`](../commands/LAYERS.md) · 레이어 목록 · [`LAYOFF`](../commands/LAYOFF.md) · [`LAYFRZ`](../commands/LAYFRZ.md) · [`LAYLCK`](../commands/LAYLCK.md) · [`LAYMCUR`](../commands/LAYMCUR.md) · [`LAYISO`](../commands/LAYISO.md) · [`LAYWALK`](../commands/LAYWALK.md) · [`LAYON`](../commands/LAYON.md) · [`LAYTHW`](../commands/LAYTHW.md) · [`LAYULK`](../commands/LAYULK.md) · [`LAYMCH`](../commands/LAYMCH.md) · [`LAYUNISO`](../commands/LAYUNISO.md) · [`LAYERSTATE`](../commands/LAYERSTATE.md) |
| Block(블록) | [`BLOCK`](../commands/BLOCK.md) · [`BEDIT`](../commands/BEDIT.md) · [`ATTEDIT`](../commands/ATTEDIT.md) |
| Properties(특성) | [`MATCHPROP`](../commands/MATCHPROP.md) · 새 객체의 색상, 선종류, 선가중치, 투명도 |
| Groups(그룹) | [`GROUP`](../commands/GROUP.md) · [`UNGROUP`](../commands/UNGROUP.md) |
| Clipboard(클립보드) | [`PASTECLIP`](../commands/PASTECLIP.md) 목록 · [`COPYCLIP`](../commands/COPYCLIP.md) · [`CUTCLIP`](../commands/CUTCLIP.md) |
| Measurement(측정) | [`DIST`](../commands/DIST.md) · [`MEASURERADIUS`](../commands/MEASURERADIUS.md) · [`MEASUREANGLE`](../commands/MEASUREANGLE.md) · [`AREA`](../commands/AREA.md) |

## 파라메트릭(Parametric)

![파라메트릭 탭](../../../wiki/images/screens/ribbon-parametric.png)

| 패널 | 명령 |
|---|---|
| Geometric(기하 구속) | [`GCCOINCIDENT`](../commands/GCCOINCIDENT.md) · [`GCPARALLEL`](../commands/GCPARALLEL.md) · [`GCTANGENT`](../commands/GCTANGENT.md) · [`GCCOLLINEAR`](../commands/GCCOLLINEAR.md) · [`GCPERPENDICULAR`](../commands/GCPERPENDICULAR.md) · [`GCCONCENTRIC`](../commands/GCCONCENTRIC.md) · [`GCHORIZONTAL`](../commands/GCHORIZONTAL.md) · [`GCSYMMETRIC`](../commands/GCSYMMETRIC.md) · [`GCFIX`](../commands/GCFIX.md) · [`GCVERTICAL`](../commands/GCVERTICAL.md) · [`GCEQUAL`](../commands/GCEQUAL.md) · 구속조건 막대 표시 및 숨기기 · [`AUTOCONSTRAIN`](../commands/AUTOCONSTRAIN.md) |
| Dimensional(치수 구속) | [`DCLINEAR`](../commands/DCLINEAR.md) 목록 ([`DCHORIZONTAL`](../commands/DCHORIZONTAL.md), [`DCVERTICAL`](../commands/DCVERTICAL.md), [`DCALIGNED`](../commands/DCALIGNED.md), [`DCANGULAR`](../commands/DCANGULAR.md), [`DCRADIUS`](../commands/DCRADIUS.md), [`DCDIAMETER`](../commands/DCDIAMETER.md)) · [`DCCONVERT`](../commands/DCCONVERT.md) · 치수 구속조건 표시 및 숨기기 |
| Manage(관리) | [`DELCONSTRAINT`](../commands/DELCONSTRAINT.md) · [`PARAMETERS`](../commands/PARAMETERS.md) · [`CONSTRAINTSETTINGS`](../commands/CONSTRAINTSETTINGS.md) |

## 모델(Model)

![모델 탭](../../../wiki/images/screens/ribbon-model.png)

| 패널 | 명령 |
|---|---|
| Create(작성) | [`BOX`](../commands/BOX.md) 목록 ([`CYLINDER`](../commands/CYLINDER.md), [`CONE`](../commands/CONE.md), [`SPHERE`](../commands/SPHERE.md), [`PYRAMID`](../commands/PYRAMID.md), [`WEDGE`](../commands/WEDGE.md), [`TORUS`](../commands/TORUS.md), [`POLYSOLID`](../commands/POLYSOLID.md)) · [`EXTRUDE`](../commands/EXTRUDE.md) · [`REVOLVE`](../commands/REVOLVE.md) · [`LOFT`](../commands/LOFT.md) · [`SWEEP`](../commands/SWEEP.md) · [`PRESSPULL`](../commands/PRESSPULL.md) |
| Boolean(부울) | [`UNION`](../commands/UNION.md) · [`SUBTRACT`](../commands/SUBTRACT.md) · [`INTERSECT`](../commands/INTERSECT.md) |
| Edges(모서리) | [`FILLETEDGE`](../commands/FILLETEDGE.md) · [`CHAMFEREDGE`](../commands/CHAMFEREDGE.md) · [`SHELL`](../commands/SHELL.md) |
| Section(단면) | [`SECTIONPLANE`](../commands/SECTIONPLANE.md) · [`SECTION`](../commands/SECTION.md) · [`SECTIONCULL`](../commands/SECTIONCULL.md) · [`FLATSHOT`](../commands/FLATSHOT.md) |

## 삽입(Insert)

![삽입 탭](../../../wiki/images/screens/ribbon-insert.png)

| 패널 | 명령 |
|---|---|
| Block(블록) | [`INSERT`](../commands/INSERT.md) · [`ATTEDIT`](../commands/ATTEDIT.md) 목록 · 속성 표시 목록 ([`ATTDISP`](../sysvars/ATTDISP.md)) |
| Block Definition(블록 정의) | [`BLOCK`](../commands/BLOCK.md) · [`WBLOCK`](../commands/WBLOCK.md) · [`ATTDEF`](../commands/ATTDEF.md) · [`ATTMAN`](../commands/ATTMAN.md) · [`BEDIT`](../commands/BEDIT.md) |
| Reference(참조) | [`XATTACH`](../commands/XATTACH.md) · [`ATTACH`](../commands/ATTACH.md) 목록 · [`PDFATTACH`](../commands/PDFATTACH.md) · [`XCLIP`](../commands/XCLIP.md) · [`ADJUST`](../commands/ADJUST.md) · 언더레이 레이어 ([`UNDERLAY`](../commands/UNDERLAY.md)) · 프레임 목록 ([`FRAME`](../sysvars/FRAME.md)) · 언더레이 스냅 목록 |
| Import(가져오기) | [`IMPORT`](../commands/IMPORT.md) · [`PDFSHXTEXT`](../commands/PDFSHXTEXT.md) · [`TXT2MTXT`](../commands/TXT2MTXT.md) |
| Data(데이터) | [`FIELD`](../commands/FIELD.md) · [`UPDATEFIELD`](../commands/UPDATEFIELD.md) · [`INSERTOBJ`](../commands/INSERTOBJ.md) · [`HYPERLINK`](../commands/HYPERLINK.md) |
| Linking & Extraction(연결 및 추출) | [`DATALINK`](../commands/DATALINK.md) · [`DATAEXTRACTION`](../commands/DATAEXTRACTION.md) |
| Content(콘텐츠) | [`CONTENTBROWSER`](../commands/CONTENTBROWSER.md) · [`ADCENTER`](../commands/ADCENTER.md) (현재는 둘 다 도면의 블록과 레이어를 명령행에 나열합니다) |

## 주석(Annotate)

![주석 탭](../../../wiki/images/screens/ribbon-annotate.png)

| 패널 | 명령 |
|---|---|
| Text(문자) | [`MTEXT`](../commands/MTEXT.md) / [`TEXT`](../commands/TEXT.md) · [`SPELL`](../commands/SPELL.md) · [`TEXTALIGN`](../commands/TEXTALIGN.md) · [`JUSTIFYTEXT`](../commands/JUSTIFYTEXT.md) · 문자 스타일 목록 |
| Dimensions(치수) | [`DIM`](../commands/DIM.md) · 치수 스타일 목록 · [`DIMBREAK`](../commands/DIMBREAK.md) · [`DIMSPACE`](../commands/DIMSPACE.md) · [`DIMJOGLINE`](../commands/DIMJOGLINE.md) · [`DIMINSPECT`](../commands/DIMINSPECT.md) · 현재 스타일 적용 · [`DIMREASSOCIATE`](../commands/DIMREASSOCIATE.md) · 치수 유형 목록 · [`QDIM`](../commands/QDIM.md) · [`DIMCONTINUE`](../commands/DIMCONTINUE.md) / [`DIMBASELINE`](../commands/DIMBASELINE.md) |
| Centerlines(중심선) | [`CENTERMARK`](../commands/CENTERMARK.md) · [`CENTERLINE`](../commands/CENTERLINE.md) |
| Symbols(기호) | [`SURFSYM`](../commands/SURFSYM.md) · [`WELDSYM`](../commands/WELDSYM.md) · [`POWERDIM`](../commands/POWERDIM.md) |
| Leaders(지시선) | [`MLEADER`](../commands/MLEADER.md) · 다중지시선 스타일 목록 · 지시선 추가, 제거, 정렬, 수집 |
| Tables(표) | [`TABLE`](../commands/TABLE.md) · 표 스타일 목록 · [`DATAEXTRACTION`](../commands/DATAEXTRACTION.md) · [`DATALINK`](../commands/DATALINK.md) |
| Markup(마크업) | [`WIPEOUT`](../commands/WIPEOUT.md) · [`REVCLOUD`](../commands/REVCLOUD.md) 목록 · [`REVIEWNOTE`](../commands/REVIEWNOTE.md) · [`KEYNOTE`](../commands/KEYNOTE.md) |
| Annotation Scaling(주석 축척) | 현재 주석 축척 · [`SCALELISTEDIT`](../commands/SCALELISTEDIT.md) · [`OBJECTSCALE`](../commands/OBJECTSCALE.md) · [`ANNORESET`](../commands/ANNORESET.md) |

## 보기(View)

![보기 탭](../../../wiki/images/screens/ribbon-view.png)

| 패널 | 명령 |
|---|---|
| Viewport Tools(뷰포트 도구) | [`UCSICON`](../commands/UCSICON.md) · [`NAVVCUBE`](../commands/NAVVCUBE.md) |
| Navigate(탐색) | [`ZOOM`](../commands/ZOOM.md) (범위, 윈도우, 확대, 축소) · [`PAN`](../commands/PAN.md) · [`3DORBIT`](../commands/3DORBIT.md) |
| Model Viewports(모델 뷰포트) | [`VPORTS`](../commands/VPORTS.md) 배열과 명명된 구성 · [`VPJOIN`](../commands/VPJOIN.md) · 복원 · 활성 뷰포트 강조 표시 |
| Preset(사전 설정) | 평면도 · 정면도 · 우측면도 · 등각투영 ([`VIEW`](../commands/VIEW.md)) |
| Palettes(팔레트) | [`TOOLPALETTES`](../commands/TOOLPALETTES.md) · [`PROPERTIES`](../commands/PROPERTIES.md) · [`COUNTLIST`](../commands/COUNTLIST.md) · [`GRAPHICATTRIBUTES`](../commands/GRAPHICATTRIBUTES.md) · [`SHEETSET`](../commands/SHEETSET.md) |
| Interface(인터페이스) | [`FILETAB`](../sysvars/FILETAB.md) · 배치 탭 · [`HORIZONTAL`](../commands/HORIZONTAL.md) · [`VERTICAL`](../commands/VERTICAL.md) · [`CASCADE`](../commands/CASCADE.md) |
| Plot(플롯) | [`PAGESETUP`](../commands/PAGESETUP.md) |

## 관리(Manage)

![관리 탭](../../../wiki/images/screens/ribbon-manage.png)

| 패널 | 명령 |
|---|---|
| Customization(사용자화) | [`CUI`](../commands/CUI.md) · [`TOOLPALETTES`](../commands/TOOLPALETTES.md) · [`CUIIMPORT`](../commands/CUIIMPORT.md) · [`CUIEXPORT`](../commands/CUIEXPORT.md) · [`ALIASEDIT`](../commands/ALIASEDIT.md) |
| Cleanup(정리) | [`FINDNONPURGEABLE`](../commands/FINDNONPURGEABLE.md) · [`PURGE`](../commands/PURGE.md) · [`OVERKILL`](../commands/OVERKILL.md) · [`AUDIT`](../commands/AUDIT.md) |
| Application(응용프로그램) | [`OPTIONS`](../commands/OPTIONS.md) · [`ABOUT`](../commands/ABOUT.md) |

## 배치(Layout)

시트 배치가 활성 상태일 때 표시됩니다.

| 패널 | 명령 |
|---|---|
| Viewport(뷰포트) | [`MVIEW`](../commands/MVIEW.md) |
| Plot(플롯) | [`PAGESETUP`](../commands/PAGESETUP.md) · [`PRINTALL`](../commands/PRINTALL.md) |

## 토목(Civil)

측량점, 서피스, 선형, 종단, 코리더, 필지, 관망을 다루는 도구입니다. 객체와 작업 순서는 [토목](Civil.md)에서 설명합니다.

| 패널 | 명령 |
|---|---|
| Create Ground Data(지반 데이터 작성) | [`CREATEPOINTS`](../commands/CREATEPOINTS.md) 메뉴 · [`CREATEPOINTGROUP`](../commands/CREATEPOINTGROUP.md) · [`CREATEPOINTLABELSTYLE`](../commands/CREATEPOINTLABELSTYLE.md) · Surfaces(서피스) 목록 ([`CREATESURFACE`](../commands/CREATESURFACE.md), [`-CREATESURFACE`](../commands/CREATESURFACE.md), [`CREATESURFACEGRIDFROMDEM`](../commands/CREATESURFACEGRIDFROMDEM.md), [`SURFACEFROMPOINTCLOUD`](../commands/SURFACEFROMPOINTCLOUD.md), [`CREATEDETACHEDGRADINGSURF`](../commands/CREATEDETACHEDGRADINGSURF.md), [`CORRIDOREXTRACTSURFACES`](../commands/CORRIDOREXTRACTSURFACES.md), [`SURFACETIE`](../commands/SURFACETIE.md), [`CREATECROPSURFACE`](../commands/CREATECROPSURFACE.md), [`SURFACEINTERSECT`](../commands/SURFACEINTERSECT.md), [`WATERDROP`](../commands/WATERDROP.md), [`SURFACEWATERSHEDS`](../commands/SURFACEWATERSHEDS.md), [`SURFACECATCHMENT`](../commands/SURFACECATCHMENT.md), [`SURFACESLOPEBANDS`](../commands/SURFACESLOPEBANDS.md), [`SURFACEELEVATIONBANDS`](../commands/SURFACEELEVATIONBANDS.md), [`SURFACEASPECTS`](../commands/SURFACEASPECTS.md), [`SURFACESLOPEARROWS`](../commands/SURFACESLOPEARROWS.md), [`SURFACEEXTRACT`](../commands/SURFACEEXTRACT.md), [`SURFACEDRAPE`](../commands/SURFACEDRAPE.md), [`ADDSURFACEBREAKLINES`](../commands/ADDSURFACEBREAKLINES.md), [`ADDSURFACEBOUNDARIES`](../commands/ADDSURFACEBOUNDARIES.md), [`SURFACEADDPOINT`](../commands/SURFACEADDPOINT.md), [`SURFACEDELETEPOINT`](../commands/SURFACEDELETEPOINT.md), [`SURFACESWAPEDGE`](../commands/SURFACESWAPEDGE.md), [`SURFACERAISE`](../commands/SURFACERAISE.md), [`SURFACEBOUNDEDVOLUME`](../commands/SURFACEBOUNDEDVOLUME.md), [`SURFACESMOOTH`](../commands/SURFACESMOOTH.md), [`SURFACESIMPLIFY`](../commands/SURFACESIMPLIFY.md). Create Surface from TIN(TIN에서 서피스 작성)과 Create Surface from GIS Data(GIS 데이터에서 서피스 작성)는 목록에 있지만 아직 사용할 수 없습니다) · Traverse(트래버스) 목록 ([`TRAVERSEEDITOR`](../commands/TRAVERSEEDITOR.md), [`TRAVERSEADJUSTMENT`](../commands/TRAVERSEADJUSTMENT.md)) · [`CREATESITE`](../commands/CREATESITE.md) · [`CREATESURVEYFIGURE`](../commands/CREATESURVEYFIGURE.md) |
| Design(설계) | Parcel(필지) 목록 ([`CREATEPARCELBYLAYOUT`](../commands/CREATEPARCELBYLAYOUT.md), [`CREATEPARCELFROMOBJECTS`](../commands/CREATEPARCELFROMOBJECTS.md), [`CREATEPARCELROW`](../commands/CREATEPARCELROW.md), [`ADDPARCELTABLE`](../commands/ADDPARCELTABLE.md)) · Feature Line(피처 라인) 목록 ([`DRAWFEATURELINE`](../commands/DRAWFEATURELINE.md), [`CREATEFEATURELINES`](../commands/CREATEFEATURELINES.md), [`CREATEFEATURELINEFROMALIGN`](../commands/CREATEFEATURELINEFROMALIGN.md), [`FEATURELINESFROMCORRIDOR`](../commands/FEATURELINESFROMCORRIDOR.md), [`OFFSETFEATURE`](../commands/OFFSETFEATURE.md)) · [`CREATEALIGNMENT`](../commands/CREATEALIGNMENT.md) · [`CREATEOFFSETALIGNMENT`](../commands/CREATEOFFSETALIGNMENT.md) · [`ADDDESIGNSPEEDS`](../commands/ADDDESIGNSPEEDS.md) · [`ADDSTATIONEQUATIONS`](../commands/ADDSTATIONEQUATIONS.md) · [`ADDSUPERELEVATION`](../commands/ADDSUPERELEVATION.md) · [`CREATEPROFILE`](../commands/CREATEPROFILE.md) · [`CREATESURFACEPROFILE`](../commands/CREATESURFACEPROFILE.md) · [`CREATEOFFSETPROFILE`](../commands/CREATEOFFSETPROFILE.md) · [`CREATEPROFILEVIEW`](../commands/CREATEPROFILEVIEW.md) · [`EDITPROFILEGEOMETRY`](../commands/EDITPROFILEGEOMETRY.md) · [`EDITALIGNMENTGEOMETRY`](../commands/EDITALIGNMENTGEOMETRY.md) · [`EDITFEATURELINE`](../commands/EDITFEATURELINE.md) · [`CREATEASSEMBLY`](../commands/CREATEASSEMBLY.md) · [`CREATECORRIDOR`](../commands/CREATECORRIDOR.md) · [`REBUILDCORRIDOR`](../commands/REBUILDCORRIDOR.md), [`EDITCORRIDORPROPERTIES`](../commands/EDITCORRIDORPROPERTIES.md), [`VIEWEDITCORRIDORSECTION`](../commands/VIEWEDITCORRIDORSECTION.md) · [`CREATESAMPLELINES`](../commands/CREATESAMPLELINES.md) · [`CREATESECTIONVIEWS`](../commands/CREATESECTIONVIEWS.md) · [`CREATEINTERSECTION`](../commands/CREATEINTERSECTION.md) · [`CREATECURBRETURN`](../commands/CREATECURBRETURN.md) · [`SWEPTPATH`](../commands/SWEPTPATH.md) · [`CREATEMASSHAULLINE`](../commands/CREATEMASSHAULLINE.md) · [`ADDALIGNMENTLABELGROUP`](../commands/ADDALIGNMENTLABELGROUP.md) · [`ADDPROFILELABELGROUP`](../commands/ADDPROFILELABELGROUP.md) · [`ADDSECTIONBAND`](../commands/ADDSECTIONBAND.md) · [`ADDSEGMENTLABEL`](../commands/ADDSEGMENTLABEL.md) · [`ADDPARCELSEGMENTLABEL`](../commands/ADDPARCELSEGMENTLABEL.md) · [`CREATEGRADINGGROUP`](../commands/CREATEGRADINGGROUP.md) |
| Networks(관망) | [`CREATEPIPENETWORK`](../commands/CREATEPIPENETWORK.md) · [`CREATEPRESSURENETWORK`](../commands/CREATEPRESSURENETWORK.md) · [`ADDPRESSUREPART`](../commands/ADDPRESSUREPART.md) · [`ADDNETWORKPARTPLANLABEL`](../commands/ADDNETWORKPARTPLANLABEL.md) · [`ADDSPANNINGPIPEPLANLABEL`](../commands/ADDSPANNINGPIPEPLANLABEL.md) · [`ADDNETWORKPARTPROFLABEL`](../commands/ADDNETWORKPARTPROFLABEL.md) |
| Conformance(적합성) | [`CONFORMSURFACE`](../commands/CONFORMSURFACE.md) · [`CONFORMSTRING`](../commands/CONFORMSTRING.md) · [`CONFORMDRAINAGE`](../commands/CONFORMDRAINAGE.md) · [`CONFORMPOINT`](../commands/CONFORMPOINT.md) |
| Machine Control(머신 컨트롤) | [`MCEXPORT`](../commands/MCEXPORT.md) |
