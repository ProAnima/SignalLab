---
title: Installing and updating
description: Install the Signal Lab desktop app on Windows or Linux, check a download, keep it up to date and remove it again.
---

# Installing and updating

Signal Lab is released on GitHub: every release has the desktop app for Windows and
Linux, the `signallab` command line on its own, and a list of checksums. To run it on a
server and use it from a browser instead, see [The server](../server/index.md).

## What to download {#downloads}

Open the [latest release](https://github.com/ProAnima/SignalLab/releases/latest) and pick
the file for your system. `<version>` is the release's version, such as `[[version]]`.

| File | For |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 and 11, x64: the setup |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64: Debian, Ubuntu and their relatives |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64: Fedora, RHEL, openSUSE and their relatives |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, any distribution, without installing |
| `signallab-<version>-windows-x64.zip` | the command line alone, for Windows |
| `signallab-<version>-linux-x64.tar.gz` | the command line alone, for Linux |
| `SHA256SUMS.txt` | the SHA-256 checksum of every file above |

The `.sig` files and `latest.json` next to them are for the app's own updater; you do
not need them.

## Windows {#windows}

Signal Lab runs on Windows 10 and 11, x64. It uses the WebView2 runtime, which is part of
both (an up-to-date Windows 10 has it; the setup does not install it).

### Installing with the setup {#windows-setup}

1. Run `Signal-Lab-Setup-<version>.exe`.
2. If Windows SmartScreen says it protected your PC, choose **More info**, then
   **Run anyway** (see [SmartScreen](#smartscreen) below).
3. The setup opens in your Windows language when it is one of the app's 11, otherwise in
   English; the language button in its title bar switches it. A language you pick there
   becomes the app's language too, once: from then on it changes in the app's settings.
4. Choose the folder, `%LOCALAPPDATA%\Programs\Signal Lab` unless you change it, and
   whether you want a desktop shortcut, then **Install**. The setup installs Signal Lab
   for you alone and asks for no administrator rights.
5. When it is done, **Launch Signal Lab** (on unless you turn it off) starts it.

Running the setup of a newer version over an installed one updates it in place: the
setup says **Update**, keeps the folder, the settings and your data, and closes a running
Signal Lab first.

### What the setup adds {#windows-setup-adds}

Besides the app, the setup puts the **command line** in place: `signallab.exe` goes next
to the app and its folder onto your `PATH`, so `signallab` works in every terminal you
open afterwards. See [The command line](../automation/cli.md). The uninstaller takes it
off `PATH` again.

It adds **no firewall rule**: a setup without administrator rights cannot change the
firewall. Windows Defender Firewall lets other machines reach a program only when a rule
allows it, and asks the person at the screen the first time the program listens; a
*Cancel* there silently drops whatever other machines send. The app offers to add the
rules, with Windows' own administrator prompt, the first time something listens — see
[the firewall notice](interface.md#firewall-notice) — and `signallab firewall allow`
does the same from a terminal.

Traffic on this computer itself (`127.0.0.1`) is never filtered, so everything you do on
loopback works without any rule.

### Unattended installs {#windows-unattended}

The setup takes these switches on its command line:

| Switch | What it does |
| --- | --- |
| `/S` or `--silent` | Installs or updates without a window, asking nothing. It exits with `0` when it succeeded; a failure goes to the error output and to the log, `%TEMP%\signal-lab-setup.log`. |
| `--dir "C:\Tools\Signal Lab"` | Installs into this folder (an update keeps the folder it found). `/D=C:\Tools\Signal Lab`, last and not quoted, works too. |
| `--lang ru` | The setup's language, one of the app's language codes. |

For example, a silent install into another folder:

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

There is no MSI and no install for every user of a computer: a deployment tool runs the
setup with `/S` for each user, at sign-in for example. The setup installs no firewall
rule either way; whoever deploys Signal Lab can add rules for `signal-lab.exe` and
`signallab.exe` with Group Policy.

### Coming from Signal Lab 1.3 or earlier {#windows-older}

Signal Lab 1.3 and earlier had another setup, with a choice of who to install for, and an
MSI. The app's update, or running the new setup, takes over what it finds:

- **Installed just for you.** The copy is updated where it is,
  `%LOCALAPPDATA%\Signal Lab`, with its shortcuts, its `PATH` entry and its firewall rules.
- **Installed for everyone, or from the MSI.** A setup without administrator rights must
  not change `C:\Program Files\Signal Lab`, so it installs a copy for you beside it and
  the update starts that one. Remove the old copy under *Settings → Apps → Installed apps*
  (it asks for administrator rights): until then its folder is on the computer's `PATH`,
  which comes before yours, and `signallab` in a terminal is the old one.

### SmartScreen {#smartscreen}

The setup is not code-signed yet, so Windows SmartScreen does not know their
publisher and may stop the setup with a warning. Choose **More info**, check that the
file is the one you downloaded from the releases page, then choose **Run anyway**. To be
sure the file is unchanged, [check it against `SHA256SUMS.txt`](#checksums) first.

The app's own updates are signed and checked separately; see [Updates](#updates).

## Checking a download {#checksums}

`SHA256SUMS.txt` lists the SHA-256 checksum of every file of the release, one per line,
followed by the file's name. Download it next to the file and compare.

On Windows, in PowerShell:

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

The two hashes must be the same (`Get-FileHash` prints it in capitals; the case does not
matter).

On Linux, in the folder that holds both files:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

It prints `OK` after each file it found. Anything else means the download is not the
released file: download it again.

## Linux {#linux}

The Linux app is built for x86_64 (on Ubuntu 22.04) and needs WebKitGTK 4.1, the web
view it draws its window with. There is no build for Arm processors; on an Arm machine,
run the [server](../server/index.md) instead.

### The .deb package {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt` installs what the package needs along with it. The package also puts the command
line in `/usr/bin/signallab`.

### The .rpm package {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

On openSUSE, use `sudo zypper install` with the same file. Like the `.deb`, the package
puts the command line in `/usr/bin/signallab`.

### The AppImage {#linux-appimage}

The AppImage runs without installing:

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

It does not include the `signallab` command line; take it from the
[command-line archive](#cli-archives) if you need it.

### The firewall on Linux {#linux-firewall}

On Linux the app shows no firewall notice: `ufw` and `firewalld` work by port, not by
program. If one of them is on and other machines must reach a monitor, a listener, an
emulator or a relay, open its port there, for example:

```bash
sudo ufw allow 9000/udp
```

Loopback traffic is not affected.

## The command line on its own {#cli-archives}

The desktop installers bring `signallab` with them. For a machine without the app — a
build agent, a server, a lab PC — each release also has the command line on its own:

- `signallab-<version>-windows-x64.zip` holds `signallab.exe` and the license.
- `signallab-<version>-linux-x64.tar.gz` holds `signallab` and the license.

Unpack it into a folder on your `PATH`. On Linux:

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

The server's Docker image contains it too. How to use it: [The command line](../automation/cli.md).

## Updates {#updates}

### The desktop app {#updates-desktop}

The desktop app updates itself from published releases only, and only when you say so.

- **It looks once a day.** With [[ui:settings.updates.auto.label]] on (it is, by default) the app
  looks for a newer release soon after it starts when the last look was a day or more
  ago, and again whenever another day has passed while it runs. Turn it off in the
  settings, under [[ui:settings.section.updates]], to stop looking on its own.
- **You can look now.** Open the settings (the gear in the header, or
  <kbd>Ctrl</kbd>+<kbd>,</kbd>) and press [[ui:settings.updates.check]] under
  [[ui:settings.section.updates]].
- **What the check sends.** It asks the studio's update service (`hub.proanima.net`)
  which release this install should get, and goes to GitHub's latest release only when
  that service cannot be reached. The request carries the app's version, the system
  and processor type, and a random number made for this install, which lets a new
  release reach a share of installs first. Nothing that names you or this computer is
  sent.
- **When a release is found**, the console says so and the header shows an update
  button that opens the settings at [[ui:settings.section.updates]]. There,
  [[ui:update.whats_new]] shows the release notes.
- **Nothing installs until you click.** Press [[ui:update.install]] (when jobs are
  running, the button says it will stop them). Signal Lab saves everything still
  pending, stops every running job, downloads the update and checks its signature
  against the key built into the app — an update that is not signed by the release
  process is refused — then installs it and starts again as the new version.

On Windows the update runs the setup without a window: it keeps your folder, settings,
`PATH` and firewall rules, and starts the new version. On Linux it replaces the AppImage, or installs the new `.deb` or
`.rpm` package — for a package, the system asks for your password first.

Pre-releases and drafts are never offered. To keep every install of a machine from
looking on its own — when IT deploys updates itself, say — set the environment variable
`SIGNALLAB_NO_UPDATE_CHECK` to any value; [[ui:settings.updates.check]] still works when pressed.
Development builds never look on their own.

The app sends anonymous usage statistics only if you agree. The last step of the first
launch asks, with [[ui:consent.yes]] and [[ui:consent.no]], and nothing is sent before
you answer. Change your answer with [[ui:settings.statistics.enabled.label]] under
[[ui:settings.section.privacy]] in [[ui:settings.title]]; what the statistics carry is in
[What Signal Lab sends to the outside world](../server/security.md#stats).
`SIGNALLAB_NO_UPDATE_CHECK` turns them off too.

### A server {#updates-server}

A server, and the page a browser shows from it, updates with its Docker image, never on
its own: the settings say so under [[ui:settings.section.updates]]. How to update one:
[The server](../server/index.md).

## Uninstalling {#uninstall}

**Windows.** Open *Settings → Apps → Installed apps*, find Signal Lab and choose
*Uninstall*. The setup's window opens: it takes `signallab.exe` off `PATH` and removes
everything it installed. A box, off unless you tick it, removes the app's own settings as
well — the language, pane sizes, the screen you were on, the values last typed into the
screens — not your files. Firewall rules the app's notice added stay, because removing
them needs administrator rights; they name a program that is gone, and *Windows
Security → Firewall & network protection → Advanced settings → Inbound rules* removes
them (*Signal Lab* and *Signal Lab (command line)*). Without a window:

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

`--remove-data` removes the settings too.

**Linux.** Remove the package with the package manager you installed it with, or delete
the AppImage file.

Neither touches your **data folder**: experiments, the signal and emulator libraries, run
reports and exports stay in `Documents/SignalLab` in your home folder. Delete that folder
yourself if you want them gone.

## Where your data lives {#data}

Everything you make is kept as plain files in one folder, `Documents/SignalLab` in your
home folder, on Windows and Linux alike: the current experiment, the signal library, the
emulator library, run reports, exports and Inspector captures. Each file and its format
is described in [Files and folders](../reference/files.md).

## Running it as a server {#server}

To use Signal Lab from a browser — on a lab PC next to the gear, on a Linux box, in
Docker — see [The server](../server/index.md). On a Linux machine with Docker, one
command installs and starts it.
