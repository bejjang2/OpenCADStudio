# 설치

Open CAD Studio는 Windows, Linux, macOS용 데스크톱 프로그램과 브라우저에서 실행되는 웹 앱으로 제공됩니다. 둘 다 같은 도면을 열고 같은 편집 도구를 사용합니다. 데스크톱 프로그램에서는 여기에 더해 파일 연결, 시스템 프린터로 인쇄, PDF 출력, 플러그인, 명령 스크립트, 명령행 자동화를 사용할 수 있습니다.

모든 다운로드는 항상 최신 릴리스를 가리키는 [다운로드 페이지](https://www.opencadstudio.com/download/)에 있습니다. 모든 릴리스와 그 파일은 [릴리스 페이지](https://github.com/HakanSeven12/OpenCADStudio/releases)에도 나열되어 있습니다.

## 웹 앱

최신 브라우저에서 [opencadstudio.com](https://www.opencadstudio.com)을 엽니다. 아무것도 설치되지 않습니다. 컴퓨터나 휴대전화에서 도면을 선택하고, 저장하면 파일로 다운로드됩니다. 네이티브 플러그인과 명령행 자동화는 브라우저에서 사용할 수 없습니다.

## Windows

프로세서에 맞는 패키지를 선택합니다. 대부분의 PC는 `x86_64`, ARM 프로세서는 `arm64`입니다.

| 패키지 | 사용하는 경우 |
|---|---|
| `…-windows-x86_64-installer.msi` | 시작 메뉴 바로가기, DWG/DXF 파일 연결, 파일 관리자의 도면 미리보기 이미지가 필요한 경우입니다. 이 패키지를 권장합니다. |
| `…-windows-x86_64-portable.exe` | USB 드라이브 등에서 설치하지 않고 프로그램을 실행하려는 경우입니다. |
| `…-windows-x86_64-portable-lisp.zip` | 위와 같으며 OpenCAD LISP 플러그인과 그 IDE, 튜토리얼이 들어 있습니다. |

### OpenCAD LISP가 포함된 Windows 휴대용 버전

파일 하나로 된 `portable.exe`에는 편집기만 들어 있습니다. 설치하지 않고 **OpenCAD LISP** 탭, IDE, 튜토리얼을 사용하려면 [최신 릴리스](https://github.com/HakanSeven12/OpenCADStudio/releases/latest)에서 `…-windows-x86_64-portable-lisp.zip`(또는 `…-windows-arm64-portable-lisp.zip`)을 다운로드합니다. ZIP 전체를 빈 폴더에 풀고 `OpenCADStudio.exe`를 실행합니다. 프로그램을 옮길 때는 `plugins` 폴더를 실행 파일 옆에 함께 둡니다. LISP가 작동하는지 확인하려면 명령행에 `(+ 17 25)`를 입력하고 `42`가 표시되는지 봅니다.

v2026.52까지의 릴리스에는 이 ZIP이 없습니다. 그런 릴리스용으로 직접 만들려면 프로세서에 맞는 서명된 MSI와 [New-Portable.ps1](https://github.com/HakanSeven12/OpenCADStudio/blob/main/packaging/windows/New-Portable.ps1)을 같은 폴더에 저장하고, 다음 명령에서 파일 이름을 MSI의 원래 이름으로 바꿔 실행합니다:

```powershell
.\New-Portable.ps1 .\OpenCADStudio-v2026.52-windows-x86_64-installer.msi
```

프로그램을 설치하지 않고 MSI 옆에 ZIP 파일을 만듭니다.

## Linux

**AppImage.** 프로세서에 맞는 AppImage(`linux-x86_64` 또는 `linux-aarch64`)를 다운로드하고 실행 권한을 준 다음 실행합니다:

```bash
chmod +x OpenCADStudio-*-linux-x86_64.AppImage
./OpenCADStudio-*-linux-x86_64.AppImage
```

**Flatpak.** 프로그램은 FlatPark를 통해 Flatpak으로도 배포되며, 새 릴리스가 나오면 함께 갱신됩니다:

```bash
flatpak remote-add --if-not-exists flatpark https://dl.flatpark.org/flatpark.flatpakrepo
flatpak install flatpark io.github.HakanSeven12.OpenCadStudio
```

Flatpak 버전은 시스템 파일 선택기로 도면을 열고 저장합니다. 다른 파일을 가리키는 외부 참조와 언더레이를 사용하려면 홈 폴더에 접근할 수 있어야 합니다:

```bash
flatpak override --user --filesystem=home io.github.HakanSeven12.OpenCadStudio
```

**Snap.** 릴리스마다 snap 패키지도 있습니다. 아직 스토어에 등록되지 않아 `--dangerous` 옵션으로만 설치할 수 있고 자동으로 업데이트되지 않습니다.

## macOS

1. Mac에 맞는 `.dmg`를 다운로드합니다. M 시리즈 Mac은 `macos-arm64`, 이전 Mac은 `macos-x86_64`입니다.
2. 파일을 열고 **OpenCADStudio.app**을 **Applications**(응용 프로그램)으로 끌어다 놓습니다.
3. 처음 실행할 때 차단되면 **System Settings › Privacy & Security**(시스템 설정 › 개인정보 보호 및 보안)에서 앱을 허용합니다.

## 업데이트

데스크톱 프로그램은 시작할 때 새 릴리스가 있는지 확인하고, 있으면 알려 줍니다. 기존 패키지 위에 새 패키지를 설치하면 됩니다. 설정, 별칭, 단축키는 유지됩니다.

## 설정이 저장되는 위치

설정, 별칭 파일, 단축키, 사용자 패턴과 사용자 선종류는 한 폴더에 보관됩니다:

| 시스템 | 폴더 |
|---|---|
| Windows | `%APPDATA%\OpenCADStudio` |
| Linux | `~/.config/OpenCADStudio`(또는 `$XDG_CONFIG_HOME/OpenCADStudio`) |
| macOS | `~/Library/Application Support/OpenCADStudio` |

## 언어

인터페이스는 24개 언어로 제공됩니다. 기본적으로 시스템 언어를 따릅니다. **Options › General**(옵션 › 일반)에서 변경할 수 있습니다.

## 소스에서 빌드

이 프로그램은 Rust로 작성되었습니다. 최신 안정 버전의 Rust 툴체인을 설치한 상태에서 다음을 실행합니다:

```bash
git clone https://github.com/HakanSeven12/OpenCADStudio.git
cd OpenCADStudio
cargo build --release --bin OpenCADStudio
```

Linux에서는 일반적인 그래픽 및 글꼴 개발 패키지가 필요합니다. 패키지 목록과 웹 빌드 절차는 [README](https://github.com/HakanSeven12/OpenCADStudio#build-from-source)에 있습니다.
