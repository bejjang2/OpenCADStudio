# 플러그인 레지스트리

`registry.json`은 Open CAD Studio가 **플러그인 관리자(Plugin Manager) → 마켓플레이스(marketplace)**에서 제공하는 엄선된 서드파티 플러그인 목록입니다. 애플리케이션이 실행 중에 본 저장소의 `main` 브랜치에서 이 파일을 직접 가져오므로, 항목을 추가하면 앱 업데이트 없이도 모든 사용자가 해당 플러그인을 검색하고 설치할 수 있습니다.

## 플러그인 등록 방법

[`registry.json`](../../../plugins/registry.json) 배열에 객체 하나를 추가하는 풀 리퀘스트(Pull Request)를 열어 주세요:

```json
{
  "repo": "your-account/your-plugin-repo",
  "name": "사용자에게 표시할 플러그인 이름",
  "description": "플러그인 기능을 한 줄로 설명하는 문구."
}
```

연결되는 저장소의 필수 요건:

- [`ocs_plugin_api`](../../../crates/ocs_plugin_api)를 대상으로 `cdylib`를 빌드하고, `ocs_plugin_api::export_plugin!` 매크로를 통해 호스트 심볼을 내보내야 합니다.
- 플랫폼별 바이너리와 `plugin.toml`을 **GitHub Release** 에셋으로 배포해야 합니다(템플릿 및 릴리스 워크플로 예시는 [opencad-example-plugin](https://github.com/HakanSeven12/opencad-example-plugin) 참고). 에셋 파일명에는 플랫폼 식별자가 포함되어야 합니다(예: `your.plugin-linux-x86_64.so`, `…-windows-x86_64.dll`, `…-macos-aarch64.dylib`).
- `plugin.toml`은 호스트와 호환되는 `api_version`(3 이상)을 선언해야 합니다. API 4부터는 라이브러리를 빌드할 때 사용한 `rustc_version`과 `acadrust_source`도 함께 기록해야 하며, 호스트는 두 값이 자신의 빌드 정보와 일치할 때만 플러그인을 로드합니다. API 14부터는 빌드 시 사용한 `ocs_plugin_api`의 `wire_schema`(`target/release/build/ocs_plugin_api-*/out/version_info.json`에 기록됨)를 포함할 수 있으며, 스키마가 다른 호스트에서는 플러그인을 기동하지 않고 '호환되지 않음(Incompatible)'으로 표시하고 플러그인 관리자도 해당 릴리스를 제공하지 않습니다. API 90부터 코덱 타입을 전혀 주고받지 않는 플러그인(`BuiltinPlugin::codec_free`)은 `wire_schema = "none"`으로 선언하여 코덱 타입이 변경되어도 계속 로드될 수 있습니다. 자세한 내용은 [plugin-architecture.md](../../plugin-architecture.md)의 "Plugins free of the codec types" 절을 참고하세요.

호스트는 사용자의 플랫폼에 맞는 릴리스를 읽고 API 버전을 검증한 뒤 사용자의 플러그인 폴더에 설치합니다.

> 레지스트리 등재는 목록 큐레이션일 뿐 보증이나 보안 감사를 의미하지 않습니다. 플러그인을 설치하면 해당 네이티브 코드가 실행되므로, 설치에 따른 책임은 사용자에게 있습니다.
