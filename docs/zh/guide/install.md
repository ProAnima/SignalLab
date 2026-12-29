---
title: 安装与更新
description: 在 Windows 或 Linux 上安装 Signal Lab 桌面应用，校验下载的文件，保持更新，以及将其卸载。
---

# 安装与更新

Signal Lab 在 GitHub 上发布：每个发布版本都包含 Windows 和 Linux 版桌面应用、单独的 `signallab` 命令行，以及一份校验和列表。如果想在服务器上运行它、通过浏览器使用，请参见[服务器](../server/index.md)。

## 下载哪个文件 {#downloads}

打开[最新发布版本](https://github.com/ProAnima/SignalLab/releases/latest)，选择适合您系统的文件。`<version>` 是该发布版本的版本号，例如 `[[version]]`。

| 文件 | 适用于 |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 和 11，x64：安装程序 |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64：Debian、Ubuntu 及其衍生发行版 |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64：Fedora、RHEL、openSUSE 及其衍生发行版 |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64，任何发行版，无需安装 |
| `signallab-<version>-windows-x64.zip` | 单独的命令行，适用于 Windows |
| `signallab-<version>-linux-x64.tar.gz` | 单独的命令行，适用于 Linux |
| `SHA256SUMS.txt` | 以上每个文件的 SHA-256 校验和 |

旁边的 `.sig` 文件和 `latest.json` 供应用自身的更新程序使用，您不需要它们。

## Windows {#windows}

Signal Lab 运行于 Windows 10 和 11（x64）。它使用 WebView2 运行时，这两个系统都已自带（保持更新的 Windows 10 已带有它）。如果缺少它，安装程序会说明，并提出从 Microsoft 安装它，安装前会先验证其签名。

### 使用安装程序安装 {#windows-setup}

1. 运行 `Signal-Lab-Setup-<version>.exe`。
2. 如果 Windows SmartScreen 提示已保护您的电脑，请选择**更多信息**，然后选择**仍要运行**（参见下文的 [SmartScreen](#smartscreen)）。
3. 如果您的 Windows 语言是应用的 11 种语言之一，安装程序就以该语言打开，否则以英语打开；其标题栏中的语言按钮可以切换语言。在那里选择的语言也会成为应用的语言，但仅此一次：此后要在应用的设置中更改。
4. 选择为谁安装。**仅限我**是默认选项，安装到 `%LOCALAPPDATA%\Programs\Signal Lab`，不会要求管理员权限。**这台电脑上的所有人**安装到 `C:\Program Files\Signal Lab`；在您按下**安装**时，Windows 会请求一次管理员权限。
5. 如果想用其他文件夹，请更改文件夹，选择选项——桌面快捷方式、**添加到 PATH**，以及为所有人安装时的防火墙规则——然后选择**安装**。
6. 完成后，**启动 Signal Lab**（默认开启，除非您将其关闭）会启动应用。

在已安装的版本上运行新版本的安装程序，会就地更新：安装程序会显示**更新**，保留文件夹、安装对象、设置和您的数据，并先关闭正在运行的 Signal Lab。

### 安装程序额外添加的内容 {#windows-setup-adds}

除了应用本身，安装程序还会添加**命令行**：`signallab.exe` 放在应用旁边；选中**添加到 PATH**（默认开启，除非您将其关闭）时，其文件夹会加入 `PATH`——仅为您安装时是您的 `PATH`，为所有人安装时是计算机的 `PATH`——因此此后打开的每个终端中都能使用 `signallab`。参见[命令行](../automation/cli.md)。卸载程序会把正是这个文件夹再从 `PATH` 中移除。

Windows Defender 防火墙只有在有规则允许时，才让其他机器访问某个程序；程序第一次监听时，它会询问屏幕前的人，而在那里点击“取消”，其他机器发来的任何内容都会被悄无声息地丢弃。

- **这台电脑上的所有人**：安装程序会为 `signal-lab.exe` 和 `signallab.exe` 各添加一条入站规则，即 *Signal Lab* 和 *Signal Lab (command line)*，适用于专用网络和域网络——公用网络保持关闭。这是一个选项，默认开启，除非您将其关闭；卸载程序会删除这些规则。
- **仅限我**：安装程序不添加规则，因为没有管理员权限的安装程序无法更改防火墙。应用会在第一次有功能开始监听时，通过 Windows 自己的管理员提示提出添加这些规则——参见[防火墙提示](interface.md#firewall-notice)——`signallab firewall allow` 也可在终端中完成同样的操作。

本机自身的流量（`127.0.0.1`）从不被过滤，因此在环回地址上进行的一切操作无需任何规则即可工作。

### 无人值守安装 {#windows-unattended}

安装程序在命令行上接受以下开关：

| 开关 | 作用 |
| --- | --- |
| `/S` 或 `--silent` | 不显示窗口地安装或更新，不询问任何问题。失败信息会写入错误输出和日志 `%TEMP%\signal-lab-setup.log`。 |
| `--scope user` 或 `--scope machine` | 仅为运行它的人安装（默认），或为这台计算机上的所有人安装，后者需要管理员权限。更新时保持在它找到的副本所在的位置。 |
| `--dir "C:\Tools\Signal Lab"` | 安装到此文件夹（更新时保留它找到的文件夹）。`/D=C:\Tools\Signal Lab`（放在最后，且不加引号）同样可用。 |
| `--set desktop=off` | 开启或关闭一个选项：`desktop`（快捷方式）、`path`（把 `signallab` 加入 `PATH`）、`firewall`（防火墙规则，为所有人安装时）。要设置多个选项，请重复此开关。 |
| `--no-firewall` 或 `/NOFIREWALL` | 不添加防火墙规则，等同于 `--set firewall=off`。 |
| `--lang ru` | 安装程序的语言，取应用的语言代码之一。 |

它以下列代码之一退出：

| 代码 | 含义 |
| --- | --- |
| `0` | 已安装、已更新或已删除。 |
| `1` | 出现了失败；日志中写明了原因。 |
| `2` | 命令行有误：未知的开关或选项，或安装程序不提供的安装范围。 |
| `4` | 缺少 WebView2 运行时。静默安装从不下载任何内容：请先安装该运行时。 |
| `5` | 需要管理员权限，但被拒绝。 |

例如，仅为您静默安装到另一个文件夹：

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

要把 Signal Lab 部署到大量计算机上，请在每台计算机上为所有人运行同一个文件，以管理员身份运行或通过部署工具运行。没有 MSI：

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### 从 Signal Lab 1.3 或更早版本升级 {#windows-older}

Signal Lab 1.3 及更早版本使用另一种安装程序，另外还有一个 MSI。应用的更新或运行新的安装程序时，会接管它找到的安装：用旧副本自己的卸载程序静默删除旧副本，保留您的设置和数据，并把新版本安装到同一文件夹、为同样的人安装：

- **仅为自己安装的。** 该副本就地更新，仍在 `%LOCALAPPDATA%\Signal Lab`，连同其快捷方式和 `PATH` 条目。
- **为所有人安装的，或通过 MSI 安装的。** 该副本在 `C:\Program Files\Signal Lab` 中更新，仍为所有人安装：Windows 会请求一次管理员权限。原有的防火墙规则会保留；通过 MSI 安装的副本原本没有规则，也不会被添加规则。

### SmartScreen {#smartscreen}

安装程序目前尚未进行代码签名，因此 Windows SmartScreen 不认识其发布者，可能会用警告阻止安装程序运行。请选择**更多信息**，确认该文件就是您从发布页面下载的文件，然后选择**仍要运行**。要确保文件未被改动，请先[用 `SHA256SUMS.txt` 校验它](#checksums)。

应用自身的更新经过签名，并会单独校验；参见[更新](#updates)。

## 校验下载的文件 {#checksums}

`SHA256SUMS.txt` 列出发布版本中每个文件的 SHA-256 校验和，每行一个，后面跟着文件名。把它下载到文件旁边，然后进行比较。

在 Windows 上，使用 PowerShell：

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

两个哈希值必须相同（`Get-FileHash` 以大写字母输出；大小写无关紧要）。

在 Linux 上，在同时存放这两个文件的文件夹中：

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

它会在找到的每个文件后输出 `OK`。任何其他输出都表示下载的文件不是发布的文件：请重新下载。

## Linux {#linux}

Linux 版应用为 x86_64 构建（在 Ubuntu 22.04 上），需要 WebKitGTK 4.1，即用来绘制其窗口的 Web 视图。没有面向 Arm 处理器的版本；在 Arm 机器上，请改为运行[服务器](../server/index.md)。

### .deb 软件包 {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt` 会一并安装该软件包所需的依赖。该软件包还会把命令行放在 `/usr/bin/signallab`。

### .rpm 软件包 {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

在 openSUSE 上，对同一个文件使用 `sudo zypper install`。与 `.deb` 一样，该软件包会把命令行放在 `/usr/bin/signallab`。

### AppImage {#linux-appimage}

AppImage 无需安装即可运行：

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

它不包含 `signallab` 命令行；如有需要，请从[命令行压缩包](#cli-archives)中获取。

### Linux 上的防火墙 {#linux-firewall}

在 Linux 上，应用不会显示防火墙提示：`ufw` 和 `firewalld` 按端口而不是按程序工作。如果其中之一已开启，而其他机器需要访问监视器、监听器、模拟器或中继，请在其中开放相应的端口，例如：

```bash
sudo ufw allow 9000/udp
```

环回流量不受影响。

## 单独的命令行 {#cli-archives}

桌面安装程序自带 `signallab`。对于没有安装应用的机器——构建代理、服务器、实验室电脑——每个发布版本还单独提供命令行：

- `signallab-<version>-windows-x64.zip` 包含 `signallab.exe` 和许可证。
- `signallab-<version>-linux-x64.tar.gz` 包含 `signallab` 和许可证。

将其解压到 `PATH` 中的某个文件夹。在 Linux 上：

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

服务器的 Docker 镜像中也包含它。用法见[命令行](../automation/cli.md)。

## 更新 {#updates}

### 桌面应用 {#updates-desktop}

桌面应用只从已发布的版本自行更新，并且只在您同意时更新。

- **每天自动检查**。[[ui:settings.updates.auto.label]] 开启时（默认开启），如果上次检查已是一天或更久以前，应用会在启动后不久查找新版本；运行期间每过一天也会再次检查。在设置的 [[ui:settings.section.updates]] 中将其关闭，即可停止自动检查。
- **可以立即检查**。打开设置（顶栏中的齿轮图标，或 <kbd>Ctrl</kbd>+<kbd>,</kbd>），然后在 [[ui:settings.section.updates]] 下按 [[ui:settings.updates.check]]。
- **检查时发送什么**。它会询问工作室的更新服务（`hub.proanima.net`）此安装应获取哪个版本，只有在无法连接该服务时才转向 GitHub 上的最新发布版本。请求中包含应用的版本、系统和处理器类型，以及为此安装生成的一个随机数，借助它，新版本可以先推送给一部分安装。不会发送任何能识别您或这台电脑的信息。
- **找到新版本时**，控制台会给出提示，顶栏会显示一个更新按钮，点击可打开设置中的 [[ui:settings.section.updates]]。在那里，[[ui:update.whats_new]] 显示发布说明。
- **在您点击之前，不会安装任何内容**。按 [[ui:update.install]]（有任务正在运行时，按钮会注明将停止它们）。Signal Lab 会保存所有尚未保存的内容，停止每个正在运行的任务，下载更新，并用应用内置的密钥校验其签名——未经发布流程签名的更新会被拒绝——然后安装它，并以新版本重新启动。

在 Windows 上，更新会以不显示窗口的方式运行安装程序：它保留您的文件夹、设置、`PATH` 和防火墙规则，并启动新版本。在 Linux 上，它会替换 AppImage，或安装新的 `.deb` 或 `.rpm` 软件包；对于软件包，系统会先要求您输入密码。

预发布版本和草稿永远不会被推送。若要让一台机器上的每个安装都不自动检查——例如由 IT 自行部署更新时——请将环境变量 `SIGNALLAB_NO_UPDATE_CHECK` 设为任意值；按下 [[ui:settings.updates.check]] 时仍会检查。开发版本从不自动检查。

只有在您同意时，应用才会发送匿名使用统计。首次启动的最后一步会询问您，提供 [[ui:consent.yes]] 和 [[ui:consent.no]] 两个按钮，在您回答之前不会发送任何内容。要更改您的回答，请使用 [[ui:settings.title]] 中 [[ui:settings.section.privacy]] 部分的 [[ui:settings.statistics.enabled.label]]；统计包含的内容见 [Signal Lab 向外界发送什么](../server/security.md#stats)。`SIGNALLAB_NO_UPDATE_CHECK` 同样会将其关闭。

在 Windows 上，安装程序会先询问：*安装* 按钮上方的复选框默认勾选，直到您取消。保持勾选即表示同意，应用不再询问；取消勾选则不会发送任何内容，应用会询问一次。您之前在应用中给出的拒绝会保留。

### 服务器 {#updates-server}

服务器以及浏览器从它打开的页面都随其 Docker 镜像更新，从不自行更新：设置的 [[ui:settings.section.updates]] 中会注明这一点。如何更新服务器：参见[服务器](../server/index.md)。

## 卸载 {#uninstall}

**Windows**。打开“设置 → 应用 → 已安装的应用”，找到 Signal Lab，然后选择“卸载”。安装程序的窗口随即打开：它会把 `signallab.exe` 从 `PATH` 中移除，并删除它安装的所有内容，包括为所有人安装的副本的防火墙规则。一个复选框（默认不勾选）勾选后可同时删除应用自身的设置——语言、窗格大小、您所在的界面、最后在各界面中输入的值——而不是您的文件。在仅为您安装的副本中，应用的提示所添加的防火墙规则会保留下来，因为删除它们需要管理员权限；它们指向一个已不存在的程序，可在“Windows 安全中心 → 防火墙和网络保护 → 高级设置 → 入站规则”中删除（*Signal Lab* 和 *Signal Lab (command line)*）。不显示窗口：

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

为所有人安装时，卸载程序是 `C:\Program Files\Signal Lab\uninstall.exe`，需以管理员身份运行。

`--remove-data` 会同时删除设置。

**Linux**。用安装时所用的软件包管理器移除软件包，或删除 AppImage 文件。

两者都不会动您的**数据文件夹**：实验、信号库和模拟器库、运行报告和导出文件都保留在主文件夹下的 `Documents/SignalLab` 中。如果不再需要，请自行删除该文件夹。

## 数据存放位置 {#data}

您创建的一切都以普通文件的形式保存在一个文件夹中，即主文件夹下的 `Documents/SignalLab`，Windows 和 Linux 都一样：当前实验、信号库、模拟器库、运行报告、导出文件和检查器捕获。每个文件及其格式见[文件与文件夹](../reference/files.md)。

## 作为服务器运行 {#server}

要通过浏览器使用 Signal Lab——在设备旁的实验室电脑上、在 Linux 主机上、在 Docker 中——请参见[服务器](../server/index.md)。在装有 Docker 的 Linux 机器上，一条命令即可完成安装并启动。
