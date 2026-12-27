# 웹 빌드 자동화 제어 (Driving the web build)

웹(WebAssembly) 빌드는 WebAssembly 모듈의 두 함수를 통해 `--serve` 및 `--mcp`와 동일한 제어 코어를 노출합니다. 이 문서는 브라우저 환경에 고유한 부분만 다루며, 개별 오퍼레이션, 요청 엔벨로프, 응답 형식은 [README](README.md)와 동일합니다.

## 제어 채널에 접근하기

Trunk 로더는 `wasm-bindgen` 모듈을 `window.wasmBindings`로 노출합니다. `window.wasmBindings?.ocs_control_submit`이 정의되면 제어 채널을 사용할 준비가 완료된 것입니다([저장 스모크 테스트](../../automation/web_save_smoke.cjs)도 정확히 이 조건을 대기합니다).

| 함수 | 동작 |
|---|---|
| `ocs_control_submit(request: string) → string` | JSON 문자열 요청 하나를 대기열에 넣고 즉시 티켓(ticket)을 반환합니다. |
| `ocs_control_take(ticket: string) → string \| undefined` | 응답이 준비되면 JSON 문자열을 반환하고 그 전에는 `undefined`를 반환합니다. 가져간 응답은 저장소에서 제거됩니다. |

페이지는 두 함수를 Promise로 감싼 `ocs-control.js`도 함께 로드합니다:

| API | 동작 |
|---|---|
| `await window.ocsControl.ready` | 제어 채널이 준비되면 완료(resolve)되며, 같은 시점에 `ocs-ready` 윈도우 이벤트도 발생합니다. |
| `await window.ocsControl.request(request, {timeoutMs, pollMs})` | 요청 하나를 제출하고 `accepted`/`running` 응답을 `op: "operation"` 폴링으로 끝까지 추적해 최종 응답을 반환합니다. 타임아웃 또는 채널 누락 시에만 거부(reject)됩니다. |

래퍼를 사용하지 않는 경우 스모크 테스트처럼 응답이 반환될 때까지 `ocs_control_take`를 폴링하세요:

```js
async function control(request) {
  const api = window.wasmBindings;
  const ticket = api.ocs_control_submit(JSON.stringify(request));
  for (let i = 0; i < 600; i++) {
    const reply = api.ocs_control_take(ticket);
    if (reply) return JSON.parse(reply);
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error('control timed out');
}
```

제한 사항: 대기열에는 최대 64개의 요청만 대기할 수 있으며(초과 `submit`은 `busy` 오류 응답), 최신 응답도 최대 64개까지만 보관되므로 준비된 응답은 곧바로 가져가야 합니다. 유효한 JSON이 아닌 요청에는 `op: "invalid"` 및 `parse_error`가 응답됩니다.

## 바이트 데이터로 도면 열기

웹 빌드에는 직접 접근 가능한 로컬 파일 시스템이 없으므로 `open`은 경로 대신 파일 바이트를 Base64로 받습니다:

```json
{"op":"open","name":"plan.dwg","data_base64":"…"}
```

`name`은 파일명 부분만 추출되어 탭 제목과 최근 파일 항목 라벨로 사용되며, `data_base64`는 비어 있지 않은 유효한 Base64 문자열이어야 합니다(그렇지 않으면 `invalid_request`). 이전 도면이 아직 열리는 중일 때는 `busy`로 응답하므로 `state`에 탭이 나타난 뒤 재시도하세요. 웹에서 `path`는 디스크가 아니라 브라우저의 '최근 파일' 저장소를 기준으로 조회되므로 페이지가 처음 보는 파일은 `data_base64`를 사용하세요. 반대로 네이티브 빌드에서는 `data_base64`가 거부되므로 `path`를 사용해야 합니다.

## 편집된 도면 데이터 돌려받기

`save`는 브라우저 다운로드를 트리거하지 않고 활성 도면을 직렬화하여 응답 안에 담아 반환합니다:

```json
{"op":"save","name":"plan.dwg","target_format":"dwg","target_version":"AC1032"}
```

응답에는 `name`, `target_format`, `target_version`, `dropped_on_save`, `bytes`, `data_base64`가 포함되며 탭의 수정 표시(dirty)가 해제됩니다. `target_format`과 `target_version`의 기본값은 현재 도면의 포맷·버전이며, 미지원 레코드가 손실되는 버전으로 변환할 때는 네이티브와 마찬가지로 `allow_lossy: true`가 필요합니다.

## 폰트 공급하기

웹 빌드에는 시스템 폰트 폴더가 없습니다. 문자 스타일이 지정한 TrueType 또는 OpenType 파일이 기본 번들된 Noto 서브셋에 없으면 기본 폰트로 폴백됩니다. 호스트 페이지는 다음 오퍼레이션으로 폰트 파일을 전달할 수 있습니다:

```json
{"op":"font_register","file_name":"Brand-Regular.ttf","data_base64":"…"}
```

`file_name`은 도면의 문자 스타일이 참조하는 파일명으로, 설치된 폰트와 동일하게 디렉터리 경로 없이 대소문자를 구분하지 않고 매칭됩니다. 응답에는 파일 내부의 `family` 이름과 추가된 `faces` 개수가 담기며, 열려 있는 도면들은 텍스트 레이아웃을 다시 계산합니다. 등록된 폰트는 현재 세션 동안 유지되며 저장되는 도면 파일 내부에 기록되지는 않습니다. 읽을 수 있는 글꼴 페이스(face)가 없는 바이트는 `font_invalid`로, `file_name` 누락이나 빈/잘못된 Base64는 `invalid_request`로 실패합니다.

