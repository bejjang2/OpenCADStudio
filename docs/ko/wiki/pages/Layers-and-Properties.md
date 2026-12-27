# 레이어와 객체 특성

모든 객체에는 레이어, 색상, 선종류, 선가중치, 투명도, 플롯 스타일로 이루어진 특성이 있습니다. 대부분의 도면에서는 이 특성을 레이어로 설정합니다. 객체는 레이어의 특성을 그대로 사용하고(ByLayer), 레이어를 변경하면 그 레이어의 모든 객체가 한꺼번에 바뀝니다.

## 레이어 관리자

<img src="../../../../assets/icons/layers/panel.svg" width="24" alt=""> `LAYERS` (`LA`)는 레이어 관리자를 엽니다.

![레이어 관리자](../../../wiki/images/screens/layer-manager.png)

(`LAYER`만 입력하면 명령행에서 작동합니다. 레이어를 나열하고 `NEW`, `ON`, `OFF`, `FREEZE` 같은 하위 명령을 받습니다.) 각 행은 레이어 하나입니다:

| 열 | 의미 |
|---|---|
| Status(상태) | 체크 표시가 있는 레이어가 현재 레이어이며, 새 객체는 이 레이어에 놓입니다. |
| Name(이름) | 레이어 이름입니다. |
| On(켜기) | 꺼진 레이어는 숨겨지고 플롯되지 않지만, 재생성할 때는 계산에 포함됩니다. |
| Freeze(동결) | 동결된 레이어는 숨겨지고 플롯되지 않으며 처리에서 완전히 제외되므로, 큰 도면도 빠르게 작동합니다. 현재 레이어는 동결할 수 없습니다. |
| Lock(잠금) | 잠긴 레이어의 객체는 계속 표시되고 스냅할 수 있지만, 선택하거나 변경할 수 없습니다. 이 객체는 흐리게 표시됩니다. |
| Plot(플롯) | 레이어를 인쇄할지 여부입니다. |
| Color(색상) · Linetype(선종류) · Lineweight(선가중치) · Transparency(투명도) | 레이어에 있는 ByLayer 객체의 모양입니다. |
| Plot style(플롯 스타일) | 명명된 플롯 스타일을 사용하는 도면에서 레이어에 지정된 명명된 플롯 스타일입니다. |
| New VP Freeze(새 뷰포트 동결) | 새로 만드는 모든 배치 뷰포트에서 레이어를 동결합니다. |
| Description(설명) | 레이어에 대한 메모입니다. |

배치에서는 열이 더 표시되어, 레이어를 동결하거나 색상, 선종류, 선가중치, 투명도를 **현재 뷰포트에서만** 재지정할 수 있습니다(뷰포트 동결(VP Freeze)과 뷰포트 재지정 열). [뷰 템플릿](../commands/VIEWTEMPLATE.md)을 따르는 뷰포트에서는 템플릿과 다른 설정마다 점이 표시됩니다.

레이어 `0`은 항상 있으며 삭제하거나 이름을 바꿀 수 없습니다. 블록 안에서 레이어 0에 그린 객체는 블록 참조의 레이어를 따릅니다.

**만들기와 삭제.** New(새로 만들기)와 Delete(삭제) 버튼을 사용하거나 명령행에서 `-LAYER`를 사용합니다. 객체가 남아 있는 레이어는 관리자에서 삭제할 수 없습니다. `LAYDEL`은 레이어를 그 객체와 함께 삭제하고, `LAYMRG`는 객체를 먼저 다른 레이어로 옮깁니다.

### 필터와 그룹

레이어 관리자 왼쪽의 트리로 목록의 범위를 좁힐 수 있습니다:

- **특성 필터**는 규칙에 맞는 레이어를 표시합니다. 예를 들어 이름이 `A-`로 시작하고 동결된 모든 레이어를 표시합니다.
- **그룹**은 직접 고른 레이어의 목록입니다.
- 필터와 그룹은 내포할 수 있으며 도면에 저장됩니다.
- 검색 상자는 이름으로 목록을 필터링합니다.

### 레이어 상태

