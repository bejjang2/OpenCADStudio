# 번역 참여

Open CAD Studio의 인터페이스 문구는 저장소의 [`locales/`](https://github.com/HakanSeven12/OpenCADStudio/tree/main/locales) 아래에 언어마다 하나씩 [Fluent](https://projectfluent.org/)(`.ftl`) 파일로 보관되어 있습니다.

```text
locales/en-US/opencadstudio.ftl   the source catalog, in English
locales/de-DE/opencadstudio.ftl   German
locales/tr-TR/opencadstudio.ftl   Turkish
...
```

`en-US`가 원본입니다. 다른 모든 카탈로그는 원본과 똑같은 키를 가지며 문구만 번역되어 있습니다. 언어는 **Options › General**(옵션 › 일반)에서 고릅니다. *System language*(시스템 언어)를 고르면 인터페이스가 운영 체제의 언어를 따릅니다.

## 카탈로그의 모양

```ftl
language =
    .system = System language
    .english = English

text-panel = Text
    .counts = { $characters ->
        [one] { $characters } character
       *[other] { $characters } characters
    }
```

- `language`와 `text-panel`은 메시지이고, `.system`과 `.counts`는 메시지의 속성입니다. 메시지와 속성의 이름(`=`의 왼쪽)은 절대 번역하지 않으며, `=`의 오른쪽에 있는 문구만 번역합니다.
- `{ $name }`은 개수나 파일 이름처럼 프로그램이 채워 넣는 값입니다. 이런 값은 이름을 바꾸지 않고 모두 그대로 둡니다. 문장 안에서 위치를 옮기는 것은 괜찮습니다.
- `{ $n -> [one] ... *[other] ... }`는 숫자에 따라 문구를 고릅니다. 번역하는 언어의 복수형(`[one]`, `[few]`, `[many]`, `[other]` 등)을 사용합니다. `*`는 기본값을 나타내며 반드시 있어야 합니다.
- 명령 이름과 `[Convert/Revert/Show/Hide]`, `<Convert>` 같은 프롬프트의 옵션은 사용자가 입력하는 글자입니다. 다른 카탈로그처럼 영어로 둡니다: `BCONSTRUCTION  Geometrie wählen oder [Convert/Revert/Show/Hide]:`.

## 기존 언어를 고치거나 다듬기

1. GitHub에서 저장소를 포크합니다.
2. `locales/<language>/opencadstudio.ftl`을 편집합니다(예: `locales/fr-FR/opencadstudio.ftl`). `locales/en-US/opencadstudio.ftl`에서 영어 문구를 검색하여 키를 찾은 다음, 해당 언어의 파일에서 같은 키를 찾습니다.
3. 풀 리퀘스트를 엽니다. 작은 풀 리퀘스트(한 번에 인터페이스의 한 영역)가 가장 빨리 검토됩니다.

앱을 빌드하지 않고 변경 결과를 확인하려면, 편집한 파일을 다음 위치 중 하나의 `locales/<tag>/` 폴더에 넣고 **Options › General**에서 언어를 선택합니다(편집할 때마다 다른 언어를 선택했다가 다시 돌아오면 파일을 새로 읽습니다).

- 설정 폴더: Windows는 `%APPDATA%\OpenCADStudio\locales\`, macOS는 `~/Library/Application Support/OpenCADStudio/locales/`, Linux는 `~/.config/OpenCADStudio/locales/`;
- 프로그램(`OpenCADStudio.exe`) 옆의 `locales` 폴더.

예를 들면 `~/.config/OpenCADStudio/locales/fr-FR/opencadstudio.ftl`입니다. 여기에 있는 파일이 내장된 파일 대신 사용되며, 여기에 없는 파일은 내장된 사본을 사용합니다. `command-summaries.txt`도 같은 방식으로 작동합니다(언어마다 한 번만 읽으므로 편집한 다음에는 앱을 다시 시작해야 합니다). 앱을 직접 빌드하여 실행하려면 저장소의 README를 따릅니다.

## 명령 요약

리본 툴팁과 명령행 제안에 나오는 한 줄 도움말은 각 명령과 시스템 변수의 도움말 페이지에 있는 영어 `summary:` 줄에서 가져옵니다. 언어마다 `locales/<tag>/command-summaries.txt`에 한 줄에 하나씩 `NAME = summary` 형식으로 번역할 수 있습니다(독일어에는 이 파일이 있습니다: [`locales/de-DE/command-summaries.txt`](https://github.com/HakanSeven12/OpenCADStudio/blob/main/locales/de-DE/command-summaries.txt)). 파일에 없는 이름은 영어 요약으로 표시되므로, 한 번에 몇 줄씩 늘려 가도 됩니다. `NAME`은 그대로 두고, 문구 안의 명령 이름과 옵션도 영어로 둡니다.

## 새 언어 추가

1. `locales/en-US/`를 `locales/<tag>/`로 복사하고 `opencadstudio.ftl`을 번역합니다. `<tag>`는 `sv-SE`나 `uk-UA` 같은 언어 태그입니다. 아직 번역하지 않은 문구는 영어로 남겨 두어도 되지만, 키는 모두 있어야 합니다.
2. `src/i18n.rs`에서 새 언어를 `Language`(태그는 `#[serde(rename = "...")]`에 지정), `Language::ALL`, `requested()`, `label()`에 추가합니다.
3. **모든** 카탈로그의 `language` 메시지에 새 언어의 이름을 추가합니다(예: `.swedish = Svenska`). 그래야 어떤 언어를 쓰든 언어 목록에 나타납니다.

코드 부분이 부담스러우면 번역한 `.ftl` 파일만으로 풀 리퀘스트를 열고 그렇다고 적어 주십시오. 관리자가 코드에 연결합니다.

## 검사

풀 리퀘스트마다 테스트 모음이 모든 카탈로그를 원본과 비교하여 다음을 검사합니다.

- 빠진 키가 없고, 남거나 중복된 키도 없는지;
- 파일이 올바른 Fluent 구문인지;
- 각 문구에 영어 문구와 같은 `{ $name }` 값이 있는지;
- 영어 문구가 비어 있지 않은 곳에 빈 문구가 없는지.

같은 검사를 로컬에서도 실행할 수 있습니다.

```bash
cargo test --lib every_catalog_covers_and_formats_the_source_catalog
```

## 플러그인

플러그인도 같은 방식으로 번역할 수 있습니다. 플러그인은 시작할 때 `OCS_LANGUAGE`로 인터페이스 언어를 받으므로(`ocs_plugin_api::host_language()`로 읽음), 자체 `.ftl` 파일을 함께 배포하고 거기에서 레이블을 고를 수 있습니다. 인터페이스 언어가 바뀌면 OCS는 새 언어로 플러그인을 다시 시작합니다. 플러그인의 번역은 그 플러그인의 저장소에 제출합니다.
