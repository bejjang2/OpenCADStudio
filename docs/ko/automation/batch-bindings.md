# 종속 배치 단계 (Dependent batch steps)

배치(`batch`)의 각 단계는 오퍼레이션 파라미터를 앞서 완료된 단계의 응답 값에 바인딩할 수 있습니다. `step`은 0부터 시작하는 인덱스이며, `path`는 `results` 배열 내 해당 단계 항목을 가리키는 RFC 6901 JSON Pointer입니다. 바인딩된 값은 원래의 JSON 타입을 그대로 유지합니다.

읽기 전용 검사 오퍼레이션(`query`, `blocks`, `takeoff`, `check_clearances`, `measure`, `measure_text`, `records`, `state`, `layers`, `layouts`, `hatch_patterns` 등) 역시 유효한 배치 단계이므로, 추가 왕복 통신 없이 단일 배치 안에서 도면을 조회하고 조회 응답 필드를 바인딩해 곧바로 편집까지 수행할 수 있습니다.

예를 들어 `result.handles`를 반환하는 단계 직후에 해당 엔티티들을 그룹으로 묶으려면 다음과 같이 작성합니다:

```json
{"op":"group_create","name":"walls","bindings":{"handles":{"step":0,"path":"/result/handles"}}}
```

참조 대상 오퍼레이션의 실제 결과 구조를 그대로 사용하세요. 문서 상태(`state`)와 변경 내역(`changes`)은 단계별 `result`와 별도로 저장되므로 이 바인딩을 통해 참조할 수 없습니다. 오퍼레이션에 선언된 파라미터만 바인딩할 수 있으며, 하나의 파라미터에 리터럴 값과 바인딩을 동시에 지정할 수 없습니다. 뒤쪽 단계를 가리키는 전방 참조나 자기 자신 단계에 대한 참조는 잘못된 형식의 바인딩 및 유효하지 않은 정적 파라미터와 마찬가지로 실행 디스패치 전에 거부됩니다. 바인딩이 해석된 파라미터는 실행 전 일반 오퍼레이션 검증을 동일하게 거칩니다.

존재하지 않는 경로, 실패한 선행 단계, 또는 잘못된 해석 타입이 발생하면 해당 종속 단계가 실패하고 배치가 중단됩니다. 일반 배치는 트랜잭션이 아니므로 이미 실행된 앞 단계의 변경 사항은 그대로 적용된 채 남습니다. 동일한 요청과 `request_id`로 재시도하면 앞 단계를 다시 실행하지 않고 보관된 실패 결과를 반환합니다. 실행 중인 배치를 이어서 확인할 때는 동일한 `request_id`를 유지하세요. 출력 크기를 줄이려면 `response_detail: "summary"`를 사용하고, 아무것도 실행하지 않고 보관된 세부 결과만 조회하려면 `batch_result` 읽기 오퍼레이션을 사용하세요.

## 원자적 배치와 어설션 (Atomic batches and assertions)

`"atomic": true`(실행 취소 이력에 표시할 선택적 `"label"`과 함께)를 설정하면 모든 단계를 하나의 유지된 트랜잭션(held transaction) 안에서 실행합니다. 배치 전체가 단일 실행 취소(Undo) 단계로 커밋되며, 어느 한 단계라도 실패하거나 어설션 실패, 취소, 커밋 실패가 발생하면 전체가 롤백되어 도면과 실행 취소 이력에 아무 흔적도 남기지 않습니다(`rolled_back: true`; 커밋 결과가 있을 경우 `transaction` 아래에 포함). 대화형 단계, 문서를 교체·전환·닫는 오퍼레이션, 파일을 기록하는 오퍼레이션(`save`, `plot`, `wblock` 등), 문서 간 복사, `undo`/`redo`, 플러그인 호출은 원자적 배치 안에서 거부됩니다.

