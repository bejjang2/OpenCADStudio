---
summary: 명령행에서 시스템 변수의 값을 확인하거나 변경합니다.
related: OPTIONS
---

## 사용법
1. 변수 이름을 입력합니다.
2. 새 값을 입력하거나, Enter 키를 눌러 현재 값만 표시합니다.

## 명령행 형식
`SETVAR LTSCALE 2`처럼 두 값을 한 줄에 입력할 수 있습니다. `SETVAR ?`를 사용하면 SETVAR가 인식하는 변수 목록이 표시됩니다.

## 참고
- 목록의 `CLAYER`, `CELTYPE`, `TEXTSTYLE`처럼 일부 변수는 읽기 전용입니다.
- 많은 변수는 SETVAR 없이 명령 프롬프트에 직접 입력할 수도 있습니다.
- 숫자에는 산술식을 쓸 수 있습니다(`SETVAR PICKBOX =2*4`). 길이(`TEXTSIZE`, `PDSIZE`, `THICKNESS`, `ELEVATION`, `TRACEWID`)에는 단위 이름을 쓸 수 있으며 값은 도면 단위입니다(`SETVAR TEXTSIZE 1cm`). `HPGAPTOL`, `DONUTID`, `DONUTOD`, `PLINEWID`, `CENTEREXE`, `SKETCHINC`, `COMPARETOLERANCE`도 길이입니다. `ANGBASE`와 `SNAPANG`는 도 단위이며, 각도 단위 이름을 쓰면 변환됩니다(`SETVAR SNAPANG 100g`는 90입니다). 변수 이름과 값을 함께 입력해도 같은 방식으로 해석됩니다(`LTSCALE =2*3`, `PDSIZE 1cm`). 크기를 나타내는 치수 변수(`DIMASZ`, `DIMTXT`, `DIMGAP`, `DIMEXO` 등)는 도면 단위의 길이이고(`DIMASZ 2cm`), 비율(`DIMSCALE`, `DIMLFAC`, `DIMTFAC`)에는 산술식을 쓸 수 있지만 단위 이름은 쓸 수 없습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
- SETVAR는 `TEXTSIZE`, `PDSIZE`, `THICKNESS`, `ELEVATION`, `TRACEWID`, `HPGAPTOL`, `SKETCHINC`, `COMPARETOLERANCE`의 값을 도면 단위로 표시합니다. 예를 들어 건축 단위 도면에서는 `<1'-6">`로 표시합니다. `LTSCALE`, `CELTSCALE`, `CMLSCALE`, `SKTOLERANCE`는 LUPREC에서 설정한 소수 자릿수를 모두 표시합니다(예: `<1.0000>`). 치수 변수도 같은 방식으로, 크기는 도면 단위로, 비율은 모든 소수 자릿수까지 표시합니다.
