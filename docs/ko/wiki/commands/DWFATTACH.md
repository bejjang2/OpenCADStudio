---
summary: DWF 또는 DWFx 파일의 시트를 도면에 언더레이로 부착합니다.
related: DWFADJUST, DWFCLIP, PDFATTACH, DGNATTACH, ATTACH
ribbon: 삽입(Insert) 탭 › 참조(Reference) 패널
---

## 사용법
1. `DWFATTACH`를 실행합니다. 파일 선택기가 열립니다. DWF 또는 DWFx 파일을 선택합니다.
2. 부착 대화상자가 열립니다. 파일의 시트가 축소판 이미지로 표시되고, 파일 이름, **Browse...**(찾아보기) 버튼, 시트 수가 함께 표시됩니다.
3. 부착할 시트를 선택합니다. 대화상자에 시트 크기가 표시됩니다.
4. **Placement**(배치 위치)에서 **Insertion point**(삽입점), **Scale**(축척), **Rotation**(회전)을 설정합니다. 값을 명령행에서 지정하려면 해당 값의 **On screen**(화면에서 지정)을 켭니다.
5. **Path type**(경로 유형)을 선택합니다: **Full path**(전체 경로), **Relative path**(상대 경로), **No path**(경로 없음). **File details**(파일 세부 정보)에는 파일을 찾은 위치와 저장될 경로가 표시됩니다.
6. **Attach**(부착)을 클릭합니다. **On screen**(화면에서 지정)으로 남겨 둔 값의 프롬프트에 답합니다.

## 명령행 형식
`-DWFATTACH`는 대화상자 없이 작동하므로 스크립트에 적합합니다. `DWFATTACH` 뒤에 파일 이름을 입력할 수도 있습니다. 프롬프트는 다음과 같습니다:

1. **Path to DWF file to attach**(부착할 DWF 파일의 경로): 파일 경로를 입력합니다. 이름에 확장자가 없으면 `.dwf`가 추가됩니다.
2. **Enter name of sheet or [?]**(시트 이름 입력 또는 [?]): 시트 이름을 입력하거나, Enter 키를 눌러 첫 번째 시트를 사용합니다. `?`를 입력하면 시트 목록이 표시됩니다(와일드카드 사용 가능).
3. **Specify insertion point**(삽입점 지정).
4. **Specify scale factor or [Unit]**(축척 비율 지정 또는 [단위]): 축척 비율을 입력하거나(`=1/50`, 단위 이름은 사용할 수 없음), `U`를 입력하여 시트를 측정한 단위(MM, Centimeter, Meter, Kilometer, Inch, Foot, Yard, MILe, Unitless)를 선택합니다. 단위를 선택하면 기준 크기가 표시됩니다.
5. **Specify rotation**(회전 각도 지정): 도면의 각도 단위로 각도를 입력하거나, 단위를 붙여 입력합니다(`100g`). 마지막으로 사용한 회전 각도가 기본값입니다.

## 참고
- [`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 `DWFATTACH`는 명령행 형식을 사용합니다.
- 리본의 **Attach Underlay**(언더레이 부착) 드롭다운에서는 PDF, 이미지, DGN, 포인트 클라우드 파일도 선택할 수 있습니다.
- 부착한 뒤 페이드와 대비는 [`DWFADJUST`](DWFADJUST.md)로, 자르기는 [`DWFCLIP`](DWFCLIP.md)으로 조정합니다.
- DWF 시트의 래스터 이미지는 시트가 그리는 순서대로 언더레이와 함께 표시되고 플롯됩니다.
- 꺾쇠괄호 안의 기본 회전 각도는 도면의 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 사용하고, 기본 축척 비율은 소수점 아래 [`LUPREC`](../sysvars/LUPREC.md) 자리의 십진수입니다.