어설션(Assertions)은 배치 내부에 작성하는 자가 검증 조건입니다. 각 항목은 `{"check": <배치 가능한 읽기 요청>, "path": <JSON Pointer, 기본값 "">, <연산자 1개>: <기댓값>}` 형태이며 정확히 하나의 연산자(`equals`, `not_equals`, `exists`, `not_exists`, `contains`, `at_least`, `at_most`, `in`, `starts_with`, `ends_with`)를 가집니다. 숫자는 수치로 비교하며(`1`과 `1.0`은 같음), 경로가 존재하지 않으면 `exists`/`not_exists`를 제외한 모든 연산자가 실패합니다. 세 위치에 지정할 수 있습니다:

- 배치 수준 `"require"`: 첫 단계 실행 전(및 원자적 트랜잭션 시작 전)에 검사합니다. 실패 시 아무 단계도 실행되지 않습니다.
- 배치 수준 `"expect"`: 마지막 단계 완료 후, 원자적 배치가 커밋되기 직전에 검사합니다.
- 단계별 `"expect"`: 해당 단계가 성공한 직후에 검사합니다. `check`를 생략하면 해당 단계 자신의 결과 객체(바인딩이 읽는 것과 동일한 객체)를 검사하고, `check` 읽기 요청을 지정하면 최신 도면 상태를 조회해 검사합니다. 일반(비원자적) 배치에서도 동작하며, 실패 시 앞선 변경을 롤백하지 않고 배치를 즉시 중단합니다.

어설션이 실패하면 `code: "assertion_failed"` 및 연산자·경로·기댓값·실젯값을 담은 `assertions` 배열과 함께 배치가 중단됩니다. `summary` 응답 모드에서는 어설션 실패 정보가 `attention`에도 표시됩니다.

```json
{"op":"batch","request_id":"walls-1","atomic":true,"label":"Walls",
 "require":[{"check":{"op":"layers"},"path":"/count","at_least":1}],
 "steps":[{"op":"entities_create","entities":[{"type":"Line","start":[0,0],"end":[10,0]}],
            "expect":[{"path":"/result/handles/0","exists":true}]}],
 "expect":[{"check":{"op":"query","type":"Line"},"path":"/count","at_least":1}]}
```

## 유지형 트랜잭션과 체크포인트 (Held transactions and checkpoints)

동일한 유지형 트랜잭션을 `tx_begin`(`request_id`가 트랜잭션 ID가 되며 선택적 `label` 지원), `tx_commit`, `tx_rollback`(선택적 `tx_id`)을 통해 단계별로 직접 제어할 수도 있습니다. 모든 문서를 통틀어 동시에 하나의 트랜잭션만 열 수 있으며, 다른 클라이언트는 `transaction_busy`를, 잘못된 `tx_id`는 `transaction_mismatch`를 받습니다. 트랜잭션이 열려 있는 동안에는 `undo`/`redo`, 문서 전환/닫기, 저장, 체크포인트 오퍼레이션이 거부됩니다. 열린 트랜잭션은 10분이 경과하거나 사용자가 화면에서 직접 조작하면 자동으로 롤백됩니다. `state.transaction`과 `checkpoint_list`에서 열린 트랜잭션 상태를 확인할 수 있습니다.

`checkpoint_save`는 활성 문서의 실행 취소(Undo) 스트림 현재 위치에 이름이 붙은 표식(mark)을 기록합니다(문서당 최대 32개, 초과 시 가장 오래된 항목이 축출되며 `evicted` 필드에 표시됨). `checkpoint_restore`는 Undo/Redo 스트림을 따라 해당 표식 위치로 이동하며, 표식이 없거나 히스토리 분기/절삭으로 사라진 경우 `checkpoint_not_found` 또는 `stale_checkpoint`로 실패합니다. `checkpoint_discard`는 표식을 삭제하고, `checkpoint_list`(읽기 오퍼레이션)는 Undo/Redo 깊이와 함께 표식 목록을 반환합니다. 체크포인트는 도면 사본이 아니라 히스토리 상의 표식이므로 비용이 매우 가볍고 자신이 가리키는 히스토리와 수명을 함께합니다.
