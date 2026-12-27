# 플러그인 패널 서피스 가이드 (Plugin panel surfaces)

플러그인 패널은 호스트가 네이티브 위젯으로 렌더링하는 세 가지 선언형 서피스(SURFACE, API v29)를 게시할 수 있습니다: 경계가 정해진 선언형 **씬(scene)**(캔버스 위 벡터 스냅샷), 시맨틱 **위젯(widget)** 트리/목록(지연 페이징과 선택적 `BUTTON` 행 지원), 그리고 **타입 지정 표(typed table)**(사용자가 편집 가능한 스칼라 셀; 데이터 최종 권한은 플러그인이 보유)입니다. `ocs_panels`로 서피스를 읽고, `ocs_panel_action`으로 사용자의 마우스/키보드 조작과 완전히 동일하게 동작을 수행합니다. 두 도구 모두 다른 모든 인텐트 도구와 같은 파사드를 공유하므로 여러 세션이 열려 있을 때는 `ocs_session_id`를 전달하세요.

## 게시된 서피스 탐색하기

인자 없이 호출하면 서피스당 한 줄씩 제한된 요약(소유 플러그인 및 티어별 리비전과 항목 수만 포함, 본문 콘텐츠 제외)을 반환합니다:

```
ocs_panels  →  {"ok":true,"panels":[
  {"panel_id":"acme:tree","owner":"acme.widgetpack",
   "tiers":{"widgets":{"revision":3,"rows":1042}}},
  {"panel_id":"acme:plot","owner":"acme.plotsmith",
   "tiers":{"scene":{"revision":7,"elements":214}}}
]}
```

## 서피스 하나를 페이지 단위로 읽기

세부 정보를 읽으려면 `panel_id`를 전달하세요. `scene` 티어는 요소 **개수(COUNTS)**만 응답합니다(기하 데이터는 플러그인이 소유하므로 실제 픽셀 화면을 보려면 `ocs_render`/`ocs_capture`를 사용하세요):

```
ocs_panels {"panel_id":"acme:plot"} →
  {"tier":"scene","revision":7,"elements":214,
   "by_type":{"group":4,"rect":120,"path":80,"text":10}}
```

위젯(`widgets`)과 표(`table`) 행은 키 기반 페이지로 반환됩니다. `after` 커서 바로 다음 항목부터 최대 `rows`개(기본값 50, 상한 200)를 반환하며, 뒤에 남은 행이 더 있으면 `next.after`가 설정됩니다. `next`가 `null`이 될 때까지 커서를 따라 순회하면 모든 행이 안정된 순서로 정확히 한 번씩 나타납니다:

```
ocs_panels {"panel_id":"acme:tree","tier":"widgets","rows":200}
ocs_panels {"panel_id":"acme:tree","tier":"widgets","rows":200,"after":1042}
```

위젯 행은 `{"id","label","children","action"}` 구조입니다. `children`은 `leaf`, `unloaded`(행을 활성화해 플러그인에 하위 항목 로드를 요청 — 아래 참고), 또는 자식 ID 배열이며, `BUTTON` 행에는 `action`이 설정됩니다. 표 페이지는 `columns`를 먼저 나열하고 서피스 고유 순서대로 타입이 지정된 셀(`"text"`, `1.5`, `true`)을 가진 행들을 반환합니다.

## 동작 실행: 요소 활성화하기

`ocs_panel_action`은 시맨틱 클릭입니다. 위젯 행에서 호출하면 사용자가 해당 행(버튼 또는 트리 노드)을 눌렀을 때 발생하는 이벤트와 정확히 동일한 이벤트를 발생시킵니다:

```
ocs_panel_action {"panel_id":"acme:tree","element":1042}
  →  {"ok":true,"panel_id":"acme:tree","element":1042,
      "kind":"node_activated","sequence":17,
      "delivery":"best_effort_owner_targeted"}
```

씬 요소를 클릭할 때는 `"kind":"element_clicked"`를 전달하세요. `kind`는 티어별 기본값(위젯 행은 노드 활성화, 씬 요소는 클릭)을 따릅니다. 대상 요소는 반드시 해당 서피스 안에 존재해야 하며, 잘못된 ID를 지정하면 시퀀스 번호를 소모하지 않고 즉시 거부됩니다.

## 플러그인이 받는 이벤트와 주의할 점

활성화 이벤트는 서피스의 단조 증가 `sequence`를 고유 식별자로 삼아 GUI 제스처와 동일한 `PanelSurfaceEvent`로서 **소유(OWNING) 플러그인에만** 전달됩니다. 즉, 겉보기에 똑같은 두 번의 활성화도 서로 구분되는 별개의 이벤트입니다. 전달은 최선형(best-effort)으로 동작하여 종료된 소유자의 이벤트는 조용히 폐기되며, 지연 로드 자식을 지원하는 플러그인은 `Unloaded` 확장 이벤트를 받으면 자신의 페이지를 푸시해 응답합니다. 데이터의 최종 권한(authority)은 언제나 플러그인에 있으므로, 액션을 보낸 뒤에는 임의로 결과를 단정하지 말고 서피스를 다시 읽으세요(플러그인이 새 상태를 게시하면 `revision`이 증가합니다). 이 모든 동작은 도면 레코드, 기하 모델, 실행 취소(Undo) 이력을 전혀 건드리지 않습니다.

---

