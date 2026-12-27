---
summary: DWG 또는 DXF 도면이나 IFC 평면도를 외부 참조로 부착합니다.
related: XREF, ATTACH, XCLIP, XOPEN, XRELOAD, EXTERNALREFERENCES
ribbon: 삽입(Insert) 탭 › 참조(Reference) 패널 (외부 참조 부착(Attach XREF))
---

## 사용법
1. `XATTACH`를 실행합니다. 파일 대화상자에서 DWG, DXF, 백업 도면 또는 IFC 파일을 선택합니다.
   명령 뒤에 파일 이름을 입력하면 파일 대화상자를 건너뜁니다. 포인트 클라우드(RCP, RCS 또는 LAS)의 이름을 입력하면 [`POINTCLOUDATTACH`](POINTCLOUDATTACH.md) 대화상자로 넘어갑니다.
2. 외부 참조 부착 대화상자에서 설정을 확인하고 **OK**(확인)을 클릭합니다.
3. **Specify On-screen**(화면에서 지정)으로 표시된 모든 값의 프롬프트에 답합니다.
   - `Specify insertion point or [Scale/X/Y/Z/Rotate/PScale/PX/PY/PZ/PRotate]:`
   - `Enter X scale factor, specify opposite corner, or [Corner/XYZ] <1>:` 및 `Enter Y scale factor <use X scale factor>:`
   - `Specify rotation angle <0>:`

IFC 파일이면 **XREF**가 선택된 상태로 **IFC Floor Plan**(IFC 평면도)가 열립니다. 층을 선택하고 절단 높이와 뷰 깊이를 미터 단위로 입력합니다. 도면 원점을 선택하거나, X와 Y를 도면 단위로 입력하거나, **On screen**(화면에서)를 선택하여 **Attach**(부착)을 클릭한 뒤 삽입점을 지정합니다. 90도 단위 회전을 선택하거나 회전을 도 단위로 입력합니다. 양수 값은 평면도를 삽입점을 중심으로 시계 반대 방향으로 회전합니다.

- **Standard**(표준)은 절단선을 `IFC-CUT`에, 절단면 아래에 보이는 선을 `IFC-PROJECTION`에 배치하며, 대지 형상도 포함합니다. `IFC-TERRAIN`을 사용하는 기존 참조는 원래 레이어 구성을 유지합니다.
- **By object type**(객체 유형별)은 로드된 모델에서 형상이 있는 클래스를 나열합니다. 선택한 평면도는 필요한 레이어만 사용합니다. 예를 들어 `IfcWallStandardCase`와 `IfcWall`은 `IFC-WALL`을 함께 사용합니다.
- **Current layer**(현재 레이어)는 삽입에 도면의 활성 레이어를 사용합니다. 참조 형상은 레이어 0을 통해 이 레이어를 상속합니다.

호스트 DWG 또는 DXF에는 원본 경로, 평면도 설정, 삽입점, 회전이 저장됩니다. 링크된 평면도를 갱신하려면 `XRELOAD`를 사용합니다. 현재 도면에 독립된 사본을 만들려면 대신 **Loose objects**(개별 객체) 또는 **Block**(블록)을 선택합니다.

웹 앱에서는 선택한 IFC의 바이트를 브라우저가 현재 세션 동안 보관합니다. IFC를 갱신하거나 누락된 원본을 제공하려면 파일 이름이 같은 IFC를 페이지에 끌어다 놓은 다음 `XRELOAD`를 실행하거나 외부 참조에서 **Refresh**(새로 고침)을 사용합니다. 새 브라우저 세션에서는 참조된 IFC 파일을 다시 제공해야 합니다.

## 대화상자
| 설정 | 기능 |
|---|---|
| **Name**(이름) / **Browse...**(찾아보기) | 부착할 도면입니다. 찾아보기로 다른 파일을 선택합니다. 미리보기가 표시됩니다. |
| **Reference Type**(참조 유형) | **Attachment**(부착)은 이 도면을 참조하는 도면에서도 참조를 표시하고, **Overlay**(중첩)은 표시하지 않습니다. |
| **Scale**(축척) | X, Y, Z 축척 또는 **Specify On-screen**(화면에서 지정)입니다. **Uniform Scale**(균일 축척)은 세 값을 같게 유지합니다. |
| **Insertion point**(삽입점) | 삽입점의 X, Y, Z 또는 **Specify On-screen**(화면에서 지정)입니다. |
| **Path type**(경로 유형) | 경로를 저장하는 방식입니다: **Full path**(전체 경로), **Relative path**(상대 경로), **No path**(경로 없음). |
| **Rotation**(회전) | 각도 또는 **Specify On-screen**(화면에서 지정)입니다. |
| **Block Unit**(블록 단위) | 부착한 도면의 단위와, 이를 현재 도면의 단위로 변환하는 축척 비율입니다. |
| **Show Details**(상세 정보 표시) | 파일을 찾은 위치와 저장될 경로를 표시합니다. |

## 옵션
| 옵션 | 기능 |
|---|---|
| **Scale**(축척) (`S`), **X**, **Y**, **Z** | 삽입점을 지정하기 전에 축척(모든 축 또는 한 축)을 고정합니다. |
| **Rotate**(회전) (`R`) | 삽입점을 지정하기 전에 회전 각도를 고정합니다. |
| **PScale**(미리보기 축척) (`PS`), **PX**, **PY**, **PZ**, **PRotate**(미리보기 회전) | 참조를 배치하는 동안 미리보기의 축척이나 회전만 변경합니다. |
| **Corner**(구석) / **XYZ** | 축척 프롬프트에서 반대 구석으로, 또는 X, Y, Z 비율로 축척을 설정합니다. |

## 참고
- 삽입점 상자에는 단위 이름과 산술식을 포함한 길이(`2m+45cm`)를, 축척 상자에는 비율(`=1/50`, 단위 이름 없음)을, 회전에는 단위를 지정하지 않는 한(`100g`) 도면의 각도 단위로 각도를 입력합니다. 입력한 문자를 읽을 수 없는 상자는 테두리가 빨간색이 됩니다. 포인터를 올려놓으면 이유가 표시됩니다.
- `XATTACH <file>`은 파일 대화상자를 건너뛰고 해당 파일의 설정을 엽니다.
- [`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 명령은 대신 명령행에서 `-XREF  Enter name of file to attach:`를 묻습니다.
- 참조 정의와 그 삽입은 실행 취소 한 단계입니다.
- 입력하는 축척에는 산술식(`=1/50`)을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