<img src="../../../../assets/icons/layers/laystate.svg" width="20" alt=""> `LAYERSTATE`는 모든 레이어의 켜기, 동결, 잠금, 플롯, 색상 및 그 밖의 설정을 하나의 이름으로 저장합니다. 이렇게 하면 같은 도면에서 "가구 평면도"와 "전기 평면도" 같은 상태를 서로 전환할 수 있습니다. 레이어 상태는 도면에 저장되며, 다른 도면으로 내보내거나 다른 도면에서 가져올 수 있습니다.

레이어 상태는 한 번만 적용됩니다. 나중에 추가하는 레이어까지 포함하여 배치 뷰포트가 레이어 설정 세트를 *계속 따르게* 하려면, [`VIEWTEMPLATE`](../commands/VIEWTEMPLATE.md)로 레이어 상태에서 뷰 템플릿을 만듭니다.

### 레이어 가져오기

레이어 관리자의 **Import**(가져오기)는 다른 도면의 레이어 정의를 가져옵니다. `LAYTRANS`는 도면의 레이어 이름을 표준에 매핑합니다. 레이어와 대상 이름을 선택하면 객체가 대상 레이어로 옮겨집니다.

## 레이어 도구

그리기 탭의 **Layers**(레이어) 패널을 사용하면 관리자를 열지 않고 선택한 객체의 레이어를 다룰 수 있습니다:

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/layers/laymcur.svg" width="20" alt=""> | Make Object's Layer Current(객체의 레이어를 현재로 설정) | `LAYMCUR` | 선택한 객체의 레이어를 현재 레이어로 설정합니다. |
| <img src="../../../../assets/icons/layers/laymatch.svg" width="20" alt=""> | Match Layer(레이어 일치) | `LAYMCH` | 객체를 다른 객체의 레이어로 옮깁니다. |
| <img src="../../../../assets/icons/layers/laycur.svg" width="20" alt=""> | Change to Current Layer(현재 레이어로 변경) | `LAYCUR` | 객체를 현재 레이어로 옮깁니다. |
| <img src="../../../../assets/icons/layers/copytolayer.svg" width="20" alt=""> | Copy to Layer(레이어로 복사) | `COPYTOLAYER` | 객체를 다른 레이어로 복사합니다. |
| <img src="../../../../assets/icons/layers/layiso.svg" width="20" alt=""> | Isolate(분리 표시) | `LAYISO` | 선택한 객체의 레이어만 남기고, 나머지 레이어는 끄거나 잠가서 흐리게 표시합니다. |
| <img src="../../../../assets/icons/layers/layuniso.svg" width="20" alt=""> | Unisolate(분리 표시 해제) | `LAYUNISO` | 마지막 분리 표시를 되돌립니다. |
| <img src="../../../../assets/icons/layers/layoff.svg" width="20" alt=""> | Off(끄기) | `LAYOFF` | 선택하는 각 객체의 레이어를 끕니다. |
| <img src="../../../../assets/icons/layers/layon.svg" width="20" alt=""> | Turn All On(모두 켜기) | `LAYON` | 모든 레이어를 켭니다. |
| <img src="../../../../assets/icons/layers/layfrz.svg" width="20" alt=""> | Freeze(동결) | `LAYFRZ` | 선택하는 각 객체의 레이어를 동결합니다. |
| <img src="../../../../assets/icons/layers/laythw.svg" width="20" alt=""> | Thaw All(모두 동결 해제) | `LAYTHW` | 모든 레이어를 동결 해제합니다. |
| <img src="../../../../assets/icons/layers/laylck.svg" width="20" alt=""> | Lock(잠금) | `LAYLCK` | 객체의 레이어를 잠급니다. |
| <img src="../../../../assets/icons/layers/layulk.svg" width="20" alt=""> | Unlock(잠금 해제) | `LAYULK` | 객체의 레이어를 잠금 해제합니다. |
| <img src="../../../../assets/icons/layers/layvpfrz.svg" width="20" alt=""> | Freeze in Viewport(뷰포트에서 동결) | `VPLAYER` | 현재 배치 뷰포트에서만 레이어를 동결합니다. |
| <img src="../../../../assets/icons/layers/laywalk.svg" width="20" alt=""> | Layer Walk(레이어 워크) | `LAYWALK` | 레이어를 하나씩(또는 몇 개씩) 표시하여 각 레이어에 무엇이 있는지 보여 줍니다. |
| <img src="../../../../assets/icons/layers/laystate.svg" width="20" alt=""> | Layer States(레이어 상태) | `LAYERSTATE` | 레이어 상태 관리자를 엽니다. 저장된 레이어 상태는 레이어 목록 아래에도 나열되며, 한 번 클릭하면 복원됩니다. |

