---
summary: GEODATA에 저장되는 루트 도면의 좌표 참조계(CRS)를 설정합니다.
related: UNITS, DWGUNITS, PDFATTACH
---

## 사용법
1. `GEOGRAPHICLOCATION`을 실행하거나, 편집 메뉴에서 **Geographic Location…**(지리적 위치)를 선택합니다.
2. **EPSG code**(EPSG 코드)(예: `EPSG:5514`)나 **WKT** 좌표계 정의를 입력하거나, EPSG **CoordinateSystem alias**(CoordinateSystem 별칭)이 들어 있는 **MapGuide XML** 정의를 붙여 넣습니다.
3. **OK**(확인)을 클릭합니다. 정의가 잘못되었거나 지원되지 않으면 대화상자가 열린 채로 유지되고 도면은 변경되지 않습니다.

## 참고
- 이 명령은 모델 공간의 `GEODATA` 객체와 DWG/DXF 고유의 소유 관계 연결을 작성하거나 갱신합니다. 대화상자를 다시 열면 문서 CRS를 하나 더 추가하지 않고 그 객체를 편집합니다.
- 기존의 설계점/참조점, 방향, 단위 축척, 그 밖의 GEODATA 메타데이터는 유지됩니다. 변경은 한 번에 실행 취소할 수 있으며 DWG와 DXF에 저장됩니다.
- 메타데이터만 설정합니다. 형상을 이동하거나 재투영하지 않으며(**not**), `INSUNITS`를 변경하거나 좌표를 보고 CRS를 선택하거나 항공 지도를 로드하지도 않습니다.
- PROJ 문자열은 좌표 연산용으로 해석할 수 있지만, EPSG 또는 WKT 메타데이터가 없으면 이 대화상자로 저장할 수 없습니다. MapGuide XML 정의도 읽기 전용 입력으로 받습니다. 이 정의에는 `<Alias type="CoordinateSystem">`이 있어야 하고 그 안의 `<Namespace>EPSG Code</Namespace>`가 EPSG ID를 나타내야 하며, 대화상자는 해당 EPSG 정의를 저장합니다. 도면이 `GEODATA`로 내보내는 XML도 같은 MapGuide 형식을 따르므로 ezdxf 같은 CAD 리더와 호환됩니다. EPSG 별칭이 없는 정의는 명시적으로 실패합니다.
- EPSG:5514는 미터 단위의 **S-JTSK / Krovak East North**를 뜻합니다. 이미 그 좌표계에 있는 도면 좌표는 바뀌지 않으며, 음수 동거/북거 값도 유효합니다. 여기서 산출한 지리 좌표는 S-JTSK 위도/경도이며, 암묵적으로 WGS84가 되는 것은 아닙니다.
- 장면의 CRS는 루트 도면이 제공합니다. 외부 참조에 속한 GEODATA는 따로 선택되지 않습니다.
