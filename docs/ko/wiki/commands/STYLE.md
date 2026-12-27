---
summary: 문자 스타일을 만들고, 편집하고, 복사하고, 가져오고, 삭제하고, 현재 스타일을 설정하는 문자 스타일 관리자를 엽니다.
related: TEXT, MTEXT, RENAME, PURGE
ribbon: 주석(Annotate) 탭 › 문자(Text) 패널
---

## 사용법
1. `STYLE`을 입력하거나, 메뉴에서 **Text Style...**(문자 스타일)을 선택하거나, 리본에서 문자 패널의 대화상자 실행 버튼을 사용합니다.
2. 목록에서 스타일을 선택합니다. **Used in drawing**(도면에서 사용 중)은 사용 중인 스타일만 목록에 표시합니다. 목록을 클릭한 뒤에는 위쪽 및 아래쪽 화살표 키로 위나 아래의 스타일을 선택할 수 있으며, 첫 번째와 마지막 스타일에서 멈춥니다. 적용하지 않은 변경이 있으면 클릭했을 때와 마찬가지로 창에서 먼저 묻습니다.
3. 목록 버튼을 사용하여 새 스타일을 만들거나, 복사, 삭제하거나, 다른 도면에서 스타일을 가져오거나, 선택한 스타일을 현재로 설정합니다.
4. 선택한 스타일을 편집합니다:
   - **Font**(글꼴): 글꼴 파일과 **Font style**(글꼴 스타일)을 설정합니다. **TrueType fonts only**(TrueType 글꼴만)은 목록의 범위를 좁힙니다. **Use SHX Big Font**(SHX 큰 글꼴 사용)은 **Big Font file**(큰 글꼴 파일)과 함께 사용합니다.
   - **Size**(크기): **Annotative**(주석)과 **Fixed height**(고정 높이)를 설정합니다. 주석 축척이 적용되는 스타일에서는 고정 높이 대신 **Paper text height**(용지 문자 높이)를 설정합니다. 높이가 0이면 문자를 배치할 때 높이를 묻습니다.
   - **Effects**(효과): **Upside down**(거꾸로), **Backward**(반대로), **Vertical**(수직), **Width factor**(폭 비율), **Oblique angle**(기울기 각도).
   - 높이는 도면 단위의 길이입니다(`2cm`). 폭 비율에는 산술식(`=3/2`)을 사용할 수 있지만 단위 이름은 사용할 수 없습니다. 기울기 각도는 도면의 각도 단위에 관계없이 도 단위이며, 각도 단위 이름을 붙이면 변환됩니다(`50g`).
5. **Preview**(미리보기)와 **Texts using this style**(이 스타일을 사용하는 문자) 목록을 확인한 다음 **Apply**(적용)을 클릭합니다.

## 명령행 형식
`-STYLE`은 각 설정을 명령행에서 물으므로 스크립트에 적합합니다:
1. `Enter name of text style or [?]` (`?`를 입력하면 스타일이 나열됩니다). 새 이름을 입력하면 새 스타일이 만들어집니다.
2. `Specify full font name or font filename (TTF or SHX)`. 확장자가 없는 이름은 `.shx` 글꼴로 처리됩니다.
3. `Specify height of text`
4. `Specify width factor`
5. `Specify obliquing angle`
6. `Display text backwards? [Yes/No]`
7. `Display text upside-down? [Yes/No]`
8. `Vertically? [Yes/No]` (쉐이프 글꼴일 때만 묻습니다)

그러면 해당 스타일이 현재 문자 스타일이 됩니다.

## 참고
- 부착된 참조에서 온 스타일은 읽기 전용입니다.
- 적용하기 전에 관리자는 변경될 특성과 스타일의 개수를 표시하며, 필드에 잘못된 값이 있는 동안에는 적용할 수 없게 합니다.
- 스크립트에서는 `STYLE` 뒤에 단어를 이어 쓸 수도 있습니다. `STYLE LIST`(또는 `?`)는 스타일을 나열하고, `STYLE NEW <name>`은 스타일을 만들며, `STYLE FONT <style> <font file>`, `STYLE WIDTH <style> <factor>`, `STYLE OBLIQUE <style> <degrees>`는 설정 하나를 변경합니다. 비율에는 산술식(`=3/2`)을, 각도에는 모든 각도 단위(`50g`)를 사용할 수 있습니다. [숫자 입력](../pages/Precision-Drawing.md#숫자-입력)을 참고하십시오.
- `-STYLE`은 기본값과 `?` 목록을 도면의 단위로 표시합니다. 높이는 길이 형식([`LUNITS`](../sysvars/LUNITS.md), [`LUPREC`](../sysvars/LUPREC.md))을, 기울기 각도는 각도 형식([`AUNITS`](../sysvars/AUNITS.md), [`AUPREC`](../sysvars/AUPREC.md))을 사용하며, 폭 비율은 소수 자릿수가 [`LUPREC`](../sysvars/LUPREC.md)인 십진수입니다.
