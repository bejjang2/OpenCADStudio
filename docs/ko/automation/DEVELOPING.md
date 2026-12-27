# MCP 브리지 개발 가이드 (Developing the MCP bridge)

운영자 및 사용자 관점의 설정 방법은 [README.md](README.md)에 정리되어 있습니다. 이 문서는 브리지 자체를 개발·개선하는 기여자를 위한 가이드로, `crates/ocs_mcp/src/`의 stdio JSON-RPC 계층(`server.rs`: 이벤트 루프 및 상태, `protocol.rs`: 메시지 형식, `tools.rs`: 디스패치, `bridge.rs`: 에디터 세션 클라이언트, `catalog.rs`: 도구 스키마 정의, 그리고 이들을 재노출하는 파사드 `mcp.rs`)과 `crates/ocs_mcp/src/mcp_ops.rs`의 오퍼레이션 검증기를 다룹니다.

## 빠른 반복 개발: 버전 번호를 올릴 필요 없음

- 로컬 빌드에서 브리지를 바로 실행하세요: 빠른 개발 반복에는 `target/debug/OpenCADStudio --mcp`, 배포 직전 검증에는 `target/release/OpenCADStudio --mcp`를 사용합니다. 두 빌드 모두 동일한 핸드셰이크를 반환하며 `build_profile` 필드만 다릅니다.
- 도구 스키마(Tool surface)를 변경할 때 버전 번호를 올릴 필요가 없습니다. `serverInfo`가 콘텐츠 기반 `tool_schema` 다이제스트와 `build_rev` 리비전 해시를 함께 전달하므로 정식 릴리스 없이도 구버전 여부를 즉시 판별할 수 있습니다.
- 도구 스키마를 수정하면 `tool_schema_digest_is_pinned` 테스트가 실패합니다. 변경 내역(diff)을 면밀히 검토한 뒤 `TOOL_SCHEMA_DIGEST`를 의도적으로(맹목적이지 않게) 갱신하세요.

## 세션은 클라이언트 연결 단위로 바인딩됨

클라이언트는 최초 연결 시 도구 스키마를 한 번 바인딩하므로, 새로 빌드한 뒤에는 새 스키마를 반영하기 위해 클라이언트 세션을 재시작(또는 MCP 서버 재연결)해야 합니다. 브리지 자체도 이를 돕습니다: 자신의 실행 파일을 감시하다가 재빌드를 감지하면 현재 진행 중인 요청만 마무리한 뒤 스스로 종료하므로, 다음 호출 시 새 바이너리로 브리지가 다시 기동됩니다. 이 과정에서 진행 중인 호출은 절대 실패하지 않으며 다음 호출에서 재기동 비용 한 번만 발생합니다.

## 세션 탐색 (Session discovery)

`ocs_sessions`는 GUI 디스크립터 파일을 읽고 프로브(probe)하기 전에 각 세션이 살아 있는지 먼저 확인합니다: 프로세스 생존 여부를 최우선으로 검사하고(운영체제에서 프로세스 테이블을 직접 읽지 않는 경우 캐시된 스냅샷 활용), 종료된 프로세스의 디스크립터는 삭제하며, 남은 모든 TCP 프로브에는 제한 시간(bounded timeout)을 적용합니다. 실행할 수 없는 검사 단계가 있더라도 세션을 살아 있는 것으로 간주하는 방향(fail-open)으로 동작하므로, 검사가 깨지더라도 탐색이 다소 느려질지언정 영구 교착(wedge)되지 않습니다.

동시 다발적인 에디터 기동은 `automation/starting.lock`(`{"pid":..,"started":unix_secs}`, 60초 TTL)으로 직렬화됩니다. 첫 번째 `launch_if_none: true` 호출자가 락을 획득해 GUI를 실행하면, 뒤이어 도착한 호출자들은 새 창을 중복으로 띄우는 대신 유효한 생존 클레임이 만든 동일한 디스크립터가 준비될 때까지 대기합니다. 만료된 클레임이나 이미 죽은 PID의 클레임은 회수되며, 디렉터리를 사용할 수 없는 경우에도 fail-open으로 동작하여 고장 난 락이 기동을 막지 않습니다. 이 동작은 `startup_lock_serializes_concurrent_launches`(획득, 대기, 만료 회수, 종료 PID 회수, 해제) 테스트로 검증됩니다.

