---
summary: 필드 대화상자를 열고, 선택한 필드를 스스로 갱신되는 여러 줄 문자로 배치합니다.
related: UPDATEFIELD, MTEXT, TEXT
ribbon: 삽입(Insert) 탭 › 데이터(Data) 패널
---

## 사용법
1. `FIELD`를 입력합니다. 필드 대화상자가 열립니다.
2. **Category**(범주)를 선택한 다음 필드 이름을 선택합니다. 형식과 옵션을 설정합니다. 설정하는 동안 **Preview**(미리보기)와 **Field expression**(필드 표현식)이 갱신됩니다.
3. **Insert**(삽입)을 클릭합니다.
4. `Specify start point or [Height/Justify]:`에서 문자를 놓을 위치를 클릭합니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Height**(높이) (`H`) | 문자 높이를 입력하거나 두 점을 지정합니다. |
| **Justify**(자리맞추기) (`J`) | 부착점을 선택합니다: `TL`, `TC`, `TR`, `ML`, `MC`, `MR`, `BL`, `BC` 또는 `BR`. 기본값은 `TL`입니다. |

## 필드 범주
| 범주 | 필드 |
|---|---|
| 날짜 및 시간 | CreateDate, Date, PlotDate, SaveDate |
| 문서 | Author, Comments, Filename, Filesize, HyperlinkBase, Keywords, LastSavedBy, Subject, Title |
| 링크됨 | Hyperlink |
| 객체 | BlockPlaceholder, Count, CountInArea, Formula, NamedObject, Object |
| 기타 | DieselExpression, SystemVariable |
| 플롯 | DeviceName, Login, PageSetupName, PaperSize, PlotDate, PlotOrientation, PlotScale, PlotStyleTable 등 |

**All**(모두)는 모든 필드를 표시합니다.

## 명령행 형식
`-FIELD`는 이미 도면에 있는 문자에 필드를 넣으므로 스크립트에 적합합니다. 핸들은 문자, 여러 줄 문자, 속성 또는 속성 정의의 16진수 핸들입니다.

| 입력 | 기능 |
|---|---|
| `-FIELD <handle>` | 객체에 있는 필드를 표시합니다. |
| `-FIELD <handle> FILENAME` | 도면 파일의 이름을 표시합니다. |
| `-FIELD <handle> DATE <format>` | 날짜를 표시합니다. 예: `DATE "yyyy-MM-dd"`. |
| `-FIELD <handle> CODE <expression>` | 필드 표현식을 표시합니다. 예: `CODE "\AcVar CustomDP.Client"`. 앞뒤의 `%<`와 `>%`는 생략할 수 있습니다. |

객체를 읽는 필드는 명령행에서 객체를 지정할 수 없으므로 대화상자를 사용해야 합니다.

속성 정의에 넣은 필드는 그 뒤에 삽입하는 블록에 적용됩니다. 이미 배치한 블록에도 적용하려면 [`ATTSYNC`](ATTSYNC.md)를 실행합니다. 그러면 해당 속성에 입력되어 있던 값이 필드로 바뀝니다.

## 참고
- 추가 형식에 있는 **Conversion factor**(변환 계수)에는 산술식(`=1/25.4`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. 필드에는 계산된 숫자가 저장됩니다.
- **Object**(객체) 필드는 대화상자에서 **Select object**(객체 선택)을 클릭하고 도면에서 객체를 선택한 다음, 표시할 특성을 선택합니다.
- **Formula**(수식) 필드는 **Average**(평균), **Sum**(합계), **Count**(개수), **Cell**(셀) 버튼으로 표의 셀 또는 셀 범위를 선택할 수 있습니다.
- 문자는 현재 문자 스타일로 배치됩니다.
- 필드 값을 새로 고치려면 [`UPDATEFIELD`](UPDATEFIELD.md)를 사용합니다.
- 꺾쇠괄호 안의 기본 문자 높이는 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다.
- 필드는 그 문자, 블록 또는 속성 정의가 다른 도면으로 갈 때 함께 이동합니다. 복사하여 붙여넣기, `WBLOCK`, 파일의 `INSERT`, 블록 팔레트와 도구 팔레트를 사용할 때 모두 그렇습니다.
