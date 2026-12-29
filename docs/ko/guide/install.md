---
title: 설치와 업데이트
description: Windows나 Linux에 Signal Lab 데스크톱 앱을 설치하고, 다운로드한 파일을 확인하고, 최신 상태로 유지하고, 다시 제거하는 방법을 설명합니다.
---

# 설치와 업데이트

Signal Lab은 GitHub에서 릴리스됩니다. 모든 릴리스에는 Windows와 Linux용 데스크톱 앱, 단독으로
쓰는 `signallab` 명령줄, 체크섬 목록이 들어 있습니다. 서버에서 실행하고 브라우저로 사용하려면
[서버](../server/index.md)를 참고하십시오.

## 무엇을 다운로드할까 {#downloads}

[최신 릴리스](https://github.com/ProAnima/SignalLab/releases/latest)를 열고 사용하는 시스템에 맞는
파일을 고르십시오. `<version>`은 `[[version]]`과 같은 릴리스 버전입니다.

| 파일 | 용도 |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 및 11, x64: 설치 프로그램 |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64: Debian, Ubuntu 및 그 계열 |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64: Fedora, RHEL, openSUSE 및 그 계열 |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, 모든 배포판, 설치 없이 실행 |
| `signallab-<version>-windows-x64.zip` | Windows용 명령줄 단독 |
| `signallab-<version>-linux-x64.tar.gz` | Linux용 명령줄 단독 |
| `SHA256SUMS.txt` | 위의 모든 파일의 SHA-256 체크섬 |

옆에 있는 `.sig` 파일과 `latest.json`은 앱 자체의 업데이트 기능이 사용하는 파일이므로 받을
필요가 없습니다.

## Windows {#windows}

Signal Lab은 Windows 10 및 11(x64)에서 실행됩니다. 두 버전 모두에 포함된 WebView2 런타임을
사용합니다(최신 상태의 Windows 10에는 들어 있습니다). 런타임이 없으면 설치 프로그램이 이를
알리고 Microsoft에서 설치할 것을 제안하며, 설치 전에 그 서명을 먼저 확인합니다.

### 설치 프로그램으로 설치하기 {#windows-setup}

1. `Signal-Lab-Setup-<version>.exe`를 실행합니다.
2. Windows SmartScreen이 PC를 보호했다고 표시하면 **추가 정보**를 선택한 다음
   **실행**을 선택합니다(아래 [SmartScreen](#smartscreen) 참고).
3. 설치 프로그램은 Windows 언어가 앱의 11개 언어 중 하나이면 그 언어로, 아니면 영어로
   열립니다. 제목 표시줄의 언어 버튼으로 바꿀 수 있습니다. 거기서 고른 언어는 한 번 앱의
   언어도 됩니다. 그 뒤로는 앱의 설정에서 바꿉니다.
4. 누구를 위해 설치할지 고릅니다. 기본값인 **나만 사용**은 `%LOCALAPPDATA%\Programs\Signal Lab`에
   설치하며 관리자 권한을 요청하지 않습니다. **이 컴퓨터의 모든 사용자**는
   `C:\Program Files\Signal Lab`에 설치하며, **설치**를 누를 때 Windows가 관리자 권한을 한 번
   요청합니다.
5. 다른 폴더를 원하면 폴더를 바꾸고, 옵션(바탕 화면 바로 가기, **PATH에 추가**, 그리고 모든
   사용자용일 때는 방화벽 규칙)을 고른 다음 **설치**를 누릅니다.
6. 설치가 끝나면 **Signal Lab 실행**(끄지 않으면 켜져 있음)이 Signal Lab을 시작합니다.

이미 설치된 버전 위에 새 버전의 설치 프로그램을 실행하면 그 자리에서 업데이트됩니다.
설치 프로그램에 **업데이트**가 표시되고, 폴더, 누구를 위해 설치되었는지, 설정과 데이터를
그대로 유지하며, 실행 중인 Signal Lab을 먼저 닫습니다.

### 설치 프로그램이 추가하는 것 {#windows-setup-adds}

설치 프로그램은 앱 외에 **명령줄**을 설치합니다. `signallab.exe`가 앱 옆에 설치되고,
**PATH에 추가**(끄지 않으면 켜져 있음)를 선택하면 그 폴더가 `PATH`에 추가됩니다. 나만 사용할 때는
사용자의 `PATH`, 모든 사용자용일 때는 컴퓨터의 `PATH`입니다. 따라서 이후에 여는 모든 터미널에서
`signallab`을 사용할 수 있습니다. [명령줄](../automation/cli.md)을 참고하십시오. 제거 프로그램은
바로 그 폴더를 다시 `PATH`에서 뺍니다.

Windows Defender 방화벽은 규칙이 허용할 때만 다른 컴퓨터가 프로그램에 접근하게 하며,
프로그램이 처음 수신을 시작할 때 화면 앞의 사용자에게 묻습니다. 여기서 *취소*를 누르면 다른
컴퓨터가 보내는 데이터가 아무 표시 없이 버려집니다.

- **이 컴퓨터의 모든 사용자**로 설치하면 설치 프로그램이 `signal-lab.exe`와 `signallab.exe`에
  대한 인바운드 규칙을 하나씩, *Signal Lab*과 *Signal Lab (command line)*을 개인 및 도메인
  네트워크에 추가합니다. 공용 네트워크는 닫힌 채로 남습니다. 이것은 옵션이며 끄지 않으면 켜져
  있습니다. 제거 프로그램이 이 규칙들을 제거합니다.
- **나만 사용**으로 설치하면 규칙을 추가하지 않습니다. 관리자 권한이 없는 설치 프로그램은
  방화벽을 변경할 수 없기 때문입니다. 무언가가 처음 수신을 시작할 때 앱이 Windows 자체의
  관리자 권한 요청 창으로 규칙 추가를 제안하며([방화벽 알림](interface.md#firewall-notice)
  참고), `signallab firewall allow`는 터미널에서 같은 일을 합니다.

이 컴퓨터 안의 트래픽(`127.0.0.1`)은 절대 필터링되지 않으므로, 루프백에서 하는 작업은
규칙 없이도 모두 동작합니다.

### 무인 설치 {#windows-unattended}

설치 프로그램은 명령줄에서 다음 스위치를 받습니다.

| 스위치 | 동작 |
| --- | --- |
| `/S` 또는 `--silent` | 창 없이, 아무것도 묻지 않고 설치하거나 업데이트합니다. 실패하면 오류 출력과 로그 `%TEMP%\signal-lab-setup.log`에 기록합니다. |
| `--scope user` 또는 `--scope machine` | 실행하는 사람만을 위해(기본값), 또는 이 컴퓨터의 모든 사용자를 위해 설치합니다. 후자에는 관리자 권한이 필요합니다. 업데이트는 찾은 사본이 있는 곳에 그대로 머뭅니다. |
| `--dir "C:\Tools\Signal Lab"` | 이 폴더에 설치합니다(업데이트는 찾은 폴더를 그대로 유지합니다). 맨 마지막에 오고 따옴표로 묶지 않는 `/D=C:\Tools\Signal Lab`도 동작합니다. |
| `--set desktop=off` | 옵션을 켜거나 끕니다. `desktop`(바로 가기), `path`(`PATH`의 `signallab`), `firewall`(규칙, 모든 사용자용일 때). 여러 개는 반복해서 지정합니다. |
| `--no-firewall` 또는 `/NOFIREWALL` | 방화벽 규칙을 추가하지 않습니다. `--set firewall=off`와 같습니다. |
| `--lang ru` | 설치 프로그램의 언어로, 앱의 언어 코드 중 하나입니다. |

다음 코드 중 하나로 종료합니다.

| 코드 | 의미 |
| --- | --- |
| `0` | 설치, 업데이트 또는 제거되었습니다. |
| `1` | 무언가 실패했습니다. 무엇인지는 로그에 있습니다. |
| `2` | 명령줄이 잘못되었습니다. 알 수 없는 스위치나 옵션, 또는 설치 프로그램이 제공하지 않는 설치 범위입니다. |
| `4` | WebView2 런타임이 없습니다. 자동 설치는 아무것도 내려받지 않으므로 런타임을 먼저 설치하십시오. |
| `5` | 관리자 권한이 필요했지만 거부되었습니다. |

예를 들어, 나만 사용하도록 다른 폴더에 자동으로 설치하려면 다음과 같이 합니다.

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

여러 컴퓨터에 Signal Lab을 배포하려면 각 컴퓨터에서 같은 파일을 모든 사용자용으로, 관리자로
또는 배포 도구에서 실행하십시오. MSI는 없습니다.

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### Signal Lab 1.3 이하에서 옮겨 오기 {#windows-older}

Signal Lab 1.3 이하에는 다른 설치 프로그램과 MSI가 있었습니다. 앱의 업데이트나 새 설치
프로그램의 실행은 찾은 것을 이어받습니다. 이전 사본을 그 사본 자체의 제거 프로그램으로 조용히
제거하되 설정과 데이터는 유지하고, 새 버전을 같은 폴더에 같은 사용자를 위해 설치합니다.

- **나만 사용하도록 설치한 경우.** 그 사본은 바로 가기, `PATH` 항목과 함께 그
  자리(`%LOCALAPPDATA%\Signal Lab`)에서 업데이트됩니다.
- **모든 사람용으로 설치했거나 MSI로 설치한 경우.** 그 사본은 `C:\Program Files\Signal Lab`에서
  여전히 모든 사용자용으로 업데이트됩니다. Windows가 관리자 권한을 한 번 요청합니다. 있던 방화벽
  규칙은 그대로 남고, 규칙이 없던 MSI 사본에는 규칙이 추가되지 않습니다.

### SmartScreen {#smartscreen}

설치 프로그램은 아직 코드 서명이 되어 있지 않으므로, Windows SmartScreen이 게시자를 알지 못해
경고와 함께 설치를 막을 수 있습니다. **추가 정보**를 선택하고, 파일이 릴리스 페이지에서 받은
바로 그 파일인지 확인한 다음 **실행**을 선택하십시오. 파일이 변경되지 않았음을 확실히 하려면
먼저 [`SHA256SUMS.txt`와 대조해 확인](#checksums)하십시오.

앱 자체의 업데이트는 서명되어 있으며 따로 검사합니다. [업데이트](#updates)를 참고하십시오.

## 다운로드한 파일 확인하기 {#checksums}

`SHA256SUMS.txt`에는 릴리스의 모든 파일에 대한 SHA-256 체크섬이 한 줄에 하나씩, 파일 이름과
함께 나열되어 있습니다. 이 파일을 확인할 파일 옆에 다운로드하고 비교하십시오.

Windows에서는 PowerShell에서 다음을 실행합니다.

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

두 해시가 같아야 합니다(`Get-FileHash`는 대문자로 출력하지만 대소문자는 상관없습니다).

Linux에서는 두 파일이 있는 폴더에서 다음을 실행합니다.

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

찾은 파일마다 뒤에 `OK`를 출력합니다. 다른 결과가 나오면 다운로드한 파일이 릴리스된 파일과
다르다는 뜻이므로 다시 다운로드하십시오.

## Linux {#linux}

Linux 앱은 x86_64용으로(Ubuntu 22.04에서) 빌드되며, 창을 그리는 웹 뷰인 WebKitGTK 4.1이
필요합니다. Arm 프로세서용 빌드는 없으므로, Arm 컴퓨터에서는 대신 [서버](../server/index.md)를
실행하십시오.

### .deb 패키지 {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt`가 패키지에 필요한 것을 함께 설치합니다. 패키지는 명령줄도 `/usr/bin/signallab`에
설치합니다.

### .rpm 패키지 {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

openSUSE에서는 같은 파일로 `sudo zypper install`을 사용하십시오. `.deb`와 마찬가지로 이
패키지도 명령줄을 `/usr/bin/signallab`에 설치합니다.

### AppImage {#linux-appimage}

AppImage는 설치 없이 실행됩니다.

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

AppImage에는 `signallab` 명령줄이 포함되어 있지 않습니다. 필요하면
[명령줄 압축 파일](#cli-archives)에서 받으십시오.

### Linux의 방화벽 {#linux-firewall}

Linux에서는 앱이 방화벽 알림을 표시하지 않습니다. `ufw`와 `firewalld`는 프로그램이 아니라
포트 단위로 동작하기 때문입니다. 둘 중 하나가 켜져 있고 다른 컴퓨터가 모니터, 리스너,
에뮬레이터, 릴레이에 접근해야 한다면 거기서 해당 포트를 여십시오. 예를 들면 다음과 같습니다.

```bash
sudo ufw allow 9000/udp
```

루프백 트래픽은 영향을 받지 않습니다.

## 명령줄 단독 설치 {#cli-archives}

데스크톱 설치 프로그램은 `signallab`을 함께 설치합니다. 앱이 없는 컴퓨터(빌드 에이전트, 서버,
랩 PC)를 위해 각 릴리스에는 명령줄만 따로 들어 있는 파일도 있습니다.

- `signallab-<version>-windows-x64.zip`에는 `signallab.exe`와 라이선스가 들어 있습니다.
- `signallab-<version>-linux-x64.tar.gz`에는 `signallab`과 라이선스가 들어 있습니다.

`PATH`에 있는 폴더에 압축을 푸십시오. Linux에서는 다음과 같습니다.

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

서버의 Docker 이미지에도 들어 있습니다. 사용 방법은 [명령줄](../automation/cli.md)을
참고하십시오.

## 업데이트 {#updates}

### 데스크톱 앱 {#updates-desktop}

데스크톱 앱은 게시된 릴리스에서만, 그리고 사용자가 원할 때만 스스로 업데이트합니다.

- **하루에 한 번 확인합니다.** [[ui:settings.updates.auto.label]] 옵션이 켜져 있으면(기본값) 앱은 마지막
  확인 후 하루 이상 지났을 때 시작 직후 새 릴리스를 찾고, 실행 중에 하루가 더 지날 때마다 다시
  찾습니다. 자동으로 확인하지 않으려면 설정의 [[ui:settings.section.updates]]에서 이 옵션을
  끄십시오.
- **지금 확인할 수도 있습니다.** 설정(헤더의 톱니바퀴 또는 <kbd>Ctrl</kbd>+<kbd>,</kbd>)을 열고
  [[ui:settings.section.updates]] 아래의 [[ui:settings.updates.check]] 버튼을 누르십시오.
- **확인할 때 보내는 내용.** 스튜디오의 업데이트 서비스(`hub.proanima.net`)에 이 설치가 받아야
  할 릴리스를 묻고, 그 서비스에 연결할 수 없을 때만 GitHub의 최신 릴리스로 갑니다. 요청에는
  앱 버전, 시스템 및 프로세서 종류, 이 설치를 위해 만든 임의의 번호가 담기며, 이 번호 덕분에
  새 릴리스를 일부 설치에 먼저 배포할 수 있습니다. 사용자나 이 컴퓨터를 식별하는 정보는 보내지
  않습니다.
- **릴리스를 찾으면** 콘솔에 알림이 표시되고, 헤더에 설정의 [[ui:settings.section.updates]]를 여는
  업데이트 버튼이 나타납니다. 거기서 [[ui:update.whats_new]]에 릴리스 노트가 표시됩니다.
- **클릭하기 전에는 아무것도 설치되지 않습니다.** [[ui:update.install]] 버튼을 누르십시오
  (실행 중인 작업이 있으면 버튼에 작업을 중지한다고 표시됩니다). Signal Lab은 아직 저장되지 않은
  모든 것을 저장하고, 실행 중인 모든 작업을 중지하고, 업데이트를 다운로드하고, 앱에 내장된 키로
  서명을 검사한 뒤(릴리스 과정에서 서명되지 않은 업데이트는 거부됩니다) 설치하고 새 버전으로 다시
  시작합니다.

Windows에서는 업데이트가 창 없이 설치 프로그램을 실행합니다. 설치 폴더, 설정, `PATH`, 방화벽
규칙을 그대로 유지하고 새 버전을 시작합니다. Linux에서는 AppImage를 교체하거나 새 `.deb` 또는 `.rpm` 패키지를 설치합니다.
패키지의 경우 시스템이 먼저 암호를 묻습니다.

시험판과 초안은 제공되지 않습니다. 예를 들어 IT 부서가 직접 업데이트를 배포하는 경우처럼
컴퓨터의 모든 설치가 스스로 확인하지 않게 하려면 환경 변수 `SIGNALLAB_NO_UPDATE_CHECK`를 아무
값으로나 설정하십시오. 그래도 [[ui:settings.updates.check]] 버튼을 누르면 확인합니다.
개발 빌드는 스스로 확인하지 않습니다.

앱은 동의한 경우에만 익명 사용 통계를 보냅니다. 첫 실행의 마지막 단계에서 [[ui:consent.yes]]와
[[ui:consent.no]]로 묻고, 답하기 전에는 아무것도 보내지 않습니다. 답은 [[ui:settings.title]]의
[[ui:settings.section.privacy]]에 있는 [[ui:settings.statistics.enabled.label]]로 바꿀 수 있습니다.
통계에 담기는 내용은
[Signal Lab이 외부로 보내는 것](../server/security.md#stats)에 있습니다.
`SIGNALLAB_NO_UPDATE_CHECK`도 이를 끕니다.

Windows에서는 설치 프로그램이 먼저 묻습니다. *설치* 위의 체크 상자는 해제하기 전까지 선택되어 있습니다. 그대로 두면 동의한 것이 되어 앱이 다시
묻지 않습니다. 해제하면 아무것도 보내지 않고 앱이 한 번 묻습니다. 이전에 앱에서 거절했다면 그 답은 유지됩니다.

### 서버 {#updates-server}

서버와 브라우저가 서버에서 받아 표시하는 페이지는 Docker 이미지와 함께 업데이트되며, 스스로
업데이트하지 않습니다. 설정의 [[ui:settings.section.updates]]에도 그렇게 표시됩니다. 업데이트 방법은
[서버](../server/index.md)를 참고하십시오.

## 제거하기 {#uninstall}

**Windows.** *설정 → 앱 → 설치된 앱*을 열고 Signal Lab을 찾아 *제거*를 선택하십시오. 설치
프로그램의 창이 열리고, `PATH`에서 `signallab.exe`를 빼며 모든 사용자용 사본의 방화벽 규칙을
포함해 설치한 모든 것을 제거합니다. 확인란(선택하지 않으면 꺼져 있음)을 선택하면 언어, 창 영역
크기, 마지막으로 보던 화면, 화면에 마지막으로 입력한 값 같은 앱 자체의 설정도 제거합니다.
사용자의 파일은 제거하지 않습니다. 나만 사용하는 사본에서는 앱의 알림이 추가한 방화벽 규칙이
남습니다. 이를 제거하려면 관리자 권한이 필요하기 때문입니다. 이 규칙들은 이제 없는 프로그램을
가리키며, *Windows 보안 → 방화벽 및 네트워크 보호 → 고급 설정 → 인바운드 규칙*에서 제거할 수
있습니다(*Signal Lab* 및 *Signal Lab (command line)*). 창 없이 하려면 다음과 같이 합니다.

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

모든 사용자용일 때 제거 프로그램은 `C:\Program Files\Signal Lab\uninstall.exe`이며, 관리자로
실행합니다.

`--remove-data`를 붙이면 설정도 제거합니다.

**Linux.** 설치할 때 사용한 패키지 관리자로 패키지를 제거하거나 AppImage 파일을 삭제하십시오.

어느 쪽도 **데이터 폴더**는 건드리지 않습니다. 실험, 신호 및 에뮬레이터 라이브러리, 실행
보고서, 내보낸 파일은 홈 폴더의 `Documents/SignalLab`에 남아 있습니다. 이것들을 없애려면 그
폴더를 직접 삭제하십시오.

## 데이터 저장 위치 {#data}

만든 모든 것은 Windows와 Linux 모두 홈 폴더의 `Documents/SignalLab`이라는 한 폴더에 일반
파일로 보관됩니다. 현재 실험, 신호 라이브러리, 에뮬레이터 라이브러리, 실행 보고서, 내보낸 파일,
인스펙터 캡처가 여기에 있습니다. 각 파일과 그 형식은 [파일과 폴더](../reference/files.md)에
설명되어 있습니다.

## 서버로 실행하기 {#server}

장비 옆의 랩 PC, Linux 장치, Docker에서 Signal Lab을 브라우저로 사용하려면
[서버](../server/index.md)를 참고하십시오. Docker가 있는 Linux 컴퓨터에서는 명령 하나로 설치하고
시작할 수 있습니다.
