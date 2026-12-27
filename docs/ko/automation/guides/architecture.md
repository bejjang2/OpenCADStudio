# 건축 평면도 벡터화 가이드 (Architectural vectorization)

이미지나 스케치로부터 건축 평면도를 변환하거나 벡터화할 때는 다음 원칙을 따르세요:

1. 참조 이미지는 `_XREF` 레이어에 `embed_image`를 사용해 외부 참조(Xref) 언더레이로 부착하고 해당 레이어를 잠급니다(lock).
2. 문(Door)이나 창호(Window)를 낱개의 선이나 호로 직접 그리지 **마세요**. 반드시 `records`(`collection: 'block_records'`)를 먼저 조회한 뒤 `A-DOOR` 및 `A-GLAZ` 레이어에 블록 참조(`type: 'INSERT'`)를 삽입하세요. 적합한 블록이 없다면 원점 `(0,0)`에 표준 기하 형상을 작도하고 `block_define`으로 블록을 등록한 뒤 삽입하세요.
3. 레이어를 표준 체계에 맞춰 깔끔하게 분류하세요: `A-WALL-EXTR`(외벽), `A-WALL-INTR`(내벽), `A-WALL-HATCH`(벽체 해치), `A-DOOR`(문), `A-GLAZ`(창호/유리), `A-ANNO-TEXT`(주석 문자), `A-ANNO-DIMS`(치수).
4. 작도한 기하 형상은 반드시 `ocs_capture`에 `annotate: true`(Set-of-Marks 엔티티 ID 표시)를 켜서 시각적으로 검증하세요.
