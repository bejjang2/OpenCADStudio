---
summary: 자동 저장 간격을 분 단위로 설정합니다. 0이면 자동 저장이 꺼집니다.
type: 정수
saved: 프로그램 설정
default: 10(분)
related: SAVEFILEPATH, SAVE, QSAVE
---

## 값
0 이상의 정수(분)를 사용할 수 있습니다. 0이면 자동 저장이 꺼집니다. 옵션 대화상자의 슬라이더 범위는 0~120입니다.

## 참고
- 간격마다 저장하지 않은 변경이 있는 모든 도면을 [`SAVEFILEPATH`](SAVEFILEPATH.md)에서 설정한 폴더에 `.sv$` 복구용 사본으로 기록합니다. 도면 파일 자체는 변경되지 않습니다.
- 웹 버전에서는 사본을 대신 브라우저의 저장소에 보관합니다.
- 옵션(Options) › 열기 및 저장(Open and Save) › 자동 저장(Automatic save)에서 설정하거나, `SAVETIME`과 값을 입력합니다.
