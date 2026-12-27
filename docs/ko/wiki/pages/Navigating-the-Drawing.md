# 도면 탐색

도면을 이리저리 옮겨 보아도 바뀌는 것은 화면에 보이는 모습뿐이며 도면 자체는 바뀌지 않습니다. 다른 명령을 실행하는 중에도 원하는 만큼 줌하고 초점이동할 수 있습니다.

## 마우스

| 동작 | 결과 |
|---|---|
| 휠 돌리기 | 커서를 중심으로 확대하거나 축소합니다. |
| 가운데 버튼을 누른 채 끌기 | 초점이동합니다. |
| 가운데 버튼을 두 번 클릭 | 도면 범위로 줌합니다. |
| Shift + 가운데 버튼 끌기 | 모델을 3D로 궤도 회전합니다. |

`ZOOMFACTOR`는 휠 한 칸에 얼마나 줌할지 설정하고, `ZOOMWHEEL`은 방향을 반대로 바꿉니다. **Options › User Preferences**(옵션 › 사용자 기본 설정)에도 같은 설정이 있으며, 줌 정도는 슬라이더로 조정합니다.

Mac 트랙패드에서는 두 손가락으로 초점이동하고, 손가락을 오므리거나 벌려 줌합니다.

## 줌

<img src="../../../../assets/icons/zoom_ext.svg" width="20" alt=""> `ZOOM` (`Z`)은 확대 비율을 변경합니다. 옵션은 다음과 같습니다.

| 옵션 | 표시 내용 |
|---|---|
| **Window**(윈도우) (`W`) | 끌어서 그린 직사각형 안의 영역입니다. |
| **Extents**(범위) (`E`) | 도면의 모든 내용을 화면에 맞는 가장 큰 크기로 표시합니다. |
| **All**(모두) (`A`) | 도면 한계와 범위 중 더 큰 쪽입니다. |
| **Previous**(이전) (`P`) | 마지막으로 줌하거나 초점이동하기 전의 뷰입니다. |
| **Object**(객체) (`O`) | 선택한 객체입니다. |
| **Dynamic**(동적) (`D`) | 전체 도면 위에서 이동하고 크기를 조정하는 뷰 상자입니다. |
| **In**(확대) / **Out**(축소) | 현재 확대 비율의 두 배 또는 절반입니다. |
| 숫자 | 축척 비율입니다. `2`는 두 배로 확대하고 `0.5`는 절반으로 축소합니다. |

**View**(보기) 탭과 탐색 막대에는 <img src="../../../../assets/icons/zoom_window.svg" width="20" alt=""> 윈도우, <img src="../../../../assets/icons/zoom_ext.svg" width="20" alt=""> 범위, <img src="../../../../assets/icons/zoom_in.svg" width="20" alt=""> 확대, <img src="../../../../assets/icons/zoom_out.svg" width="20" alt=""> 축소 버튼이 있습니다.

## 초점이동

<img src="../../../../assets/icons/pan.svg" width="20" alt=""> `PAN` (`P`)은 Esc 키를 누를 때까지 마우스 왼쪽 버튼으로 뷰를 이동합니다. 가운데 버튼으로는 언제든지 같은 작업을 할 수 있습니다.

## 궤도와 3D 뷰

<img src="../../../../assets/icons/orbit.svg" width="20" alt=""> `3DORBIT` (`3O`)는 모델 둘레로 뷰를 회전합니다. Shift 키를 누른 채 가운데 버튼으로 끌면 명령을 시작하지 않고도 같은 작업을 할 수 있습니다.

도면 구석에 있는 <img src="../../../../assets/icons/viewcube.svg" width="20" alt=""> **ViewCube**는 지금 어느 방향에서 보고 있는지 표시합니다. 면, 모서리 또는 구석을 클릭하면 그쪽에서 바라보고, 끌면 궤도 회전합니다. `NAVVCUBE`는 ViewCube를 표시하거나 숨깁니다.

미리 설정된 뷰는 **View**(보기) 탭에 있습니다.

| | 뷰 |
|---|---|
| <img src="../../../../assets/icons/view_top.svg" width="20" alt=""> | Top(평면도) |
| <img src="../../../../assets/icons/view_front.svg" width="20" alt=""> | Front(정면도) |
| <img src="../../../../assets/icons/view_right.svg" width="20" alt=""> | Right(우측면도) |
| <img src="../../../../assets/icons/view_iso.svg" width="20" alt=""> | Isometric(등각투영) |

`PLAN`은 현재 UCS의 평면 뷰로 돌아갑니다. <img src="../../../../assets/icons/persp.svg" width="20" alt=""> `PERSPECTIVE`는 평행 투영과 투시 투영을 전환합니다.

## 비주얼 스타일

`VSCURRENT`(또는 보기 탭의 **Visual Styles**(비주얼 스타일) 목록)는 3D 객체를 그리는 방식을 설정합니다.

| | 스타일 |
|---|---|
| <img src="../../../../assets/icons/wireframe.svg" width="20" alt=""> | Wireframe(와이어프레임): 모서리만 표시합니다. |
| <img src="../../../../assets/icons/hidden.svg" width="20" alt=""> | Hidden(숨은선): 모서리를 표시하되 가려진 모서리는 제거합니다. |
| <img src="../../../../assets/icons/solid.svg" width="20" alt=""> | Shaded(음영처리), Realistic(사실적), Conceptual(개념): 면을 음영처리합니다. |
| | X-ray(X레이): 면이 비쳐 보입니다. |

