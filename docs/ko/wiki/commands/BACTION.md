---
summary: 블록 편집기에서 동적 블록의 매개변수에 동작을 추가하고, 그 동작이 변경할 객체를 선택합니다.
related: BPARAMETER, BACTIONSET, BASSOCIATE, BACTIONBAR, BLOOKUPTABLE, BEDIT
---

## 사용법
1. 동작 유형을 입력합니다: **Move**(이동), **Scale**(축척), **Stretch**(신축), **Polar Stretch**(극 신축), **Rotate**(회전), **Flip**(반전), **Array**(배열) 또는 **Lookup**(조회).
2. 매개변수의 끝점을 선택하거나 매개변수 이름을 입력합니다. 동작에 맞는 매개변수만 선택할 수 있습니다.
3. **Stretch**(신축)과 **Polar Stretch**(극 신축)에서는 동작 프레임의 첫 번째 구석과 반대 구석을 지정합니다. 다각형 프레임을 그리려면 **CPolygon**(걸침 다각형)을 입력합니다.
4. 동작을 적용할 객체를 선택한 다음 Enter 키를 누릅니다.
5. **Polar Stretch**(극 신축)에서는 회전만 할 객체를 선택한 다음 Enter 키를 누릅니다.
6. **Array**(배열)에서는 열 사이의 거리를 지정합니다. XY 매개변수이면 행 사이의 거리도 지정합니다. 극 매개변수이면 항목 사이의 거리를 지정합니다.
7. 동작 표식의 위치를 지정합니다.

`BACTION MOVE`처럼 같은 줄에 유형을 지정할 수도 있습니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **CPolygon**(걸침 다각형) | 신축 프레임을 다각형으로 그립니다. 정점을 지정합니다. 마지막 정점을 제거하려면 **Undo**(실행 취소)를 입력하고, 끝내려면 **Close**(닫기)를 입력하거나 Enter 키를 누릅니다. |
| **Base**(기준) / **End**(끝) | Polar Stretch(극 신축)에서 프레임이 속할 매개변수의 점을 선택합니다. |
| **Multiplier**(승수) | Move(이동), Stretch(신축), Polar Stretch(극 신축)에서 매개변수 변화량에 적용할 배율을 설정합니다. |
| **Offset**(간격띄우기) | Move(이동), Stretch(신축), Polar Stretch(극 신축)에서 동작의 각도 간격띄우기를 도면의 각도 단위로 설정합니다. |

## 참고
- 이 명령은 블록 편집기에서 블록이 열려 있을 때만 동작하며, 블록에 동작에 맞는 매개변수가 있어야 합니다. 그렇지 않으면 무엇이 없는지 알려 주는 오류가 표시됩니다.
- **Lookup**(조회)는 조회 동작을 추가하고 조회 테이블로 이어집니다. [`BLOOKUPTABLE`](BLOOKUPTABLE.md)을 참고합니다.
- `BACTIONTOOL`은 같은 명령을 실행합니다. [`BARRAY`](BARRAY.md)는 Array(배열) 유형을 미리 선택한 상태로 이 명령을 시작합니다.
- 꺾쇠괄호 안에 표시되는 기본 거리 승수는 소수점 아래 [`LUPREC`](../sysvars/LUPREC.md) 자리의 십진수입니다.
- 꺾쇠괄호 안에 표시되는 기본 각도 간격띄우기는 도면의 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 따릅니다.
