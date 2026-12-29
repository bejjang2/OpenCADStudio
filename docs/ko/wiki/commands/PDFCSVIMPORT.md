---
summary: CSV 검수/재정의 테이블을 읽어 CAD 객체를 유지·제자리 수정·삭제·추가하고 단일 Undo 단계로 원자적 반영합니다.
related: PDFCSVEXPORT, PDFIMPORT, RASTERTRACE, SAVEAS
---

## 사용법
```text
PDFCSVIMPORT [overrides.csv]
```

데스크톱에서 경로 없이 실행하면 파일 선택 대화상자가 열립니다. [`PDFCSVEXPORT`](PDFCSVEXPORT.md)로 만든 CSV를 읽으며, **UTF-8(BOM 포함/미포함)** 및 **한글 Excel에서 저장한 CP949/EUC-KR** 인코딩을 모두 지원합니다.

## 동작 (`action`)
| `action` | 동작 |
|---|---|
| `KEEP` | 객체를 변경하지 않고 그대로 둡니다. |
| `UPDATE` | `handle`과 일치하는 객체에서 **변경된 칸만 제자리에서 수정**합니다. 문자 스타일, 정렬, 선종류 등 표에 없는 속성은 유지됩니다. `entity_type`(`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`, `SPLINE`, `MTEXT`)을 다른 종류로 바꾸면 새 객체로 교체합니다. |
| `DELETE` | `handle`과 일치하는 객체를 삭제합니다. |
| `ADD` | 새 객체를 생성합니다(`handle`을 비우거나 `NEW`로 입력). |

## 참고
- `UPDATE` 행의 빈 칸은 아무것도 바꾸지 않습니다. 문자를 지우려면 해당 행의 `action`을 `DELETE`로 설정하세요.
- 한 줄 `TEXT` 객체는 표에 `MTEXT`로 표시되지만 그대로 `TEXT`로 유지됩니다. 줄바꿈이 추가되면 같은 모양의 `MTEXT`로 변환됩니다.
- 잠긴 레이어에 있는 객체는 수정·삭제하지 않으며, 건너뛴 객체 수를 명령행에 안내합니다.
- `points` 열은 세미콜론(`;`)으로 구분된 `x:y` 쌍을 받습니다. `LWPOLYLINE` 정점은 선택적 호 bulge(`x:y:bulge`)도 지원하며, 새 `SPLINE`이나 정점 수가 바뀐 `SPLINE`에는 유효한 클램프드 균일 B-spline 노트 벡터를 자동 생성합니다.
- 검증은 원자적(atomic)입니다. 어느 한 행이라도 오류가 있으면 정확한 `line N:` 오류를 표시하고 도면을 전혀 변경하지 않습니다. `KEEP` 행은 검사하지 않으며, `DELETE` 행은 `handle`만 확인합니다.
- 앞쪽 작은따옴표(`'`)는 스프레드시트의 자동 변환을 막기 위한 표시이며 실제 문자에 포함되지 않습니다(파일에서 `''85`는 실제 문자 `'85`를 의미).
- Excel에서 저장할 때는 파일 형식을 **`CSV UTF-8`** 로 유지하세요. 다른 CSV 형식은 Windows 코드 페이지 밖 문자(예: `—`)를 `?`로 바꿉니다.
- Excel은 숫자를 10자리로 반올림하며, 32,759자를 넘는 `points`를 잘라 버립니다. 이렇게 잘린 폴리라인·스플라인은 Excel로 저장한 표에서 유지(`KEEP`)·삭제(`DELETE`)만 가능하며 수정(`UPDATE`)은 거부됩니다.
- 한글 문자와 레이어명은 자동으로 Unicode NFC 완성형으로 정규화됩니다. 새로 추가한 한글 문자나, 원래 한글이 없던 문자가 한글 미지원 글꼴을 쓰고 있는 경우에 한글 지원 스타일(`PDF Korean`)이 적용됩니다.