## 명명된 뷰

<img src="../../../../assets/icons/vports_named.svg" width="20" alt=""> `VIEW` (`V`)는 현재 뷰를 이름을 붙여 저장하고 나중에 복원합니다. 명명된 뷰는 도면에 보관되므로 나중에 도면을 여는 사람도 사용할 수 있습니다.

## 모델 뷰포트

`VPORTS`는 도면 영역을 여러 개의 뷰포트로 나눕니다. 뷰포트마다 뷰가 따로 있으므로, 예를 들어 평면도, 정면도, 등각투영 뷰를 나란히 놓을 수 있습니다. 자주 쓰는 배열은 보기 탭의 **Model Viewports**(모델 뷰포트) 패널에 있습니다.

<img src="../../../../assets/icons/vports_single.svg" width="20" alt=""> 단일 · <img src="../../../../assets/icons/vports_2v.svg" width="20" alt=""> 둘: 세로 · <img src="../../../../assets/icons/vports_2h.svg" width="20" alt=""> 둘: 가로 · <img src="../../../../assets/icons/vports_3r.svg" width="20" alt=""> 셋 · <img src="../../../../assets/icons/vports_4.svg" width="20" alt=""> 넷

<img src="../../../../assets/icons/tile_horiz.svg" width="20" alt=""> `HORIZONTAL`과 <img src="../../../../assets/icons/tile_vert.svg" width="20" alt=""> `VERTICAL`은 뷰를 한 번에 두 개의 뷰포트로 나눕니다.

뷰포트 안을 클릭하면 그 뷰포트가 현재 뷰포트가 됩니다. **Ctrl+R**을 누르면 다음 뷰포트로 이동합니다. <img src="../../../../assets/icons/vports_join.svg" width="20" alt=""> `VPJOIN`은 단일 뷰포트로 돌아갑니다.

시트의 뷰포트는 이와 다릅니다. [배치와 뷰포트](Layouts-and-Viewports.md)를 참고하십시오.

## 3D 마우스

3D 마우스(6축 탐색 장치)는 제조업체 드라이버를 통해 작동합니다. Windows와 macOS에서는 3DxWare, Linux에서는 spacenavd를 사용합니다. 모드는 상태 막대의 SpaceMouse 메뉴나 **Options › User Preferences**(옵션 › 사용자 기본 설정)(`SPACEMOUSE`)에서 선택합니다.

- **3D:** 캡으로 모델 뷰를 초점이동하고, 줌하고, 궤도 회전합니다.
- **2D:** 캡을 밀거나 기울이면 초점이동하고, 들어 올리거나 누르면 줌합니다. 비틀어도 아무 동작을 하지 않습니다. 초점이동만 하려면 **Zoom with lift and press in 2D**(2D에서 들어 올리기와 누르기로 줌)을 끕니다.

용지 시트에서, 그리고 2D 잠금이 켜져 있는 동안 모델 공간에서는 어떤 모드를 선택했든 캡이 2D로 작동합니다.

상태 막대의 SpaceMouse 메뉴에는 지금 캡이 하는 동작이 표시됩니다. 3D를 선택했는데 뷰를 회전할 수 없으면 그 이유가 **2D (paper)**(2D, 용지) 또는 **2D (locked)**(2D, 잠김)으로 표시됩니다.

Windows와 macOS에서는 3Dconnexion 설정에서 버튼을 지정합니다. 이 설정은 위의 메뉴에서 열 수 있습니다. 그곳의 축 설정은 3D 뷰에 적용되며, macOS에서는 초점이동과 줌에도 적용됩니다. macOS에서는 앱 안의 파일이 아니라 앱 자체(`OpenCADStudio.app`)를 이 설정에 추가합니다.

## 2D 잠금

2D로만 작도한다면 모델 뷰를 제도 평면에 잠글 수 있습니다. ViewCube의 오른쪽 아래 구석에 있는 자물쇠를 클릭하거나 [`PLANLOCK`](../sysvars/PLANLOCK.md)을 1로 설정합니다. 뷰는 평면 뷰로 유지됩니다. 마우스로 궤도 동작을 하면 대신 초점이동하고, 3D 마우스는 초점이동과 줌만 합니다. 3D 마우스 모드로 **3D**를 선택하면 잠금이 꺼집니다. 명령이나 ViewCube 클릭으로 뷰가 기울어지게 되면 먼저 묻습니다. 이번 한 번만 허용하거나 잠금을 해제할 수 있습니다.

잠금은 모델 공간에만 적용되며 도면마다 따로 있습니다. 모델 뷰를 나눈 경우에는 뷰마다 잠금이 따로 있으므로, 한 뷰는 평면으로 유지하고 다른 뷰는 회전할 수 있습니다. 용지 시트나 뷰포트 안에서는 잠금이 작동하지 않습니다.

## 여러 도면

열려 있는 도면마다 도면 영역 위에 탭이 있습니다. **Ctrl+Tab**과 **Ctrl+Shift+Tab**으로 탭 사이를 이동합니다.

## 다시 그리기와 재생성

`REGEN` (`RE`)은 도면 데이터로 현재 뷰포트의 화면표시를 다시 만들고, `REGENALL`은 모든 뷰포트에 대해 같은 작업을 합니다. 화면표시는 자동으로 갱신되므로 이 명령이 필요한 경우는 거의 없습니다.
