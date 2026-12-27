# 지시선과 표

## 다중지시선

다중지시선은 무언가를 가리키는 화살표와 선이며, 반대쪽 끝에 문자나 블록이 있습니다. 하나의 다중지시선에 지시선이 여러 개 있을 수 있습니다.

| | 도구 | 명령 | 기능 |
|---|---|---|---|
| <img src="../../../../assets/icons/mleader.svg" width="24" alt=""> | Multileader(다중지시선) | `MLEADER` (`MLD`) | 다중지시선을 그립니다. 화살촉, 연결선, 내용 중 어느 것이든 먼저 배치할 수 있습니다. |
| <img src="../../../../assets/icons/mleader_add.svg" width="24" alt=""> | Add Leader(지시선 추가) | `MLEADEREDIT` (`MLE`) | 다중지시선에 지시선을 추가합니다. |
| <img src="../../../../assets/icons/mleader_remove.svg" width="24" alt=""> | Remove Leader(지시선 제거) | `AIMLEADEREDITREMOVE` | 다중지시선에서 지시선을 제거합니다. |
| <img src="../../../../assets/icons/mleader_align.svg" width="24" alt=""> | Align(정렬) | `MLEADERALIGN` (`MLA`) | 여러 다중지시선을 가지런히 맞춥니다. |
| <img src="../../../../assets/icons/mleader_collect.svg" width="24" alt=""> | Collect(수집) | `MLEADERCOLLECT` (`MLC`) | 내용이 블록인 여러 다중지시선을 하나로 모읍니다. |
| <img src="../../../../assets/icons/leader.svg" width="24" alt=""> | Leader(지시선) | `LEADER` (`LEAD`), `QLEADER` (`LE`) | 예전 방식의 지시선 객체이며, 지금도 많은 도면에서 사용합니다. |

`MLEADERSTYLE` (`MLS`)은 다중지시선 스타일을 관리합니다. 화살촉과 그 크기, 지시선(직선 또는 스플라인), 연결선, 내용(여러 줄 문자, 풍선 같은 블록 또는 없음)을 문자 스타일 및 부착 위치와 함께 설정합니다.

[`KEYNOTE`](../commands/KEYNOTE.md)는 번호가 매겨진 노트 목록을 도면에 보관합니다. 키노트의 태그는 노트 번호를 표시하는 다중지시선이고, 배치의 범례에는 그 배치의 뷰포트에 표시되는 노트가 나열됩니다.

## 표

<img src="../../../../assets/icons/table.svg" width="24" alt=""> `TABLE` (`TB`)은 표를 삽입합니다. 열과 행의 수를 지정한 다음 표를 배치합니다. 빈 표로 시작하거나, 데이터 링크 또는 도면에서 추출한 데이터로 표를 채울 수 있습니다.

### 셀 편집

셀을 클릭하면 선택되고, Shift 키를 누른 채 클릭하거나 끌면 범위가 선택됩니다. 셀이 선택되어 있는 동안 리본에 **Table Cell**(표 셀) 탭이 나타납니다:

| | 도구 |
|---|---|
| <img src="../../../../assets/icons/table_row_above.svg" width="20" alt=""> <img src="../../../../assets/icons/table_row_below.svg" width="20" alt=""> | 위 또는 아래에 행 삽입 |
| <img src="../../../../assets/icons/table_row_delete.svg" width="20" alt=""> | 행 삭제 |
| <img src="../../../../assets/icons/table_col_left.svg" width="20" alt=""> <img src="../../../../assets/icons/table_col_right.svg" width="20" alt=""> | 왼쪽 또는 오른쪽에 열 삽입 |
| <img src="../../../../assets/icons/table_col_delete.svg" width="20" alt=""> | 열 삭제 |
| <img src="../../../../assets/icons/table_merge.svg" width="20" alt=""> <img src="../../../../assets/icons/table_unmerge.svg" width="20" alt=""> | 셀 병합 또는 병합 해제 |
| <img src="../../../../assets/icons/table_cell_borders.svg" width="20" alt=""> | 셀 경계 |
| <img src="../../../../assets/icons/table_align_mc.svg" width="20" alt=""> | 셀 정렬(아홉 가지 위치) |
| <img src="../../../../assets/icons/table_cell_lock.svg" width="20" alt=""> | 내용 또는 형식 잠금 |
| <img src="../../../../assets/icons/table_cell_format.svg" width="20" alt=""> | 데이터 형식: 숫자, 통화, 날짜, 백분율 등 |
| <img src="../../../../assets/icons/table_cell_contents.svg" width="20" alt=""> | 블록 또는 필드 삽입 |
| <img src="../../../../assets/icons/table_cell_formula.svg" width="20" alt=""> | 수식 삽입 |

셀을 두 번 클릭하면 셀에 입력할 수 있습니다(`TABLEDIT`).

셀 도구의 대화상자에서 이중선 간격에는 단위 이름과 산술식(`2mm`, `=1/8`)을 쓸 수 있으며 도면 단위로 적용됩니다. 블록의 축척과 데이터 형식의 변환 계수에는 산술식(`=1/2`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. 블록의 회전은 각도 단위 이름을 쓰지 않으면 도면의 각도 단위를 사용합니다. 셀 자체에 입력하는 값은 이전과 같은 방식으로 읽습니다.

**그립.** 선택한 범위의 그립은 열의 폭과 행의 높이를 변경합니다. 위쪽과 왼쪽 그립은 이웃한 행이나 열과 맞닿은 경계선을 이동합니다. 범위의 구석에 있는 마름모 그립을 끌면 지나간 셀이 채워집니다. 숫자는 연속된 값으로 이어지고, 그 밖의 내용은 복사됩니다.

**수식.** 셀에는 `=A1*B1`이나 `=SUM(B2:B10)`처럼 `=`로 시작하는 수식을 넣을 수 있습니다. 지원되는 함수는 `SUM`, `AVERAGE`, `COUNT`, `MIN`, `MAX`입니다. 수식이 사용하는 셀이 바뀌면 결과가 갱신됩니다.

**표 나누기.** 긴 표는 머리글을 반복하면서 여러 부분으로 나누어 나란히 또는 위아래로 놓을 수 있습니다. 표 아래쪽의 나누기 그립을 끕니다.

### 표 스타일과 데이터

- `TABLESTYLE`은 표 스타일을 관리합니다. 제목, 머리글, 데이터 셀 스타일과 각 스타일의 문자, 경계, 여백, 채우기를 설정합니다.
- `DATALINK` (`DL`)는 표를 외부 스프레드시트나 CSV 파일에 연결하고, `DATALINKUPDATE` (`DLU`)는 표를 새로 고칩니다.
- `DATAEXTRACTION` (`DX`)은 도면에 있는 객체의 특성과 블록 속성을 표나 CSV 파일로 모읍니다.
- `COUNT`는 블록 참조의 개수를 세고 그 결과를 표에 넣을 수 있습니다.

## 기하학적 공차

<img src="../../../../assets/icons/tolerance.svg" width="24" alt=""> `TOLERANCE` (`TOL`)는 형상 제어 프레임을 만듭니다. 프레임에는 공차 기호, 지름 및 재료 조건이 붙은 공차 값, 데이텀 참조가 들어갑니다.
