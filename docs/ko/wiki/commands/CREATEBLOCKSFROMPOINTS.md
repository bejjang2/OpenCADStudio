---
summary: COGO 점을 번호, 표고, 설명을 속성으로 가진 블록 참조로 바꿉니다.
related: CONVERTCADPOINTS, REPLACELEGACYPOINTBLOCKS
---

## 사용법
1. 명령을 실행합니다. 창이 열립니다.
2. 공간 필터(없음, 현재 화면 또는 도면에서 지정한 윈도우), 점 그룹, 블록(POINT 속성이 있는 기존 블록 또는 새 블록), 블록 레이어를 선택합니다.
3. **OK**(확인)을 누릅니다.

## 참고
- 새 블록에는 ELEV, POINT, DESC 속성이 ELEV, PNTS, DESC 레이어에 만들어집니다.
- 점의 번호를 이미 가진 블록이 있으면 Skip(건너뛰기), Overwrite(덮어쓰기), Cancel(취소) 중에서 묻습니다. 이미 만들어진 블록은 그대로 남습니다.
