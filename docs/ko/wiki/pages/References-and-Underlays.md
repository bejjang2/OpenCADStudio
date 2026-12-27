# 참조와 언더레이

참조는 다른 파일의 내용을 복사하지 않고 도면 안에 표시합니다. 원래 파일은 별개로 유지되며, 파일이 바뀌면 다음에 로드할 때 참조에 그 변경이 나타납니다. 건물 평면도 아래에 까는 부지 계획도, 여러 분야가 함께 쓰는 구조 그리드, 스캔한 측량도, 협력업체에서 받은 PDF 등에 참조를 사용합니다.

<img src="../../../../assets/icons/xclip.svg" width="24" alt=""> **External References**(외부 참조) 팔레트(`EXTERNALREFERENCES`, `ER`)는 도면의 모든 참조를 상태, 유형, 크기, 경로와 함께 나열합니다.

## 부착

`ATTACH`는 모든 종류의 참조를 부착하며, 파일 형식에 맞는 방식을 자동으로 선택합니다. 종류별 전용 명령은 다음과 같습니다.

| 참조 | 명령 | 파일 |
|---|---|---|
| 도면 | `XATTACH` (`XA`) | DWG |
| 이미지 | `IMAGEATTACH` (`IAT`) | 래스터 이미지입니다. 지리참조 파일(지리 태그나 월드 파일이 있는 파일)은 자체 위치에 배치할 수 있습니다. |
| PDF | `PDFATTACH` | PDF 파일의 한 페이지입니다. |
| DWF | `DWFATTACH` | DWF와 DWFx입니다. |
| DGN | `DGNATTACH` | DGN입니다. |
| 포인트 클라우드 | `POINTCLOUDATTACH` | 포인트 클라우드 프로젝트와 스캔(`.rcp`, `.rcs`), LAS 파일(`.las`)입니다. |

부착할 때는 삽입점, 축척, 회전을 설정하거나 화면에서 지정하도록 선택하고, **경로 유형**을 전체 경로, 도면 기준 상대 경로, 경로 없음 중에서 선택합니다.

### 부착과 중첩

도면 참조는 **부착** 또는 **중첩** 방식으로 넣을 수 있습니다. 두 방식 모두 참조된 도면을 표시합니다. 차이는 현재 도면을 다른 도면에서 다시 참조할 때만 나타납니다. 현재 도면 안의 부착은 함께 따라가지만 중첩은 따라가지 않습니다. 혼자만 필요한 배경 도면에는 중첩을 사용합니다.

## 참조 관리

외부 참조 팔레트에서 참조를 마우스 오른쪽 버튼으로 클릭하면 다음 작업을 할 수 있습니다.

| 작업 | 결과 |
|---|---|
| **Reload**(다시 로드) | 파일을 다시 읽어 최신 상태를 표시합니다. |
| **Unload**(언로드) | 참조를 숨기지만 다시 로드할 수 있도록 목록에는 남겨 둡니다. |
| **Detach**(분리) | 도면에서 참조를 제거합니다. |
| **Bind**(결합) | 도면 참조를 블록으로 바꾸어 도면의 영구적인 일부로 만듭니다. |
| **Open**(열기) | 참조된 도면을 엽니다(`XOPEN`). 이미지, PDF, 그 밖의 문서는 컴퓨터에 지정된 프로그램으로 엽니다. 다른 유형의 파일은 프로그램일 수도 있으므로 열지 않습니다. |

찾을 수 없는 파일에는 표시가 붙습니다. 새 경로를 선택하면 다시 찾을 수 있습니다. `XRELOAD`는 명령행에서 참조를 다시 로드합니다.

허용하지 않은 서버에 있는 참조는 찾을 수 없는 파일로 처리됩니다. 서버에 관한 질문은 [파일과 형식](Files-and-Formats.md)을 참고하십시오.

## 자르기(clip)와 조정

