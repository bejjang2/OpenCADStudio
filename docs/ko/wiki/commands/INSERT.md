---
summary: 블록 팔레트에서 도면에 블록을 삽입합니다.
related: BLOCKSPALETTE, BLOCK, WBLOCK, MINSERT, EXPLODE, BEDIT
ribbon: 삽입(Insert) 탭 › 블록(Block) 패널
web: -INSERT 프롬프트에 이름을 입력하여 도면 파일을 삽입하는 기능은 웹 앱에서 사용할 수 없습니다.
---

## 사용법
1. `INSERT`를 실행합니다. 블록 팔레트가 **Current Drawing**(현재 도면) 탭으로 열립니다.
2. 팔레트에서 블록을 클릭합니다. 어떤 값을 물을지는 팔레트의 옵션에 따라 정해집니다.
3. 삽입점을 지정하거나 옵션을 입력합니다.
4. 축척과 회전 프롬프트가 남아 있으면 답합니다.
5. 블록에 속성이 있으면 속성마다 값을 입력하거나, Enter 키를 눌러 기본값을 유지합니다.

## 명령행 형식
`-INSERT`는 전체가 명령행에서 실행되며 스크립트에 적합합니다. 같은 줄에 값을 함께 입력한 `INSERT`(`INSERT Door 40,20 1 1 0`)도 같습니다.

1. `Enter block name or [?] <last>:` 블록 이름을 입력하거나, 입력하는 동안 표시되는 목록에서 선택합니다. `?`를 입력하면 블록 목록이 표시됩니다. 그 이름의 블록이 없으면 같은 이름의 DWG 파일을 찾아 그 도면을 블록으로 가져옵니다.
2. `Specify insertion point or [Basepoint/Scale/X/Y/Z/Rotate/Explode/REpeat]:`
3. `Enter X scale factor, specify opposite corner, or [Corner/XYZ] <1>:`
4. `Enter Y scale factor <use X scale factor>:`
5. `Specify rotation angle <0>:`
6. 블록에 속성이 있으면 속성 값을 입력합니다.

| 옵션 | 기능 |
|---|---|
| **Basepoint**(기준점) (`B`) | 이번 삽입에 사용할 블록의 기준점을 다르게 지정합니다. |
| **Scale**(축척) (`S`) | 블록을 배치하기 전에 X, Y, Z에 적용할 하나의 축척 비율을 설정합니다. |
| **X** / **Y** / **Z** (`X`, `Y`, `Z`) | 블록을 배치하기 전에 한 축의 축척 비율을 설정합니다. 나머지 축은 1로 유지됩니다. |
| **Rotate**(회전) (`R`) | 블록을 배치하기 전에 회전 각도를 설정합니다. |
| **Explode**(분해) (`E`) | 블록을 개별 객체로 삽입합니다. |
| **REpeat**(반복) (`RE`) | 같은 블록을 계속 삽입합니다. 각 블록에 축척과 회전을 따로 지정할지 묻습니다. |
| **Corner**(구석) (`C`) | 반대쪽 구석점으로 X 및 Y 축척을 설정합니다. |
| **XYZ** | X, Y, Z 축척 비율을 각각 묻습니다. |

## 참고
- 블록에 사용할 수 있는 삽입점이 둘 이상이면 프롬프트에 표시되며, Ctrl 키로 삽입점을 차례로 전환합니다.
- 축척 비율은 0이 아니어야 합니다.
- 축척을 입력할 때 산술식(`=1/50`)은 쓸 수 있지만 단위 이름은 쓸 수 없습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
