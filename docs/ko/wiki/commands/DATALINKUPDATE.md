---
summary: 링크된 표를 원본 파일에서 업데이트하거나 링크된 표를 원본 파일에 다시 씁니다.
related: DATALINK, DATAEXTRACTION
ribbon: 삽입(Insert) 탭 › 연결 및 추출(Linking & Extraction) 패널
---

## 사용법
1. 옵션 [Update data link/Write data link] <Update data link>를 선택합니다. Enter 키를 누르면 업데이트합니다.
2. **Update data link**(데이터 링크 업데이트): 링크된 표를 선택하고 Enter 키를 누르거나, 링크 이름으로 업데이트하거나 모든 링크를 업데이트하는 옵션을 입력합니다.
3. **Write data link**(데이터 링크 쓰기): 링크된 표를 선택하고 Enter 키를 누릅니다.

찾은 객체의 개수와 업데이트되거나 기록된 객체의 개수가 명령행에 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Update data link**(데이터 링크 업데이트) (`U`) | 원본 파일을 읽고 표를 새로 고칩니다. 리본에서는 **Download from Source**(원본에서 다운로드)입니다. |
| **Write data link**(데이터 링크 쓰기) (`W`) | 표의 내용을 원본 파일에 다시 씁니다. 리본에서는 **Upload to Source**(원본으로 업로드)입니다. |
| **Data link**(데이터 링크) (`D`) | 데이터 링크 이름을 묻고 그 링크를 사용하는 표를 업데이트합니다. 도면의 데이터 링크를 나열하려면 `?`를 입력합니다. |
| **all data linKs**(모든 데이터 링크) (`K`) | 도면에 있는 모든 링크된 표를 업데이트합니다. |

## 참고
- 데이터 링크가 있는 표만 선택할 수 있습니다.
- 쓰기는 CSV 및 텍스트 원본에서만 동작하며, 링크에서 원본 파일에 쓰기를 허용한 경우에만 가능합니다([`DATALINK`](DATALINK.md)에서 설정).
- [`DATAEXTRACTION`](DATAEXTRACTION.md)으로 만든 표는 저장된 추출을 다시 실행하여 새로 고칩니다.
- 도면에 데이터 링크가 없으면 이를 알리고 [`DATALINK`](DATALINK.md)를 사용하도록 안내합니다.