## 요청 취소 (Cancellation)

`run()`은 피더(feeder) 스레드에서 `stdin`을 읽어 채널(`CancelPump`)로 전달하며, `stdout` 쓰기는 메인 루프만 단독으로 수행합니다. 대기 루프는 무조건 잠들지 않고 짧은 시간 단위(quanta)로 채널을 수거합니다. 진행 중인 요청을 지목하는 `notifications/cancelled` 알림이 도착하면 두 번째 `{"op":"cancel"}` 교환을 보내 GUI 프롬프트를 닫고, 뒤늦게 도착한 결과는 버리며 아무 응답도 보내지 않습니다. 폴링 사이에 도착한 취소는 대기 중 오퍼레이션 맵을 통해 처리되며, 이미 닫힌 오퍼레이션에 대한 재폴링은 GUI를 건드리지 않고 `cancelled`로 응답합니다. 사용자 대화형 선택(`user_select`, `getpoint`)은 단일 호출당 최대 10분 상한을 가지며 초과 시 명시적 타임아웃 오류로 종료되고, 그 외 모든 오퍼레이션은 1분 상한을 유지합니다.

## 오류 라우팅 (Error routing)

도구 호출 실패는 발생 지점에서 분류됩니다(`CallError`): 도구 도메인 실패(잘못된 인자, 오퍼레이션 실행 실패)는 모델이 다음 조치를 판단할 수 있는 안내 문구를 담아 `isError` 결과로 반환되고, 브리지 및 GUI 인프라 실패(활성 세션 없음, 전송 채널 끊김)는 JSON-RPC `-32603` 오류가 되며, 취소된 요청에는 응답을 보내지 않습니다. 리소스 미발견(Resource-not-found)은 협상된 프로토콜 세대를 따릅니다(최신 `-32602`, 레거시 `-32002`). 오류 결과에서는 `structuredContent`를 생략하는데, 엄격한 클라이언트는 성공 응답만 기술하는 `outputSchema`에 맞춰 이를 검증하기 때문입니다.

## 안전 모델 (Safety model)

클라이언트가 파괴적 호출 전에 항상 사용자에게 확인 창을 띄울 것이라고 가정해서는 안 됩니다. `ocs_execute`에는 `destructiveHint: true`가 표시되어 있지만, 실제 확인 여부는 클라이언트가 결정하며 서버에서는 관찰할 수 없습니다. 따라서 서버 측 검증만이 유일한 안전망입니다. 도면을 건드리기 전에 모든 인자를 검증하고, 파괴적 경로와 읽기 전용 경로를 별도 오퍼레이션으로 분리하며, 되돌릴 수 있는(reversible) 효과를 우선하세요.

## 브리지 실행 중 재빌드하기

브리지가 실행 중인 상태에서 링커가 실행 파일 덮어쓰기를 거부하는 경우(특히 Windows), 실행 중인 바이너리 파일의 이름을 다른 이름으로 옮겨 둔 뒤 재빌드하세요. 살아 있는 브리지는 이름이 바뀐 파일에서 계속 정상 서비스하며, 이후 클라이언트를 재시작해 새 바이너리로 다시 띄운 뒤 기존 파일을 삭제하면 됩니다.

## 규격 준수 게이트 (Conformance gates)

다음 테스트들이 프로토콜 규격 준수를 보장합니다. 항상 통과 상태를 유지하고 프로토콜 변경 시 함께 확장하세요:
`tool_schema_digest_is_pinned`,
`initialize_is_spec_pure_with_experimental_build`,
`malformed_requests_get_jsonrpc_errors`,
`legacy_list_results_carry_sep2549_ttl`,
`resource_not_found_code_follows_era`,
`non_object_input_is_invalid_request`,
`unknown_tool_is_a_protocol_error_with_names`,
`cancel_matching_and_wait_deadlines`.

엔드투엔드 검증에는 로컬 빌드를 대상으로 공식 MCP Inspector CLI를 실행하세요(헤드리스 안전 메서드인 `initialize`, `tools/list`, `resources/list`, `resources/read`만 해당하며, 실제 도면을 조작하는 항목은 활성 데스크톱 세션이 필요하므로 단위·수용 테스트에서 검증합니다).
