---
summary: 다른 형식의 파일(PDF, DGN, WMF, SVG, 3DS, SAT, IGES, STEP 또는 IFC)을 형식에 맞는 가져오기 기능을 선택하여 도면으로 가져옵니다.
related: PDFIMPORT, DGNIMPORT, ACISIN, IMPORTOBJ, INSERT
ribbon: 삽입(Insert) 탭 › 가져오기(Import) 패널
---

## 사용법
1. `IMPORT`를 실행합니다. **Import File**(파일 가져오기) 창이 열리고, 마지막으로 가져온 파일이 입력된 상태로 최근 파일 목록이 표시됩니다.
2. 파일을 선택하고, 필요하면 형식도 선택합니다. **All Files**(모든 파일)을 선택하면 파일 확장자에 따라 형식이 정해집니다.
3. 확인합니다. 파일은 형식에 맞는 가져오기 기능으로 전달됩니다:
   - **PDF**: PDF 가져오기.
   - **DGN**: **DGN Import**(DGN 가져오기) 창(레벨은 레이어로, 셀은 블록으로 바뀜).
   - **3D Studio** (`.3ds`): 가져올 객체와 재질을 선택하는 **3D Studio Import**(3D Studio 가져오기) 창.
   - **ACIS** (`.sat`), **IGES** (`.igs`, `.iges`), **STEP** (`.ste`, `.stp`, `.step`): 3D 모델.
   - **Metafile**(메타파일) (`.wmf`), **SVG** (`.svg`, `.svgz`): 벡터 도면.
   - **Wavefront OBJ** (`.obj`, **All Files**(모든 파일)에서 선택): [`IMPORTOBJ`](IMPORTOBJ.md)와 마찬가지로 파일의 객체마다 MESH를 하나씩 작성합니다.
   - **glTF** (`.gltf`, `.glb`, **All Files**(모든 파일)에서 선택): [`IMPORTOBJ`](IMPORTOBJ.md)와 마찬가지로 장면에 배치된 메시마다 MESH를 하나씩 작성합니다.

## 명령행 형식
[`FILEDIA`](../sysvars/FILEDIA.md)가 0이면 `IMPORT`는 창을 여는 대신 명령행에서 `Enter import file name:`을 묻습니다. `IMPORT plan.dgn`처럼 명령 뒤에 파일 이름을 입력할 수도 있습니다. 이 형식은 스크립트에 적합합니다.

## 참고
- 창에는 실제로 읽을 수 있는 것보다 많은 형식이 나열됩니다. 가져오기 기능이 없는 형식을 선택하면 메시지가 표시됩니다.
- STEP과 IGES 파일에는 어느 축이 위쪽인지 표시되어 있지 않습니다. OpenCADStudio(OCS)는 Z축이 위쪽이지만 많은 프로그램이 Y축을 위쪽으로 기록하므로, 그런 모델은 누운 상태로 들어옵니다. 이 형식에 대해서는 창에서 **Vertical axis in the file**(파일의 수직축)을 묻습니다. **Y up**(Y축이 위쪽)을 선택하면 모델을 X축을 중심으로 90도 회전하여 세웁니다. 명령행에서는 파일 이름 앞에 `/YUP`을 붙입니다. 예: `IMPORT /YUP pole.stp`. 붙이지 않으면 파일의 축을 그대로 유지합니다.
- 파일이 없거나 `.dgn` 파일을 읽을 수 없으면 명령행에 표시됩니다.
