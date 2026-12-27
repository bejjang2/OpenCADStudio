---
summary: TEXTEDIT가 객체 하나를 편집한 뒤 끝날지, 다음 객체를 계속 물을지 설정합니다.
related: TEXTEDIT
---

## 사용법
1. `TEXTEDITMODE`를 입력합니다.
2. 새 값을 입력합니다: `0` 또는 `Multiple`, `1` 또는 `Single`.

## 참고
- `0`(다중, 기본값): [`TEXTEDIT`](TEXTEDIT.md)가 Enter 키를 누를 때까지 객체를 계속 묻습니다.
- `1`(단일): `TEXTEDIT`가 객체 하나를 편집하고 끝납니다.
- 그 밖의 값은 "0 OR 1 OR MULTIPLE OR SINGLE이 필요합니다." 메시지와 함께 거부됩니다.
- 옵션의 "TEXTEDIT는 객체 하나를 편집하고 종료" 확인란도 같은 설정입니다. 이 설정은 도면이 아니라 세션 간에 유지됩니다.
