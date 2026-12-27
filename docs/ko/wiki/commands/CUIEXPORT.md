---
summary: 키보드 단축키를 텍스트 파일로 저장합니다.
related: CUIIMPORT, CUILOAD, CUI
ribbon: 관리(Manage) 탭 › 사용자화(Customization) 패널
web: 웹 앱에서는 사용할 수 없습니다.
---

## 사용법
1. `CUIEXPORT`를 실행합니다.
2. 단축키를 저장할 파일의 경로를 입력하고 Enter 키를 누릅니다.
3. 저장된 단축키의 개수가 명령행에 표시됩니다.

## 명령행 형식
`CUIEXPORT <path>`는 파일을 바로 저장합니다. 이 형식은 스크립트에 적합합니다.

## 참고
- 파일에는 한 줄에 단축키 하나가 키, 공백, 명령 순서로 들어가며, 키를 기준으로 정렬됩니다.
- [`CUIIMPORT`](CUIIMPORT.md)로 파일을 다시 로드합니다.
- 리본 패널과 별칭은 이 파일에 포함되지 않습니다.
