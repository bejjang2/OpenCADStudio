# 객체 수정

편집 도구는 **Draw**(그리기) 탭의 **Modify**(수정) 패널에 있습니다. 모든 도구는 선택한 객체에 작용합니다. 먼저 선택한 다음 도구를 실행해도 되고, 도구를 실행한 다음 선택하라는 프롬프트에서 선택해도 됩니다.

수정 명령의 프롬프트에 입력하는 값에는 좌표를 입력할 때처럼 단위 이름과 산술식을 쓸 수 있습니다. 거리나 폭에는 `2m+45cm`, 개수(배열의 행, `DIVIDE`의 세그먼트)에는 `=2*4`처럼 입력합니다. 비율(`SCALE`의 축척 비율, `LENGTHEN`의 퍼센트)에는 산술식을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. `PEDIT`의 접선 방향은 기준 각도(`ANGBASE`)부터 잽니다. [숫자 입력](Precision-Drawing.md#숫자-입력)을 참고하십시오.

## 이동, 복사, 회전, 축척 조정

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/move.svg" width="24" alt=""> | Move(이동) | `MOVE` (`M`) | 객체를 기준점에서 두 번째 점으로 이동하거나, 입력한 변위만큼 이동합니다. |
| <img src="../../../../assets/icons/copy.svg" width="24" alt=""> | Copy(복사) | `COPY` (`CO`, `CP`) | 객체를 기준점에서 새 위치 한 곳 이상으로 복사합니다. **Array**(배열)은 간격이 같은 사본을 한 줄로 배치합니다. |
| <img src="../../../../assets/icons/rotate.svg" width="24" alt=""> | Rotate(회전) | `ROTATE` (`RO`) | 기준점을 중심으로 객체를 회전합니다. **Copy**(복사)는 원본을 유지하고, **Reference**(참조)는 알고 있는 각도에서 새 각도로 회전합니다. |
| <img src="../../../../assets/icons/scale.svg" width="24" alt=""> | Scale(축척) | `SCALE` (`SC`) | 기준점을 중심으로 객체의 크기를 조정합니다. **Copy**(복사)는 원본을 유지하고, **Reference**(참조)는 알고 있는 길이가 새 길이가 되도록 축척을 조정합니다. |
| <img src="../../../../assets/icons/mirror.svg" width="24" alt=""> | Mirror(대칭) | `MIRROR` (`MI`) | 두 점을 지나는 선을 기준으로 객체를 대칭시키고, 원본을 유지할지 묻습니다. `MIRRTEXT`가 1이 아니면 문자는 읽을 수 있는 상태로 유지됩니다. |
| <img src="../../../../assets/icons/stretch.svg" width="24" alt=""> | Stretch(신축) | `STRETCH` (`S`) | 걸침 윈도우 안의 점을 이동하고, 그 점에 연결된 부분을 신축합니다. 윈도우 안에 완전히 들어 있는 객체는 이동합니다. |
| <img src="../../../../assets/icons/modify_align.svg" width="24" alt=""> | Align(정렬) | `ALIGN` (`AL`) | 원본 점을 대상점에 맞춰 객체를 이동하고 회전하며, 원하면 축척도 조정합니다. |
| | 이동, 복사, 회전, 축척 조정 | `MOCORO` | 반복되는 하나의 프롬프트에서 하나의 기준점을 중심으로 객체를 이동, 복사, 회전하고 축척을 조정합니다. 리본 버튼이 없으므로 명령을 직접 입력합니다. |

## 자르기, 연장, 끊기, 결합

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/trim.svg" width="24" alt=""> | Trim(자르기) | `TRIM` (`TR`) | 객체를 다른 객체와 만나는 곳까지 잘라 냅니다. |
| <img src="../../../../assets/icons/extend.svg" width="24" alt=""> | Extend(연장) | `EXTEND` (`EX`) | 객체를 다른 객체와 만나는 곳까지 늘입니다. |
| <img src="../../../../assets/icons/modify_break.svg" width="24" alt=""> | Break(끊기) | `BREAK` (`BR`) | 객체에서 두 점 사이의 부분을 제거합니다. |
| <img src="../../../../assets/icons/modify_breakatpoint.svg" width="24" alt=""> | Break at Point(점에서 끊기) | `BREAKATPOINT` | 한 점에서 객체를 둘로 나눕니다. |
| <img src="../../../../assets/icons/modify_join.svg" width="24" alt=""> | Join(결합) | `JOIN` (`J`) | 끝과 끝이 만나는 선, 호, 폴리라인, 스플라인을 하나의 객체로 결합합니다. |
| <img src="../../../../assets/icons/modify_lengthen.svg" width="24" alt=""> | Lengthen(길이 조정) | `LENGTHEN` (`LEN`) | 선이나 호의 길이를 **Delta**(증분), **Percent**(퍼센트), **Total**(전체) 길이로 변경하거나 **Dynamic**(동적) 방식으로 변경합니다. |

**자르기와 연장의 모드.** **Quick**(빠른 작업) 모드에서는 모든 객체가 절단 모서리 역할을 합니다. 제거할 부분을 클릭하거나 그 위로 끌기만 하면 됩니다. **Standard**(표준) 모드에서는 먼저 절단 모서리(또는 경계 모서리)를 선택한 다음 자를 부분(또는 연장할 부분)을 선택합니다. 자르기에서 Shift 키를 누르고 있으면 자르는 대신 연장하고, 연장에서 누르고 있으면 연장하는 대신 자릅니다. `EXTRIM`은 절단 객체의 한쪽에 있는 모든 것을 한 번에 자릅니다.

## 간격띄우기

<img src="../../../../assets/icons/offset.svg" width="24" alt=""> `OFFSET` (`O`)은 일정한 거리만큼 떨어진 평행 사본을 만듭니다. 평행선, 동심원과 동심호, 더 크거나 작은 폴리라인을 만들 수 있습니다.

거리를 입력하고 객체를 선택한 다음 사본을 놓을 쪽을 클릭합니다. **Through**(통과점)은 거리 대신 지정한 점을 지나도록 사본을 놓습니다. **Erase**(지우기)는 간격띄우기 후 원본을 제거합니다. **Layer**(레이어)는 사본을 현재 레이어에 놓을지 원본의 레이어에 놓을지 정합니다. **Multiple**(다중)은 사본을 계속 만들며, 각 사본은 바로 앞의 사본에서 같은 거리만큼 떨어집니다.

## 모깎기와 모따기

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/fillet.svg" width="24" alt=""> | Fillet(모깎기) | `FILLET` (`F`) | 두 객체 사이의 구석을 설정한 반지름의 호로 둥글게 합니다. 반지름이 0이면 뾰족한 구석이 됩니다. |
| <img src="../../../../assets/icons/chamfer.svg" width="24" alt=""> | Chamfer(모따기) | `CHAMFER` (`CHA`) | 구석을 직선 모서리로 비스듬히 깎습니다. 두 거리 또는 거리와 각도로 지정합니다. |
| | Blend(곡선 혼합) | `BLEND` (`BLE`) | 두 곡선의 끝을 매끄러운 스플라인으로 잇습니다. |

모깎기와 모따기는 선, 호, 원, 폴리라인, 구성선, 광선에 사용할 수 있습니다. **Polyline**(폴리라인)은 폴리라인의 모든 구석을 한 번에 처리합니다. 솔리드 모서리는 [3D 모델링](3D-Modelling.md#모서리)을 참고하십시오.

## 배열

<img src="../../../../assets/icons/array_rect.svg" width="24" alt=""> `ARRAY` (`AR`)는 일정한 패턴으로 여러 개의 사본을 만듭니다.

| | 배열 | 명령 |
|---|---|---|
| <img src="../../../../assets/icons/array_rect.svg" width="20" alt=""> | Rectangular(직사각형): 행, 열, 레벨 | `ARRAYRECT` |
| <img src="../../../../assets/icons/array_polar.svg" width="20" alt=""> | Polar(원형): 중심 둘레 | `ARRAYPOLAR` |
| <img src="../../../../assets/icons/array_path.svg" width="20" alt=""> | Path(경로): 곡선을 따라 | `ARRAYPATH` |

배열은 **연관** 객체입니다. 즉 나중에 편집할 수 있는 하나의 객체로 유지됩니다. 배열을 선택하면 리본이나 특성 팔레트에서 개수와 간격을 변경하거나 그립을 끌 수 있습니다. `ARRAYEDIT`는 항목을 하나씩 대치하거나 편집합니다. 배열을 분해하면 개별 객체가 됩니다.

## 지우기, 분해, 실행 취소

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/erase.svg" width="24" alt=""> | Erase(지우기) | `ERASE` (`E`), **Delete** 키 | 객체를 삭제합니다. `OOPS`는 마지막으로 지운 객체들을 되살립니다. |
| <img src="../../../../assets/icons/explode.svg" width="24" alt=""> | Explode(분해) | `EXPLODE` (`X`) | 블록, 폴리라인, 치수, 해치, 배열을 구성 요소로 나눕니다. |
| <img src="../../../../assets/icons/ui/undo.svg" width="24" alt=""> | Undo(실행 취소) | `UNDO` (`U`), **Ctrl+Z** | 마지막 명령과 그 명령이 변경한 모든 것을 실행 취소합니다. **Ctrl+Y** 또는 **Ctrl+Shift+Z**를 누르면 다시 실행합니다. |

## 폴리라인과 스플라인

<img src="../../../../assets/icons/modify_pedit.svg" width="24" alt=""> `PEDIT` (`PE`)는 폴리라인을 편집합니다. 폴리라인을 닫거나 열고, 세그먼트를 결합하고, 폭을 설정하고, 정점을 편집하고, 정점에 곡선이나 스플라인을 맞추거나, 다시 직선으로 되돌립니다. 선과 호를 폴리라인으로 바꿀 수도 있습니다.

<img src="../../../../assets/icons/modify_splinedit.svg" width="24" alt=""> `SPLINEDIT` (`SPE`)는 스플라인을 편집합니다. 맞춤점, 조정 정점, 닫기, 부드러운 정도, 방향을 다룹니다.

<img src="../../../../assets/icons/modify_reverse.svg" width="24" alt=""> `REVERSE`는 선, 폴리라인, 스플라인, 나선의 방향을 반대로 바꿉니다. 방향은 문자가 들어간 선종류와 경로 배열에서 중요합니다.

## 그리기 순서

<img src="../../../../assets/icons/modify_draworder.svg" width="24" alt=""> `DRAWORDER` (`DR`)는 어느 객체를 위에 그릴지 설정합니다. 맨 앞으로 가져오거나, 맨 뒤로 보내거나, 다른 객체의 위나 아래에 놓을 수 있습니다. `TEXTTOFRONT`는 모든 문자와 치수를 한 번에 맨 위로 가져오고, `HATCHTOBACK` (`HB`)은 모든 해치를 맨 뒤로 보냅니다.

## 정리

<img src="../../../../assets/icons/overkill.svg" width="24" alt=""> `OVERKILL`은 중복되거나 겹치는 선, 호, 폴리라인을 제거하고 동일선상의 조각을 병합합니다.

## 그립

실행 중인 명령이 없을 때 객체를 선택하면 객체의 주요 점에 작은 사각형이 나타납니다. 이것이 **그립**입니다. 그립을 클릭하고 커서를 움직이면 그 자리에서 객체를 변경할 수 있습니다. 끝점을 옮기고, 구석을 신축하고, 원의 크기를 조정하고, 중심 그립으로 객체 전체를 이동합니다. **Shift** 키를 누른 채 그립을 클릭하면 여러 그립을 함께 활성화할 수 있습니다.

**Dynamic Input**(동적 입력)이 켜져 있으면(**F12**) 선의 끝이나 폴리라인의 정점을 신축하는 동안 세그먼트의 길이 변화량, 길이, 각도, 각도 변화량이 한 번에 두 개씩 표시됩니다. **Tab** 키를 누르면 다음 값으로 이동하고, 폴리라인의 정점에서는 이어서 반대쪽 세그먼트로 넘어갑니다. 호의 끝에서는 길이와 호의 사이각 다음에 반지름도 표시되고, 호의 가운데 그립에서는 반지름만 표시됩니다. 값을 입력하고 **Enter** 키를 누르면 그립이 그 위치에 놓입니다. 어떤 값을 표시하고 한 번에 몇 개를 표시할지는 제도 설정의 동적 입력 탭에서 설정합니다(`DYNDIGRIP`, `DYNDIVIS`).

그립 위에 커서를 올리면 그 그립으로 할 수 있는 작업이 메뉴로 표시됩니다. 예를 들어 정점을 추가하거나 제거하고, 직선 세그먼트를 호로 바꾸고, 길이를 조정할 수 있습니다. 새 반지름처럼 메뉴에서 묻는 값에는 단위 이름과 산술식을 쓸 수 있습니다(`2m+45cm`, `50g`). [숫자 입력](Precision-Drawing.md#숫자-입력)을 참고하십시오. 동적 블록, 배열, 표, UCS 아이콘에는 고유한 그립이 있습니다.

## 특성과 특성 일치

<img src="../../../../assets/icons/properties.svg" width="24" alt=""> **Properties**(특성) (**Ctrl+1**)는 선택한 객체의 모든 정보를 표시하며, 레이어, 색상, 좌표, 반지름, 문자 내용 등을 변경할 수 있습니다.

<img src="../../../../assets/icons/match_prop.svg" width="24" alt=""> `MATCHPROP` (`MA`)은 한 객체의 특성을 다른 객체에 복사합니다. 원본을 선택한 다음 대상을 선택합니다. **Settings**(설정)에서 복사할 특성을 선택합니다.

<img src="../../../../assets/icons/modify_setbylayer.svg" width="24" alt=""> `SETBYLAYER`는 객체의 색상, 선종류, 선가중치, 투명도를 ByLayer로 되돌립니다.

## 클립보드

**Ctrl+C**, **Ctrl+X**, **Ctrl+V**는 도면 사이에서 복사하고, 잘라내고, 붙여넣습니다. **Ctrl+Shift+C**는 지정한 기준점을 사용하여 복사하고, **Ctrl+Shift+X**는 지정한 기준점을 사용하여 잘라냅니다. **Ctrl+Shift+V**는 블록으로 붙여넣습니다. `PASTEORIG`는 원본과 같은 좌표에 붙여넣습니다.
