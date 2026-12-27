# 캡처 및 시각적 검증 가이드 (Captures and visual verification)

`ocs_capture`는 사용자의 포커스를 빼앗지 않고 백그라운드나 다른 창에 가려진 상태에서도 조용히 동작합니다. 뷰포트와 캡처된 스냅샷은 `cad://session/{session_id}/viewport.png` 및 `cad://session/{session_id}/snapshot/{hash}.png` 아래에 MCP 리소스로 노출됩니다. `ocs_capture`는 대용량 인라인 Base64 페이로드를 피하기 위한 `delivery: 'resource'` 옵션을 지원하며, `_spatial` 필드에 표준화된 공간 좌표 그라운딩 메타데이터를 제공하고, `tile: {level, x, y}` 또는 `cad://session/{session_id}/pyramid/manifest.json` 및 `cad://session/{session_id}/tile/{level}/{x}/{y}.png`을 통해 다중 해상도 DeepZoom 피라미드 타일링을 제공합니다.

엔티티 ID 스탬프가 필요하면 `annotate: true`를 사용하세요. 전체 PNG 이미지를 일일이 육안으로 비교하지 않고 특정 편집 결과를 검증하려면 편집 전후를 각각 캡처한 뒤 `ocs_read`를 `op: "compare_captures"` 및 `parameters: { hash_a, hash_b }`로 호출하세요(전체 SHA-256 해시, 6자 이상 접두사, `cad://` 스냅샷 URI, 또는 `"latest"`를 지원하며, 선택적으로 `threshold`, `merge_distance`, `max_regions`와 어두운 기준 이미지 위에 변경 부위를 마젠타색으로 강조한 차분 PNG를 캐시해 `diff_uri`로 돌려주는 `include_diff_image: true`를 지정할 수 있습니다). 이 오퍼레이션은 `identical`, `changed_pixels`, `changed_ratio`, `changed_bounds` 및 클러스터링된 `changed_regions` 경계 상자들을 반환합니다(과거 `ocs_capture`에 있던 상태 저장형 `diff` 파라미터는 카메라 이동에 따라 기준선이 흔들리는 문제로 제거되었습니다). `delivery: "resource"`는 `resource_link`만 반환하므로 이미지가 실제로 필요할 때만 해당 URI를 읽으세요. `delivery: "both"`는 리소스 링크와 인라인 이미지를 모두 포함합니다.

## 헤드리스 / 오프스크린 배치 및 종횡비 맞춤(Aspect-Fit) 캡처

- `layout`: `"Model"` 또는 임의의 도면 공간(Paper Space) 배치 이름을 전달하면 활성 GUI 탭을 전환하거나 라이브 카메라를 움직이거나 선택 상태를 변경하지 않고 헤드리스 오프스크린으로 렌더링합니다. 헤드리스 `--serve` 세션, 최소화된 창, 비활성 문서 탭에서도 모두 동작합니다. 명시적으로 `aspect_fit: false`를 주지 않는 한 기본값으로 `aspect_fit: true`가 적용됩니다.
- `aspect_fit`: `true`일 때(오프스크린 `layout` 캡처의 기본값), 출력 PNG 해상도가 `bounds`, `focus_handles`, `extents`, 또는 시트의 종횡비에 깔끔하게 맞춰집니다(가장 긴 변 = `max_dimension`). 라이브 GUI 뷰포트 종횡비(헤드리스인 경우 `4:3`)를 유지하려면 `aspect_fit: false`를 전달하세요.
- `renderer`: 오프스크린 렌더링 백엔드(`"auto"`, `"gpu"`, `"cpu"`)를 선택합니다:
  - `"auto"` (기본값): 헤드리스 `wgpu` WYSIWYG 렌더링(네이티브에서 하드웨어 어댑터 또는 소프트웨어/WARP 폴백)을 우선 사용하고, 웹이거나 사용 가능한 어댑터가 없으면 깔끔하게 `"cpu"`로 폴백합니다.
  - `"gpu"`: 헤드리스 `wgpu` WYSIWYG 렌더링을 강제합니다(`view: "current"`에서 활성 3D 원근/음영 뷰, `Defpoints` 표시, 캔버스 스타일링을 그대로 보존).
  - `"cpu"`: 벡터 SVG/`resvg` 플롯 스타일 래스터화를 강제합니다(다각형 뷰포트 클리핑, `draw_viewports_first` 정렬, 플롯 가시성 필터링이 적용된 결정론적 CPU 출력).
- `document_id`: `ocs_capture`, `ocs_render`, protocol-1 `capture`에서 열린 탭의 `document_id`(`ocs_sessions`에서 조회)를 전달하면 해당 탭을 활성화하거나 `snapshot/latest.png`를 덮어쓰지 않고 비활성 도면 탭을 헤드리스로 캡처합니다.
- `fit_layer`: 레이어 이름(대소문자 무관)을 전달하면 대상 배치에서 해당 레이어에 속한 엔티티들의 경계에 맞춰 오프스크린 캡처 카메라 프레임을 잡습니다.
- `visible_layers`: 비어 있지 않은 레이어 이름 또는 와일드카드 패턴 배열(예: `["LIMITE TERRAIN", "PARC_*"]`, 대소문자 무관)을 전달하면 실제 라이브 레이어 가시성이나 실행 취소 이력을 건드리지 않고 오프스크린 캡처 동안에만 해당 레이어들을 일시적으로 분리(isolate)해 렌더링합니다.
- `include_spatial`: 기본값은 `true`입니다. 렌더링된 이미지만 확인하면 될 때는 `include_spatial: false`로 설정하여 캡처 메타데이터에서 `_spatial`, `annotations`, `visible_entities`를 생략할 수 있습니다.
- `output_path`: 렌더링된 PNG 사본을 로컬 디스크에 직접 기록할 선택적 파일 경로입니다(필요 시 상위 디렉터리 자동 생성).
- 배치 범위 피라미드 리소스: 특정 `layout`을 지정해 캡처하면 매니페스트는 `cad://session/{session_id}/layout/{layout}/pyramid/manifest.json`에, 타일은 `cad://session/{session_id}/layout/{layout}/tile/{level}/{x}/{y}.png`에 저장되어 캐시된 경계가 배치별로 격리 유지됩니다.
- 오프스크린 캡처에서는 `scope: "window"`가 거부되므로 기본값인 `scope: "viewport"`를 사용하세요.
