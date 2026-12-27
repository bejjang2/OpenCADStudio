---
summary: 시각화 도구에서 사용할 수 있도록 도면의 3D 객체를 이진 FBX 파일로 내보냅니다.
related: EXPORTSTL, EXPORTSTEP, EXPORT
web: 웹 앱에서는 지정한 폴더에 저장하는 대신 브라우저가 파일을 다운로드합니다.
---

## 사용법
1. `FBXEXPORT`를 입력합니다.
2. 저장 대화상자에서 파일 이름(`.fbx`)을 지정합니다.
3. 파일이 백그라운드에서 저장됩니다. 명령행에 `FBXEXPORT: exported to "<path>"`가 표시됩니다.

## 참고
- 도면에 표시된 모든 3D 객체(솔리드, 서피스, 메시)를 최대 해상도로 내보냅니다. 선택 단계는 없습니다.
- 각 객체는 표시 색상의 재질을 가진 별도의 모델이 됩니다.
- Z축은 위쪽을 그대로 유지합니다. 파일의 단위 축척은 도면 단위([`INSUNITS`](../sysvars/INSUNITS.md))를 따릅니다. 단위가 없는 미터법 도면은 밀리미터로, 영국식 단위 도면은 인치로 간주합니다.
- 도면에 3D 객체가 없으면 `FBXEXPORT: no 3D mesh data in this drawing.`이 표시됩니다.
- `EXPORTFBX`와 같습니다.
