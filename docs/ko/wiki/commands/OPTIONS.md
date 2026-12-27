---
summary: 프로그램 기본 설정을 지정하는 옵션 대화상자를 엽니다.
related: DSETTINGS, OSNAP, UNITS
ribbon: 관리(Manage) 탭 › 응용프로그램(Application) 패널
web: 그래픽 탭은 웹 앱에서 사용할 수 없습니다.
---

## 사용법
1. 명령을 실행합니다. 옵션 대화상자가 열립니다.
2. 탭을 선택하고 설정을 변경합니다.

탭은 **General**(일반), **Files**(파일), **Open and Save**(열기 및 저장), **Display**(화면표시), **Drafting**(제도), **3D Modeling**(3D 모델링), **Selection**(선택), **User Preferences**(사용자 기본 설정), **Graphics**(그래픽)입니다.

## 참고
- 그래픽 백엔드는 그래픽 탭에서 선택합니다.
- 사용자 기본 설정 탭에서는 단위 이름과 산술식을 써서 입력한 숫자를 읽는 방법을 설정합니다. [입력한 숫자의 기본 설정](../pages/Precision-Drawing.md#숫자-입력-기본-설정)을 참고하십시오.
- 줌 비율은 정수입니다(`=5*12`). 제도 회전은 도면의 각도 단위와 관계없이 도 단위이며, 각도 단위 이름을 쓰면 변환됩니다(`50g`). 상자의 내용을 해석할 수 없으면 상자 테두리가 빨간색으로 표시됩니다.
- [`QNEW`](QNEW.md)에서 사용하는 기본 템플릿은 파일 탭에서 설정합니다.
- 열기 및 저장 탭에서는 [`ETRANSMIT`](ETRANSMIT.md)와 [`ARCHIVE`](ARCHIVE.md)에 사용할 패키지를 원본 폴더 유지(Preserve), 파일 유형별(Structured-by-type), 단일 폴더(Flat) 중에서 선택합니다.
