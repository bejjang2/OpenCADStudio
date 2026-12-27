---
summary: 부착된 포인트 클라우드의 점으로 TIN 서피스를 만듭니다. 클라우드 전체를 쓰거나 윈도우, 다각형, 닫힌 폴리라인 안의 부분만 쓸 수 있습니다.
related: CREATESURFACE, POINTCLOUDATTACH, CREATESURFACEGRIDFROMDEM, POINTCLOUDCLASSIFY
---

## 사용법
1. `Select a point cloud or [Window/polyGon/polyLIne]`: 포인트 클라우드를 선택하거나, 영역의 윤곽을 지정할 방법을 선택합니다.
   - **Window**(윈도우): `Specify first corner point`, `Specify other corner point`.
   - **polyGon**(다각형): 모서리를 지정합니다(`Specify next polygon point or [Undo/Close]`). 세 점을 지정한 뒤 Enter 키 또는 **Close**(닫기)로 끝냅니다.
   - **polyLIne**(폴리라인): `Select closed polyline or [Point cloud/Window/polyGon]`. 열린 폴리라인은 거부됩니다.
2. 찾은 점과 함께 **Create TIN Surface from Point Cloud**(포인트 클라우드에서 TIN 서피스 작성) 창이 열립니다.
   - **Information**(정보): 서피스의 이름(옆의 버튼은 이름 템플릿을 엽니다), 설명, 스타일, 렌더 재질입니다. 서피스 레이어가 표시됩니다.
   - **Point Cloud Selection**(포인트 클라우드 선택): 선택마다 한 행씩 클라우드 이름, 선택된 점의 수, 가져올 비율(%), **Distance Between Points**(점 간 거리)가 표시됩니다. 더 큰 거리를 입력하면 점을 솎아 냅니다. **Add point cloud**(포인트 클라우드 추가)와 **Add area**(영역 추가)는 선택을 더하고, **Remove**(제거)는 선택한 행을 뺍니다.
   - **Non-Ground Point Filtering**(비지면 점 필터링): **No filter**(필터 없음)은 모든 점을 유지합니다. **Ground points only**(지면 점만)은 지면 점(분류 2)만 유지합니다. 이 옵션은 클라우드에 분류가 있을 때, 즉 LAS 파일에 분류가 있거나 [`POINTCLOUDCLASSIFY`](POINTCLOUDCLASSIFY.md)로 분류를 찾았을 때 사용할 수 있습니다. Planar average(평면 평균)과 Kriging(크리깅)은 표시되지만 사용할 수 없습니다.
3. **OK**(확인)을 누릅니다.

## 참고
- 지리 참조되지 않은 상태로 부착된 클라우드([`POINTCLOUDATTACH`](POINTCLOUDATTACH.md))는 경고에 이름이 표시됩니다. 표고와 위치가 측량 값과 다르기 때문입니다.
- 서피스는 솎아 낸 뒤 선택에 남은 모든 점으로 만듭니다. 합계는 목록 아래에 표시됩니다.
- 선택은 클라우드의 가장 조밀한 점 간격에서 시작하므로 모든 점이 유지됩니다.
- `CREATESURFACEFROMPOINTCLOUD`는 같은 명령을 실행합니다.