## 색상

사용할 수 있는 색상은 다음과 같습니다:

- **색인 색상**(1~255): 전통적인 색상 팔레트입니다.
- **트루컬러**: 임의의 RGB 값입니다.
- **색상표**에서 고른 색상.
- **ByLayer**(레이어의 색상 사용) 또는 **ByBlock**(블록 참조의 색상 사용).

새 객체의 색상은 `COLOR` 또는 그리기 탭의 **Properties**(특성) 패널에서 설정합니다.

색상 선택 창에서는 화살표 키로 색상 사이를 이동합니다. 격자에서는 왼쪽 및 오른쪽 화살표 키가 행의 양 끝에서 멈춥니다. 목록에서는 위쪽 및 아래쪽 화살표 키가 한 행씩 이동합니다.

## 선종류

<img src="../../../../assets/icons/bylayer.svg" width="20" alt=""> `LINETYPE` (`LT`)은 선종류 관리자를 엽니다. 여기에서 선종류를 만들고 편집하고, 현재 선종류를 설정하고, 선종류 파일에서 더 많은 선종류(파선, 중심선, 숨은선 등 여러 가지이며, 문자와 쉐이프가 있는 선종류도 포함)를 로드합니다. `-LINETYPE`으로도 명령행에서 선종류를 만들고, 이름을 바꾸고, 삭제할 수 있습니다.

| 변수 | 축척을 조정하는 대상 |
|---|---|
| `LTSCALE` | 도면의 모든 선종류. |
| `CELTSCALE` | 새 객체. LTSCALE에 더해 적용됩니다. |
| `MSLTSCALE` | 모델 공간의 선종류. 주석 축척에 따라 조정합니다. |
| `PSLTSCALE` | 배치 뷰포트의 선종류. 뷰포트 축척에 따라 조정하므로, 어떤 축척에서도 용지 위의 대시가 똑같이 보입니다. |

사용자 선종류를 추가하려면 설정 폴더의 `linetypes` 폴더나 지원 폴더(**Options › Files**(옵션 › 파일))에 `.lin` 파일을 넣은 다음, `-LINETYPE RELOAD`를 실행하거나 프로그램을 다시 시작합니다. `-LINETYPE SAVE`는 도면의 선종류를 사용자 라이브러리에 추가하고, `-LINETYPE EXPORT`는 선종류를 `.lin` 파일에 씁니다.

## 선가중치

<img src="../../../../assets/icons/attributes/lineweight.svg" width="20" alt=""> 선가중치는 인쇄되는 선의 폭이며 0.00mm부터 시작합니다. 상태 막대에서 <img src="../../../../assets/icons/status/lwt.svg" width="20" alt=""> **Show Lineweight**(선가중치 표시)가 켜져 있을 때만 화면에 표시됩니다(`LWDISPLAY`). `LWDEFAULT`는 **Default**(기본값)이 나타내는 폭입니다.

## 투명도

<img src="../../../../assets/icons/attributes/transparency.svg" width="20" alt=""> 투명도의 범위는 0(불투명)부터 90까지입니다. <img src="../../../../assets/icons/status/transparency.svg" width="20" alt=""> **Show Transparency**(투명도 표시)가 켜져 있으면 화면에 표시되며, 플롯할 수도 있습니다.

## 특성 변경

- 객체를 선택하고 **Properties**(특성) 팔레트(**Ctrl+1**)나 리본에서 특성을 변경합니다.
- <img src="../../../../assets/icons/match_prop.svg" width="20" alt=""> `MATCHPROP` (`MA`)은 한 객체의 특성을 다른 객체로 복사합니다.
- <img src="../../../../assets/icons/modify_setbylayer.svg" width="20" alt=""> `SETBYLAYER`는 특성을 ByLayer로 재설정합니다.
- `CHPROP`은 명령행에서 특성을 변경합니다.
