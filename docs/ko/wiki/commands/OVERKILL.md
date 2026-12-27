---
summary: 선택 항목에서 중복되거나 겹치는 객체를 제거하고, 겹치거나 끝과 끝이 이어진 동일선상의 선과 호를 병합합니다.
related: PURGE, JOIN, ERASE
ribbon: 관리(Manage) 탭 › 정리(Cleanup) 패널
---

## 사용법
1. 객체를 선택하거나, 명령을 실행하고 객체 선택 프롬프트에서 선택합니다.
2. 중복 객체 삭제 대화상자가 열립니다.
3. **Tolerance**(공차)를 설정하고 객체를 비교할 때 무시할 특성을 선택합니다.
4. 옵션을 선택하고 **OK**(확인)을 클릭합니다.
5. 검사, 제거, 수정된 객체 수가 명령행에 표시됩니다.

## 옵션
| 옵션 | 기능 |
|---|---|
| **Tolerance**(공차) | 두 값이 얼마나 차이 나도 같은 것으로 볼지 정합니다. 도면 단위의 길이입니다. 단위 이름을 쓰면 변환되고(`0.01mm`), 산술식도 쓸 수 있습니다. |
| **Ignore object property**(객체 특성 무시) | 비교에서 제외할 특성입니다: 색상, 레이어, 선종류, 선종류 축척, 선가중치, 두께, 투명도, 플롯 스타일, 재료. **Select All**(모두 선택)과 **Clear All**(모두 지우기)는 모든 특성을 한꺼번에 설정합니다. |
| **Optimize segments within polylines**(폴리라인 내 세그먼트 최적화) | 폴리라인 안의 중복되거나 겹치는 세그먼트도 정리합니다. |
| **Combine co-linear objects that partially overlap**(부분적으로 겹치는 동일선상 객체 결합) | 겹치는 동일선상의 객체를 하나로 병합합니다. |
| **Combine co-linear objects when aligned end to end**(끝과 끝이 이어진 동일선상 객체 결합) | 끝과 끝이 닿는 동일선상의 객체를 병합합니다. |
| **Maintain associative objects**(연관 객체 유지) | 연관된 치수나 해치 경계 객체 같은 연관 객체를 그대로 둡니다. |

## 명령행 형식
`-OVERKILL`은 같은 설정을 명령행에서 물으므로 스크립트에 적합합니다.
1. 객체를 선택합니다.
2. 옵션을 입력합니다 [Done/Ignore/tOlerance/optimize Plines/combine parTial overlap/combine Endtoend/Associativity] <Done>. 현재 값이 프롬프트 위에 표시됩니다.
3. **Ignore**(무시) (`I`)는 무시할 특성 하나를 묻습니다: None, All, Color, LAyer, Ltype, ltScale, LWeight, Thickness, TRansparency, plotSTyle 또는 Material. **tOlerance**(공차) (`O`)는 값을 묻습니다. **optimize Plines**(폴리라인 최적화) (`P`), **combine parTial overlap**(부분 겹침 결합) (`T`), **combine Endtoend**(끝과 끝 결합) (`E`), **Associativity**(연관성) (`A`)은 예 또는 아니요를 묻습니다.
4. Enter 키(완료)를 눌러 정리를 실행합니다.

## 참고
- 일치하는 두 객체 중 더 오래된 객체가 유지됩니다.
- 잠긴 레이어의 객체는 변경되지 않습니다.
- 설정은 다음 실행을 위해 기억됩니다.
- 정리는 하나의 실행 취소 단계입니다.
