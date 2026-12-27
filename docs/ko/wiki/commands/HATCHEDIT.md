---
summary: 기존 해치의 패턴, 축척, 각도, 원점, 스타일, 특성 또는 경계를 변경합니다.
related: HATCH, GRADIENT, HATCHTOBACK, DRAWORDER, PROPERTIES
ribbon: 그리기(Draw) 탭 › 수정(Modify) 패널
---

## 사용법
1. Select hatch: 해치를 선택합니다. 이미 해치 하나가 선택되어 있으면 이 단계를 건너뜁니다.
2. 프롬프트에 현재 패턴, 축척, 각도가 표시됩니다. 옵션을 입력하거나, Enter 키를 눌러 **Properties**(특성)을 사용합니다.
3. 해당 옵션의 프롬프트에 답합니다. 변경 내용이 해치에 적용됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Properties**(특성) (`P` 또는 Enter 키) | 패턴 이름(또는 `Solid`), 축척, 각도를 차례로 묻습니다. |
| **Style**(스타일) (`S`) | 고립영역 탐지 방식을 설정합니다: **Ignore**(무시), **Outer**(외부) 또는 **Normal**(일반). |
| **Origin**(원점) (`O`) | **Use current origin**(현재 원점 사용), **Set new origin**(새 원점 설정)(점 지정) 또는 **Default to boundary extents**(경계 범위를 기본값으로)(왼쪽 아래, 오른쪽 아래, 오른쪽 위, 왼쪽 위 또는 중심). 그런 다음 기본 원점으로 저장할지 묻습니다. |
| **Color**(색상) (`CO`) | 색상을 설정합니다. 색상 번호나 이름, `ByLayer`, `ByBlock`, 현재 색상을 뜻하는 `.`, 또는 R,G,B를 지정하는 **Truecolor**(트루컬러) (`T`)를 사용할 수 있습니다. |
| **Layer**(레이어) (`LA`) | 해치를 다른 레이어로 옮기거나, `.`를 입력하여 현재 레이어로 옮깁니다. |
| **Transparency**(투명도) (`T`) | 투명도를 0-90, `ByLayer` 또는 `ByBlock`으로 설정합니다. |
| **Draw order**(그리기 순서) (`DR`) | **Do not change**(변경 안 함), **Send to back**(맨 뒤로 보내기), **Bring to front**(맨 앞으로 가져오기), **Behind boundary**(경계 뒤) 또는 **In front of boundary**(경계 앞). |
| **Associate**(연관) (`AS`) | 해치를 새 경계에 연결합니다. 내부 점을 지정하거나 경계 객체를 선택합니다. |
| **Disassociate**(연관 해제) (`DI`) | 해치와 경계의 연결을 제거합니다. |
| **Annotative**(주석) (`AN`) | 해치에 주석 축척을 적용할지 설정합니다(**Yes**(예)/**No**(아니요)). |
| **Recreate boundary**(경계 다시 작성) (`B`) | 해치 둘레에 새 경계를 **Region**(영역) 또는 **Polyline**(폴리라인)으로 그리고, 해치를 그 경계에 연결할지 묻습니다. |
| **ADd boundaries**(경계 추가) (`AD`) | 해치에 영역을 추가합니다. 해치의 기존 경계, 패턴, 그 밖의 설정은 유지됩니다. **Internal point**(내부 점) (`I` 또는 Enter 키)를 선택하고 각 영역의 안쪽을 지정하거나, **Select objects**(객체 선택) (`S`)을 선택하고 닫힌 경계 객체를 선택한 다음 Enter 키를 누릅니다. 해치 탭과 해치 설정 패널의 **Pick Points**(점 선택)과 **Select**(선택)도 같은 작업을 합니다. |
| **REmove boundaries**(경계 제거) (`RE`) | 해치에서 제거할 경계마다 그 근처를 클릭한 다음 Enter 키를 누릅니다. 클릭하는 즉시 그 경계가 빠진 해치가 표시됩니다. 해치에는 경계가 하나 이상 남습니다. 해치 탭의 **Remove**(제거)와 해치 설정 패널의 **Remove boundaries**(경계 제거) 버튼으로도 시작할 수 있습니다. |
| **Separate hatches**(해치 분리) (`H`) | 떨어져 있는 영역이 여러 개인 해치를 영역마다 하나의 해치로 나눕니다. |

## 참고
- 이 명령은 선택한 해치의 마우스 오른쪽 버튼 메뉴에도 있습니다.
- 꺾쇠괄호 안의 기본 패턴 각도는 도면의 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 사용하고, 기본 패턴 축척은 소수점 아래 [`LUPREC`](../sysvars/LUPREC.md) 자리의 십진수입니다.
- 옵션 옆에 표시되는 축척과 각도도 같은 형식을 사용합니다.
