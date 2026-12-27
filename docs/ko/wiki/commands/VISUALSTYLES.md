---
summary: 현재 뷰포트의 비주얼 스타일을 선택하고 모서리 설정을 지정하는 비주얼 스타일 관리자를 엽니다.
related: VSCURRENT, VS, SHADEMODE, VSEDGESMOOTH, VSOCCLUDEDEDGES, DISPSILH
ribbon: 보기(View) 탭 › 비주얼 스타일(Visual Style) 패널
---

## 사용법
1. `VISUALSTYLES`(또는 `VSM`, 또는 메뉴 막대의 **View › Visual Styles › Visual Styles Manager…**(뷰 › 비주얼 스타일 › 비주얼 스타일 관리자))를 실행합니다.
2. **Available Visual Styles**(사용 가능한 비주얼 스타일)에서 스타일을 클릭하면 현재 뷰포트가 그 스타일로 다시 그려집니다. 강조 표시된 스타일이 사용 중인 스타일입니다.
3. **Edge Settings**(모서리 설정)에서 모서리를 그리는 방식을 변경합니다. 변경은 바로 적용됩니다.
4. **Close**(닫기)를 클릭합니다.

`VISUALSTYLES HIDDENLINE`처럼 같은 줄에 스타일을 입력하면 관리자를 열지 않고 설정할 수도 있습니다.

## 모서리 설정
| 설정 | 기능 |
|---|---|
| **Crease angle**(주름 각도) (`VSEDGESMOOTH`) | 이 각도(0~180도)보다 작은 각도로 만나는 면 사이의 메시 모서리는 그리지 않으므로, 곡면 메시의 깎인 면이 드러나지 않습니다. 각도를 입력하고 Enter 키를 누릅니다. |
| **Show occluded edges dashed in Hidden Line**(숨은선에서 가려진 모서리를 파선으로 표시) (`VSOCCLUDEDEDGES`) | 숨은선 스타일에서 면 뒤에 있는 모서리를 숨기는 대신 파선으로 그립니다. |
| **Show silhouette edges on solids**(솔리드에 실루엣 모서리 표시) (`DISPSILH`) | 곡면 솔리드의 실루엣 모서리를 그립니다. 도면과 함께 저장됩니다. |

## 참고
- 관리자는 기본 제공되는 일곱 개의 스타일, 즉 Wireframe 2D(2D 와이어프레임), Wireframe 3D(3D 와이어프레임), Hidden Line(숨은선), Flat Shaded(플랫 음영처리), Gouraud Shaded(고러드 음영처리)와 두 개의 "+ Edges"(모서리 표시) 스타일을 전환합니다. 아직 사용자 스타일을 만들 수는 없습니다.
- 리본의 비주얼 스타일 드롭다운과 뷰포트의 스타일 컨트롤도 같은 스타일을 적용합니다. 명령행에서 스타일을 선택하려면 [`VSCURRENT`](../sysvars/VSCURRENT.md)(또는 `VS`)를 사용합니다.
