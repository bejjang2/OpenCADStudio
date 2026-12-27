---
summary: 도면의 모든 3D 객체를 이진 STL 파일로 내보냅니다.
related: EXPORTSTL, STEPOUT, FBXEXPORT, EXPORT
web: 웹 앱에서는 지정한 폴더에 저장하는 대신 브라우저가 파일을 다운로드합니다.
---

## 사용법
1. `STLOUT`을 입력합니다.
2. 저장 대화상자에서 파일 이름(`.stl`)을 입력합니다.
3. 파일이 백그라운드에서 저장됩니다. 명령행에 `STLOUT: exported to "<path>"`가 표시됩니다.

## 참고
- 선택 단계는 없습니다. 도면에 표시된 모든 3D 객체(솔리드, 서피스, 메시)가 최대 해상도로 파일 하나에 저장됩니다.
- 파일은 항상 이진 STL입니다.
- 도면에 3D 객체가 없으면 `STLOUT: no 3D mesh data in this drawing.`이 표시됩니다.
- [`EXPORTSTL`](EXPORTSTL.md)과 같습니다.
