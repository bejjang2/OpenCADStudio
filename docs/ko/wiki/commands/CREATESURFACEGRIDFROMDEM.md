---
summary: DEM 파일(ESRI ASCII 또는 이진 그리드, GeoTIFF 또는 USGS DEM)로 그리드 서피스를 만듭니다.
related: CREATESURFACE, SURFACEFROMPOINTCLOUD, SURFACEEXTRACT
---

## 사용법
1. 명령을 실행하면 **Grid Surface from DEM**(DEM에서 그리드 서피스 만들기) 파일 창이 열립니다.
2. 파일을 선택하고 Open(열기)을 누릅니다. 서피스가 바로 만들어집니다.

## 파일 형식
| 유형 | 참고 |
|---|---|
| ESRI ASCII Grid (`.asc`, `.txt`) | 머리글(`ncols`, `nrows`, 왼쪽 아래 구석 또는 중심, `cellsize`, `nodata_value`)에 따라 읽습니다. 데이터가 없는 셀은 구멍으로 남습니다. |
| ESRI Binary Grid (`.adf`) | 그리드 폴더에 있는 `.adf` 파일 중 아무것이나 선택합니다. 부동 소수점 그리드는 읽고, 정수 그리드는 거부합니다. |
| GeoTIFF (`.tif`) | 픽셀 축척과 연결점(tie point)이 있는 16비트 정수 래스터와 32비트 부동 소수점 래스터를 읽습니다. 다른 픽셀 유형은 거부합니다. 데이터 없음 값은 구멍이 됩니다. |
| USGS DEM (`.dem`) | 파일의 종단이 그리드의 열이 됩니다. |

## 참고
- 서피스의 이름은 `Grid from DEM file <file name>`이고 설명에는 파일의 전체 경로가 들어갑니다. 서피스는 기본 서피스 스타일로 도면의 그리드 서피스 레이어에 놓입니다.
- 파일에 단위가 명시되어 있으면 길이를 도면 단위에 맞게 변환합니다.
- 읽을 수 없는 파일이면 "DEM 파일을 읽을 수 없습니다"라는 메시지와 이유를 표시합니다.