| | 명령 | 기능 |
|---|---|---|
| <img src="../../../../assets/icons/xclip.svg" width="24" alt=""> | `CLIP`, `XCLIP` (`XC`) | 직사각형, 다각형 또는 폴리라인 안쪽의 참조만 표시합니다. 자르기를 반전하면 대신 안쪽을 숨길 수 있습니다. |
| <img src="../../../../assets/icons/xclip_remove.svg" width="24" alt=""> | `XCLIP` › Delete(삭제) | 자르기를 제거합니다. |
| <img src="../../../../assets/icons/xadjust.svg" width="24" alt=""> | `ADJUST`, `IMAGEADJUST`, `PDFADJUST` | 이미지와 언더레이의 페이드, 대비, 단색 표시를 설정합니다. |
| <img src="../../../../assets/icons/underlay_frames.svg" width="24" alt=""> | `FRAME`, `IMAGEFRAME`, `PDFFRAME` | 이미지와 언더레이 둘레의 프레임을 표시하거나 숨기고, 프레임을 플롯할지 설정합니다. |
| <img src="../../../../assets/icons/underlay_layers.svg" width="24" alt=""> | `UNDERLAY` › Layers(레이어) | PDF 또는 DGN 언더레이 안의 레이어를 켜고 끕니다. |
| <img src="../../../../assets/icons/snap_underlays.svg" width="24" alt=""> | `PDFOSNAP`, `DWFOSNAP`, `DGNOSNAP` | 언더레이의 형상에 객체 스냅을 사용할 수 있게 합니다. |

## 참조 내부 편집

`REFEDIT`는 도면 참조(또는 블록)를 현재 도면 안에서 편집할 수 있도록 열고, 나머지는 흐리게 표시합니다. <img src="../../../../assets/icons/refset_add.svg" width="20" alt=""> 및 <img src="../../../../assets/icons/refset_remove.svg" width="20" alt=""> `REFSET`으로 객체를 추가하거나 제거한 다음, `REFCLOSE`로 변경 사항을 참조된 파일에 저장하거나 버립니다.

## PDF를 도면 객체로 변환

`PDFIMPORT`는 PDF 페이지나 부착된 PDF 언더레이를 선, 호, 폴리라인, 해치, 이미지, 문자로 바꿉니다. 획(SHX) 글꼴로 그려진 문자는 형상으로 들어옵니다. `PDFSHXTEXT`는 이를 인식하여 다시 문자로 바꿉니다.

## 포인트 클라우드

**Point Cloud Manager**(포인트 클라우드 관리자)(`POINTCLOUDMANAGER`)는 부착된 포인트 클라우드의 스캔과 구역을 나열하고 켜거나 끕니다. 그 밖의 도구는 다음과 같습니다.

| 명령 | 기능 |
|---|---|
| `POINTCLOUDCROP` / `POINTCLOUDUNCROP` | 경계 안의 점만 표시하거나 모든 점을 다시 표시합니다. |
| `POINTCLOUDCOLORMAP` | 점 자체의 색상, 강도, 고도 또는 분류에 따라 점에 색상을 입힙니다. |
| `POINTCLOUDSTYLIZE` | 색상 모드를 설정합니다: RGB, 객체 색상, 강도, 고도, 법선 또는 분류. |
| `PCEXTRACTSECTION` | 평면으로 자른 포인트 클라우드의 단면을 선으로 그립니다. |
| `PCEXTRACTEDGE` / `PCEXTRACTCORNER` | 포인트 클라우드에서 모서리 선 또는 구석점을 추출합니다. |
| `PCEXTRACTCENTERLINE` | 포인트 클라우드에서 파이프처럼 생긴 부분의 중심선을 그립니다. |



## 도면 안의 다른 파일

- `INSERTOBJ`는 OLE 객체를 포함하거나 링크하고, `OLELINKS`는 그 링크를 관리합니다.
- `HYPERLINK` (**Ctrl+K**)는 웹 페이지나 파일로 연결되는 링크를 객체에 붙입니다.
- `ETRANSMIT`은 도면과 찾을 수 있는 외부 리소스를 하나의 ZIP 파일로 묶습니다. 폴더 구성은 유지(Preserve), 파일 형식별(Structured-by-type), 단일 폴더(Flat) 중에서 선택하며, 참조는 그에 맞게 다시 기록됩니다. 함께 들어 있는 보고서에는 찾을 수 없는 리소스가 나열됩니다. 이름이 같은 파일은 덮어쓰지 않고 고유한 이름을 붙입니다.