## 호스트 페이지에서 저장 파일 직접 가로채기

앱을 임베딩한 호스트 페이지는 저장 전에 앱의 `window`에 콜백 함수를 정의하여 브라우저 다운로드 대신 모든 저장·내보내기 파일을 직접 넘겨받을 수 있습니다:

```js
window.openCadStudioSaveFile = (name, bytes) => {
  // name: 파일 이름, bytes: Uint8Array
};
```

이 함수가 정의되어 있는 동안에는 저장(Save), 다른 이름으로 저장(Save As), 닫기 전 저장 확인 프롬프트, 각종 내보내기가 파일 선택 창을 띄우지 않고 파일명과 바이트 배열로 이 함수를 호출합니다. 정의되어 있지 않으면 기존 기본 동작과 동일하게 작동합니다.

## 동일 출처(Same-origin) iframe 임베딩 (`?embed=1`)

`?embed=1` 쿼리와 함께 앱을 로드하면 동일 출처(same-origin) 부모 페이지를 위한 `postMessage` 브리지가 활성화되고, 앱 자체의 브라우저 스토리지 사용(최근 파일, 자동 저장 스냅샷, 세션 복원, 서비스 워커, `?file=` 링크)이 중지됩니다. `window.ocsControl`은 `&automation=1`을 함께 추가하지 않는 한 비활성 상태로 유지됩니다.

부모가 보내는 메시지는 `source: "opencadstudio-host"`, 앱이 보내는 메시지는 `source: "opencadstudio-embed"`를 포함해야 하며 그 외 메시지는 무시됩니다.

| 부모 → 앱 메시지 | 필드 |
|---|---|
| `ocs:open` | `name`, `buffer` (`ArrayBuffer`), `readOnly` (기본값 `true`) |
| `ocs:request-save` | `format` (`"dwg"`/`"dxf"`, 선택 사항) |
| `ocs:saved` | `ok`, `saveId`, `name`, `error` |

| 앱 → 부모 메시지 | 필드 |
|---|---|
| `ocs:ready` | `version`, `capabilities` |
| `ocs:loaded` | `name` |
| `ocs:dirty` | `dirty` |
| `ocs:save` | `name`, `format`, `saveId`, `buffer` |
| `ocs:error` | `code` (`open_failed`, `read_only`, `save_failed`, `host_save_failed`), `message` |

DWG/DXF 저장은 `ocs:save`로 전송되며, 그 사이 추가 편집이 없었고 부모가 동일한 `saveId`와 `ok: true`를 담은 `ocs:saved`로 응답할 때만 도면의 수정 상태(dirty)가 해제됩니다. 그 외 포맷 내보내기는 기존처럼 다운로드되거나 `openCadStudioSaveFile`로 전달됩니다.

## 새 탭으로 도면 핸드오프하기 (`?handoff=1`)

외부 웹 앱이 자체 서버 업로드나 앱 사본 호스팅 없이도 메모리에서 생성한 도면 하나를 호스팅된 OpenCADStudio 새 탭으로 바로 넘겨 열 수 있습니다:

```js
const tab = window.open('https://<ocs-web>/?handoff=1');
window.addEventListener('message', (e) => {
  if (e.source !== tab || e.data?.source !== 'opencadstudio-embed') return;
  if (e.data.type === 'ocs:ready') {
    tab.postMessage(
      { source: 'opencadstudio-host', type: 'ocs:open', name: 'plan.dxf', buffer },
      '*', [buffer]);
  }
});
```

새 탭은 자신을 연 창(`opener`)에 `ocs:ready`(`version`)를 보낸 뒤, 해당 창에서 오는 첫 번째 `ocs:open`(`name`, `buffer`)만 수락합니다. 도면을 열기 전 사용자에게 파일 이름과 전송 출처(origin)를 확인받으며, 열린 도면은 일반 도면처럼 편집·저장할 수 있고 최근 파일 목록에는 추가되지 않습니다. 탭은 전송자의 출처로 `ocs:accepted`(`name`) 또는 `ocs:error`(`code`: `invalid_open`, `file_too_large`, `declined`, `queue_full`)를 응답합니다. 최대 256 MB 이하의 `.dwg`/`.dxf` 파일만 허용됩니다.

## 시작 대화상자 처리

페이지가 준비된 시점에 모달 대화상자가 열려 있을 수 있습니다. 후원 안내 프롬프트는 각 브라우저 프로필에서 애플리케이션 버전당 한 번씩 나타나므로, 새 프로필이나 일회용 프로필에서는 항상 표시됩니다(단, 자동화 세션인 경우는 예외: 첫 제어 요청이 아직 대기 중인 프롬프트를 취소하며, 페이지 로드 전에 `localStorage["opencadstudio.automation"]`을 `"1"`로 설정한 호스트에서는 아예 뜨지 않습니다. 이미 화면에 떠 있는 프롬프트는 유지됩니다). 모달이 열려 있는 동안에는 `state.modal`이 설정되며 모달을 닫기 전까지 `{"op":"new"}`는 탭을 생성하지 않고 `ok`만 반환합니다. 먼저 모달을 닫으세요:

```js
const state = await control({ op: 'state' });
if (state.modal) await control({ op: 'action', name: 'close_modal' });
await control({ op: 'new' });
```

네이티브 빌드는 시작 시 두 번째 대화상자(파일 연결 안내)가 추가로 뜰 수 있으므로 하나를 닫은 뒤 `state.modal`을 다시 확인해야 합니다.