## 플러그인 제작자를 위한 서피스 구성 가이드

아래 내용은 동일한 v29 규약의 플러그인 측 구현 방법입니다. 플러그인이 데이터를 선언하면 호스트가 네이티브 위젯으로 렌더링하고, 사용자가 조작하면 플러그인에 알림이 전달됩니다. 세 가지 티어는 하나의 패널에 동시에 공존할 수 있습니다(각기 독립된 리비전 공간 보유).

### `BUTTON` 행을 포함한 위젯 트리/목록

```rust
use ocs_plugin_api::scene::StableId;
use ocs_plugin_api::widget::{WidgetChildren, WidgetRevision, WidgetRow, WidgetSurface};

let mut surface = WidgetSurface::new(WidgetRevision(1));

// 버튼으로 동작하는 리프 행 (검증 규칙상 버튼은 반드시 Leaf여야 함).
surface.rows.insert(StableId(1), WidgetRow {
    label: "Recalculate".into(),
    children: WidgetChildren::Leaf,
    action: Some("recalc".into()),   // 클릭 시 NodeActivated로 되돌아옴
});
// 사용자가 펼칠 때만 호스트가 페이지를 요청할 지연 로드 자식 노드.
surface.rows.insert(StableId(2), WidgetRow {
    label: "Layers".into(),
    children: WidgetChildren::Unloaded,
    action: None,
});
surface.roots = vec![StableId(1), StableId(2)];
host.panel_widget_publish("acme:tree", surface)?;
```

사용자가 `Unloaded` 행을 펼치면 플러그인은 `SurfaceEvent::NodeExpanded`를 수신하고 키 기반 페이지로 응답합니다(페이지 설치는 전체 서피스를 교체하지 **않습니다**):

```rust
let page = WidgetPage {
    base_revision: WidgetRevision(2),          // 저장된 최신 리비전과 일치해야 함
    parent: Some(StableId(2)),                 // "Layers"의 자식 항목들
    after: None,                               // 맨 앞에 삽입; 특정 위치 뒤는 `after` 지정
    rows: (0..50).map(|i| (StableId(100 + i), WidgetRow {
        label: format!("Layer {i}"),
        children: WidgetChildren::Leaf,
        action: None,
    })).collect(),
    next: Some(StableId(150)),                 // 다음 페이지 커서 (마지막이면 None)
};
host.panel_surface_page("acme:tree", page)?;
```

### 편집 가능한 타입 지정 표 (Typed, editable table)

```rust
use ocs_plugin_api::tables::{CellValue, TableColumn, TableRevision, TableSurface};
use ocs_plugin_api::scene::StableId;

let columns = vec![
    TableColumn { id: StableId(10), label: "Name".into(), .. },
    TableColumn { id: StableId(11), label: "Length".into(), .. },
];
let mut table = TableSurface::new(TableRevision(1), columns);
table.order = vec![StableId(100)];
table.rows.insert(StableId(100), vec![
    CellValue::Text("Wall A".into()),
    CellValue::Number(4.25),
]);
host.panel_table_publish("acme:schedule", table)?;
```

사용자는 호스트의 네이티브 그리드에서 셀을 편집합니다(커밋되기 전까지는 호스트 로컬 초안으로 유지). 커밋될 때마다 `SurfaceEvent::CellEdited { row, column, value }`가 전달되며, 플러그인은 리비전이 검증되는 원자적 패치(all-or-nothing; `SetCell`은 정확히 셀 하나만 수정)를 푸시해 정규 값을 확정합니다:

```rust
let patch = TablePatch {
    base_revision: TableRevision(2),
    ops: vec![TableOp::SetCell {
        row: StableId(100), column: StableId(11), value: CellValue::Number(4.5),
    }],
};
host.panel_surface_table_patch("acme:schedule", patch)?;
```

### 씬(Scene) 서피스

```rust
let scene = PanelScene { revision: SceneRevision(1), elements: vec![ /* Rect/Path/Text/Group */ ] };
host.panel_surface_publish("acme:plot", PanelSurface::Scene(scene))?;
```

### 메뉴: 기존 v15 쿼드 패널 재사용

플러그인 메뉴는 기존 v15 선언형 쿼드 패널(`QuadPanelDef`, 세션당 한 번 `register_quad_panels`로 등록)을 그대로 사용하며, 서피스 티어에 별도의 중복 메뉴 체계는 추가하지 않았습니다:

```rust
let menu = QuadPanelDef::new("align_tools", "Align")
    .with_applies_to(vec!["LWPOLYLINE".into()]);
// items: QuadItemDef { control_id, label, icon: OwnedIconKind::Svg(..),
//                      action: QuadActionDef::Command("ALIGN".into()) }
host.register_quad_panels(plugin_id, &[menu])?;
// 선택 시 HostNotification::QuadAction이 전달되거나 지정된 명령이 바로 실행됨.
```

### 한 줄 요약 계약

플러그인이 리비전과 함께 데이터를 게시하면 호스트가 렌더링과 UI 상호작용을 전담하고, 플러그인은 자신의 권한 판단이 필요한 시맨틱 이벤트(활성화, `Unloaded` 행 펼침, 커밋된 셀 편집)만 소유자 지정·시퀀스 식별·최선형 방식으로 전달받습니다. 동작하는 예제 플러그인은 학습 저장소의 `example_plugin_panel/`에 있습니다.
