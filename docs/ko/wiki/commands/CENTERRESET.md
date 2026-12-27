---
summary: 중심 표식과 중심선을 현재 중심 설정으로 재설정하고 그립으로 변경한 길이를 원래대로 되돌립니다.
related: CENTERMARK, CENTERLINE, CENTERDISASSOCIATE, CENTERREASSOCIATE
---

## 사용법
1. 중심 표식이나 중심선을 선택하거나, `CENTERRESET`을 실행하고 "Select center mark or centerline to reset:"에서 선택합니다.
2. Enter 키를 누릅니다. 재설정된 중심 객체의 개수가 표시됩니다.

## 참고
- 중심선의 양 끝에는 [`CENTEREXE`](../sysvars/CENTEREXE.md)의 연장 길이가 다시 적용되고, 늘리거나 줄인 길이는 모두 제거됩니다.
- 중심 표식에는 [`CENTERCROSSSIZE`](../sysvars/CENTERCROSSSIZE.md), [`CENTERCROSSGAP`](../sysvars/CENTERCROSSGAP.md), [`CENTEREXE`](../sysvars/CENTEREXE.md), [`CENTERMARKEXE`](../sysvars/CENTERMARKEXE.md)의 십자 크기, 간격, 연장 설정이 다시 적용되고, 그립으로 변경한 내용은 모두 제거됩니다.
- 선택 항목 중 중심 표식과 중심선만 처리하며 다른 객체는 무시합니다.
