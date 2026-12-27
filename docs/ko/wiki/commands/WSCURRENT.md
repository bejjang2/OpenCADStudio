---
summary: 다른 작업공간(Drafting & Annotation(제도 및 주석), 3D Basics(3D 기본), 3D Modeling(3D 모델링), Classic(클래식) 또는 WSSAVE로 저장한 작업공간)으로 전환하거나, 현재 작업공간을 표시합니다.
related: WSSAVE, RIBBON, MENUBAR, TOOLBAR
---

## 사용법
- `WSCURRENT`를 입력하면 현재 작업공간을 표시하고 `Enter new value [Drafting & Annotation/3D Basics/3D Modeling/Classic/Ribbon]:`을 묻습니다. 작업공간 이름으로 답하거나 Enter 키를 눌러 현재 작업공간을 유지합니다.
- `WSCURRENT 3D Modeling`을 한 줄로 입력하면 바로 전환합니다. Space 키로 입력이 끝나지 않도록 줄을 `>`로 시작하거나(`>WSCURRENT 3D Modeling`), 스크립트에서 사용합니다.
- 이름은 다른 이름과 구별되는 부분까지만 공백과 문장부호 없이 입력하면 됩니다. `3dm`은 3D Modeling입니다.
- 상태 막대의 톱니바퀴 버튼에도 같은 작업공간이 나열됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Drafting & Annotation**(제도 및 주석) | 2D 탭이 있는 리본입니다. Solid(솔리드), Surface(서피스), Mesh(메시) 탭은 숨겨집니다. |
| **3D Basics**(3D 기본) | Home(홈), Solid(솔리드), Insert(삽입), View(보기), Manage(관리) 탭이 있는 리본입니다. |
| **3D Modeling**(3D 모델링) | Solid(솔리드), Surface(서피스), Mesh(메시) 탭을 포함하여 모든 탭이 있는 리본입니다. |
| **Classic**(클래식) (`C`) | 리본을 숨기고 메뉴 막대를 표시합니다. 표시된 도구막대가 아직 없으면 Draw(그리기), Modify(수정), Layers(레이어), Properties(특성) 도구막대가 나타납니다. |
| **Ribbon**(리본) (`R`) | 리본을 다시 표시하고 탭은 그대로 둡니다. |
| *저장된 이름* | WSSAVE로 저장한 작업공간입니다. 배치와 숨길 리본 탭 및 패널이 저장되어 있습니다. |

## 참고
- 기본 제공 작업공간은 표준 탭만 결정합니다. Civil 탭과 플러그인 탭은 직접 선택한 상태를 유지합니다.
- 선택한 작업공간은 사용자 설정과 함께 저장됩니다.
