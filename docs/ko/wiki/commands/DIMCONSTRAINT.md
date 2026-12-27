---
summary: 치수 구속조건의 유형을 묻고 그에 맞는 구속조건 명령을 실행합니다.
related: DCLINEAR, DCHORIZONTAL, DCVERTICAL, DCALIGNED, DCANGULAR, DCRADIUS, DCDIAMETER, DCFORM, DCCONVERT
---

## 사용법
1. 명령행에 현재 구속조건 형식(주석 또는 동적)이 표시됩니다.
2. 옵션을 입력하거나, Enter 키를 눌러 지난번에 선택한 유형을 사용합니다.
3. 시작된 명령의 프롬프트를 따릅니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Linear**(선형) (`L`) | [`DCLINEAR`](DCLINEAR.md)를 실행합니다. |
| **Horizontal**(수평) (`H`) | [`DCHORIZONTAL`](DCHORIZONTAL.md)을 실행합니다. |
| **Vertical**(수직) (`V`) | [`DCVERTICAL`](DCVERTICAL.md)을 실행합니다. |
| **Aligned**(정렬) (`A`) | [`DCALIGNED`](DCALIGNED.md)를 실행합니다. |
| **ANgular**(각도) (`AN`) | [`DCANGULAR`](DCANGULAR.md)를 실행합니다. |
| **Radius**(반지름) (`R`) | [`DCRADIUS`](DCRADIUS.md)를 실행합니다. |
| **Diameter**(지름) (`D`) | [`DCDIAMETER`](DCDIAMETER.md)를 실행합니다. |
| **Form**(형식) (`F`) | [`DCFORM`](DCFORM.md)을 실행하여 주석 구속조건과 동적 구속조건 중에서 선택합니다. |
| **Convert**(변환) (`C`) | [`DCCONVERT`](DCCONVERT.md)를 실행하여 기존 치수를 치수 구속조건으로 바꿉니다. |

## 참고
- 구속조건에 입력하는 거리에는 단위 이름과 산술식(`2m+45cm`)을 쓸 수 있습니다. 매개변수 이름이나 이름으로 된 표현식도 계속 사용할 수 있습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
