---
summary: 빈 표, 표 스타일의 시작 표, 데이터 링크 또는 데이터 추출로 표를 삽입합니다.
related: TABLESTYLE, TABLEDIT, DATALINK, DATAEXTRACTION
ribbon: 주석(Annotate) 탭 › 표(Tables) 패널
---

## 사용법
1. `TABLE`을 입력합니다. 표 삽입 대화상자가 열립니다.
2. **Table style**(표 스타일)을 선택합니다. **Table Style…**(표 스타일)을 클릭하면 표 스타일 관리자가 열립니다.
3. **Insert options**(삽입 옵션)에서 시작 방법을 선택합니다:
   - **Start from empty table**(빈 표에서 시작)
   - **Start from table style**(표 스타일에서 시작) (스타일의 시작 표를 사용합니다. 유지할 항목을 선택하고 행이나 열을 더 추가합니다)
   - **Start from data link**(데이터 링크에서 시작) (링크를 선택합니다. **Manage…**(관리)를 클릭하면 데이터 링크 관리자가 열립니다)
   - **Start from data extraction**(데이터 추출에서 시작)
4. **Insertion behavior**(삽입 동작)에서 **Specify insertion point**(삽입점 지정) 또는 **Specify window**(윈도우 지정)을 선택합니다.
5. **Column & row settings**(열 및 행 설정)에서 **Columns**(열), **Column width**(열 폭), **Data rows**(데이터 행), **Row height**(행 높이, 줄 수 단위)를 설정합니다. 열 폭은 도면 단위의 길이이고(`2cm`), 개수는 정수입니다(`=2*3`). 내용을 해석할 수 없는 상자에는 빨간색 테두리가 표시됩니다.
6. **Set cell styles**(셀 스타일 설정)에서 **First row**(첫 번째 행), **Second row**(두 번째 행), **All other rows**(기타 모든 행)의 셀 스타일을 선택합니다.
7. OK(확인)를 클릭한 다음 삽입점을 지정하거나 윈도우의 두 구석을 지정합니다.

## 명령행 형식
`-TABLE`은 모든 내용을 명령행에서 물으므로 스크립트에 적합합니다. `TABLE`과 같은 줄에 열 개수를 입력해도(`TABLE 3 4 0,0`) 같습니다:
1. 현재 표 스타일, 셀 폭, 셀 높이가 표시됩니다.
2. `Enter number of columns or [Auto/from Style/data Link]`
3. `Enter number of rows or [Auto]`
4. `Specify insertion point or [Style/Width/Height]` (Auto(자동)이면 `Specify first corner`와 `Specify second corner`).

| 옵션 | 기능 |
|---|---|
| **Auto**(자동) | 직접 그린 윈도우로 열이나 행의 개수를 계산합니다. |
| **from Style**(스타일에서) | 표 스타일의 시작 표에서 시작합니다. 그다음 **Style**(스타일), **Rows**(행, 추가 행), **Columns**(열, 추가 열), **Options**(옵션)을 선택할 수 있습니다. Options에서는 **Label text**(레이블 문자), **Data text**(데이터 문자), **Formulas**(수식), **fIelds**(필드), **data liNks**(데이터 링크), **Blocks**(블록), **cell style Overrides**(셀 스타일 재지정)을 유지할지 각각 Yes/No로 정합니다. |
| **data Link**(데이터 링크) | 데이터 링크의 이름을 입력하여(`?`를 입력하면 나열됩니다) 그 링크로 표를 채웁니다. |
| **Style**(스타일) | 표 스타일 이름을 입력합니다. |
| **Width**(폭) | 셀 폭을 입력합니다. |
| **Height**(높이) | 최소 셀 높이를 줄 수로 입력합니다. |

## 참고
- 대화상자는 다음 표를 위해 열, 행, 폭, 높이 값을 기억합니다.
- **from Style**을 사용하려면 시작 표가 있는 표 스타일이 필요합니다. 없으면 [`TABLESTYLE`](TABLESTYLE.md)로 추가하라는 안내가 표시됩니다.
- **data Link**를 사용하려면 도면에 데이터 링크가 있어야 합니다. [`DATALINK`](DATALINK.md)로 만듭니다.
- 명령행(`-TABLE`)에서 꺾쇠괄호 안의 기본 셀 폭은 도면의 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을 사용합니다.
