---
summary: 매개변수, 동작, 그립의 색상, 크기, 표시 옵션을 설정하는 블록 편집기 설정 대화상자를 엽니다.
related: BEDIT, BACTIONBAR, BAUTHORPALETTE
ribbon: 블록 편집기(Block Editor) 탭 › 관리(Manage) 패널
---

## 사용법
1. 블록 편집기에서 명령을 실행합니다. **Block Editor Settings**(블록 편집기 설정) 대화상자가 열립니다.
2. 필요한 값을 변경합니다.
3. **Apply**(적용)을 클릭하여 저장하거나, **Reset to Defaults**(기본값으로 재설정)을 클릭하여 기본값을 복원하거나, **Cancel**(취소)를 클릭하여 변경하지 않고 닫습니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Action color**(동작 색상) | 동작 표식기의 색상입니다. |
| **Parameter color**(매개변수 색상) | 매개변수의 색상입니다. |
| **Grip color**(그립 색상) | 매개변수 그립의 색상입니다. |
| **Grip size (pixels)**(그립 크기(픽셀)) | 화면에 표시되는 매개변수 그립의 크기입니다. |
| **Parameter text size (pixels)**(매개변수 문자 크기(픽셀)) | 화면에 표시되는 매개변수 레이블의 크기입니다. |
| **Parameter font**(매개변수 글꼴) | 매개변수 레이블의 글꼴입니다. |
| **Keep parameter text horizontal**(매개변수 문자를 수평으로 유지) | 매개변수 레이블을 수평으로 유지합니다. |
| **Highlight dependent geometry**(종속 형상 강조) | 선택한 매개변수나 동작에 종속된 형상을 강조합니다. |
| **Show value-set markers**(값 세트 표식기 표시) | 값 세트가 있는 매개변수에 표식기를 표시합니다. |
| **Dynamic grip color (index)**(동적 그립 색상(색인)) | 동적 블록 참조에 있는 그립의 색상입니다. |
| **Show grip tips**(그립 팁 표시) | 그립 위에 커서를 올려놓으면 팁을 표시합니다. |
| **Display actions in bars**(동작을 막대에 표시) | 동작을 동작 막대에 표시합니다. |
| **Unconstrained / Partially constrained / Fully constrained / Over-constrained color**(구속되지 않음 / 부분 구속 / 완전 구속 / 과잉 구속 색상) | 구속 상태에 따른 형상의 색상입니다. |

## 참고
- 이 명령은 블록 편집기에서만 사용할 수 있습니다.
- 색상에는 `BYLAYER`, `BYBLOCK`, 1~255의 색인 또는 `RGB:r,g,b`를 입력합니다. 구속조건 색상에는 색인이나 RGB 값이 필요합니다.
- 글꼴에는 글꼴 모음, 글꼴 파일 또는 `primary,bigfont`를 입력할 수 있습니다.
- 설정은 도면이 아니라 프로그램 설정과 함께 저장됩니다.
