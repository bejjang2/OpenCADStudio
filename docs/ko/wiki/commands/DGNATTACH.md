---
summary: DGN 파일을 도면에 언더레이로 부착합니다.
related: DGNADJUST, DGNCLIP, DGNIMPORT, PDFATTACH, DWFATTACH
ribbon: 삽입(Insert) 탭 › 참조(Reference) 패널
---

## 사용법
1. 파일 대화상자에서 DGN 파일을 선택합니다.
2. 부착 대화상자에서 모델, 변환 단위, 경로 유형을 선택합니다. 삽입점, 축척, 회전은 값을 입력하거나 화면에서 지정하도록 선택합니다.
3. **Attach**(부착)을 클릭합니다.
4. 값을 화면에서 지정하도록 선택했으면 도면에서 지정합니다.

## 명령행 형식
`-DGNATTACH`는 모든 항목을 명령행에서 물으므로 스크립트에 적합합니다:
1. `Path to DGN file to attach:` 파일 경로를 입력합니다.
2. `Enter name of model or [?]:` 모델 이름을 입력하거나, Enter 키를 눌러 첫 번째 모델을 사용하거나, `?`를 입력하여 모델 목록을 표시합니다.
3. `Specify conversion units [Master/Sub] <Master>:` **Master**(주 단위) (`M`)는 파일의 주 단위를 사용합니다. **Sub**(하위 단위) (`S`)는 하위 단위가 도면 단위가 되도록 언더레이의 축척을 조정합니다.
4. `Specify insertion point:` 점을 지정합니다.
5. `Specify scale factor or [Unit]:` 축척 비율을 입력하거나(`=1/50`, 단위 이름은 사용할 수 없음) `U`를 입력하여 단위(MM, Centimeter, Meter, Kilometer, Inch, Foot, Yard, MILe, Unitless)를 선택합니다.
6. `Specify rotation:` 도면의 각도 단위로 각도를 입력하거나, 단위를 붙여 입력하거나(`100g`), Enter 키를 누릅니다.

## 참고
- [`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 `DGNATTACH`도 명령행 형식을 사용합니다.
- `DGNATTACH` 뒤에 파일 이름을 입력하면 파일 대화상자를 건너뛰고 나머지를 명령행에서 묻습니다.
- 언더레이는 파일에 대한 참조이며, 파일의 요소는 도면에 복사되지 않습니다. 요소를 객체로 가져오려면 [`DGNIMPORT`](DGNIMPORT.md)를 사용합니다.
- 꺾쇠괄호 안의 기본 회전 각도는 도면의 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 사용하고, 기본 축척 비율은 소수점 아래 [`LUPREC`](../sysvars/LUPREC.md) 자리의 십진수입니다.
