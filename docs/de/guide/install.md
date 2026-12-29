---
title: Installieren und aktualisieren
description: Die Desktop-App von Signal Lab unter Windows oder Linux installieren, einen Download prüfen, die App aktuell halten und wieder entfernen.
---

# Installieren und aktualisieren

Signal Lab wird auf GitHub veröffentlicht: Jedes Release enthält die Desktop-App für Windows und
Linux, die Kommandozeile `signallab` einzeln und eine Liste von Prüfsummen. Um Signal Lab stattdessen auf einem
Server zu betreiben und im Browser zu nutzen, siehe [Der Server](../server/index.md).

## Was Sie herunterladen {#downloads}

Öffnen Sie das [neueste Release](https://github.com/ProAnima/SignalLab/releases/latest) und wählen Sie
die Datei für Ihr System. `<version>` ist die Version des Release, etwa `[[version]]`.

| Datei | Für |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 und 11, x64: das Setup |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64: Debian, Ubuntu und verwandte Distributionen |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64: Fedora, RHEL, openSUSE und verwandte Distributionen |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, jede Distribution, ohne Installation |
| `signallab-<version>-windows-x64.zip` | nur die Kommandozeile, für Windows |
| `signallab-<version>-linux-x64.tar.gz` | nur die Kommandozeile, für Linux |
| `SHA256SUMS.txt` | die SHA-256-Prüfsumme jeder obigen Datei |

Die `.sig`-Dateien und `latest.json` daneben sind für den eigenen Updater der App bestimmt; Sie
brauchen sie nicht.

## Windows {#windows}

Signal Lab läuft unter Windows 10 und 11, x64. Es verwendet die WebView2-Laufzeit, die zu
beiden gehört (ein aktuelles Windows 10 hat sie). Fehlt sie, sagt das Setup es und bietet an, sie
von Microsoft zu installieren, nachdem es deren Signatur geprüft hat.

### Mit dem Setup installieren {#windows-setup}

1. Führen Sie `Signal-Lab-Setup-<version>.exe` aus.
2. Meldet Windows SmartScreen, es habe Ihren PC geschützt, wählen Sie **Weitere Informationen** und dann
   **Trotzdem ausführen** (siehe [SmartScreen](#smartscreen) unten).
3. Das Setup öffnet sich in der Sprache von Windows, wenn sie eine der 11 Sprachen der App ist, sonst
   auf Englisch; die Sprachschaltfläche in seiner Titelleiste wechselt sie. Eine dort gewählte Sprache
   wird einmalig auch zur Sprache der App: Danach ändern Sie sie in den Einstellungen der App.
4. Wählen Sie, für wen installiert wird. **Nur für mich**, die Voreinstellung, installiert nach
   `%LOCALAPPDATA%\Programs\Signal Lab` und fordert keine Administratorrechte an. **Für alle auf
   diesem Computer** installiert nach `C:\Program Files\Signal Lab`; Windows fragt einmal nach
   Administratorrechten, wenn Sie **Installieren** drücken.
5. Ändern Sie den Ordner, wenn Sie einen anderen möchten, wählen Sie die Optionen — eine Verknüpfung auf
   dem Desktop, **Zu PATH hinzufügen** und, für alle, die Firewall-Regeln —, dann **Installieren**.
6. Ist es fertig, startet **Signal Lab starten** (eingeschaltet, sofern Sie es nicht abschalten) Signal Lab.

Wenn Sie das Setup einer neueren Version über eine installierte ausführen, wird diese an Ort und Stelle
aktualisiert: Das Setup zeigt **Aktualisieren**, behält den Ordner, für wen sie installiert ist, die
Einstellungen und Ihre Daten bei und schließt ein laufendes Signal Lab zuvor.

### Was das Setup hinzufügt {#windows-setup-adds}

Neben der App richtet das Setup die **Kommandozeile** ein: `signallab.exe` kommt neben die App, und mit
**Zu PATH hinzufügen** (eingeschaltet, sofern Sie es nicht abschalten) kommt ihr Ordner in den `PATH` —
Ihren, wenn nur für Sie installiert wird, den des Computers, wenn für alle —, sodass `signallab` in jedem
Terminal funktioniert, das Sie danach öffnen. Siehe [Die Kommandozeile](../automation/cli.md). Das
Deinstallationsprogramm nimmt genau diesen Ordner wieder aus dem `PATH`.

Die Windows Defender Firewall lässt andere Rechner ein Programm nur erreichen, wenn eine Regel es
erlaubt, und fragt die Person am Bildschirm, sobald das Programm zum ersten Mal auf einem Port empfängt;
ein *Abbrechen* dort verwirft stillschweigend alles, was andere Rechner senden.

- **Für alle auf diesem Computer** legt das Setup eine eingehende Regel für `signal-lab.exe` und eine für
  `signallab.exe` an, *Signal Lab* und *Signal Lab (command line)*, in privaten und Domänennetzwerken —
  öffentliche Netzwerke bleiben geschlossen. Das ist eine Option, eingeschaltet, sofern Sie sie nicht
  abschalten; das Deinstallationsprogramm entfernt die Regeln.
- **Nur für mich** legt es keine Regel an: Ein Setup ohne Administratorrechte kann die Firewall nicht
  ändern. Die App bietet an, die Regeln mit der Administratorabfrage von Windows anzulegen, sobald etwas
  zum ersten Mal auf einem Port empfängt — siehe [den Firewall-Hinweis](interface.md#firewall-notice) —,
  und `signallab firewall allow` tut dasselbe in einem Terminal.

Verkehr auf diesem Computer selbst (`127.0.0.1`) wird nie gefiltert, daher funktioniert alles, was Sie über
Loopback tun, ohne jede Regel.

### Unbeaufsichtigte Installation {#windows-unattended}

Das Setup nimmt diese Schalter auf seiner Kommandozeile an:

| Schalter | Wirkung |
| --- | --- |
| `/S` oder `--silent` | Installiert oder aktualisiert ohne Fenster, ohne Rückfragen. Ein Fehler geht in die Fehlerausgabe und in das Protokoll `%TEMP%\signal-lab-setup.log`. |
| `--scope user` oder `--scope machine` | Nur für die Person, die es ausführt (die Voreinstellung), oder für alle auf diesem Computer, was Administratorrechte braucht. Ein Update bleibt dort, wo die vorgefundene Kopie ist. |
| `--dir "C:\Tools\Signal Lab"` | Installiert in diesen Ordner (ein Update behält den Ordner, den es vorfindet). `/D=C:\Tools\Signal Lab`, als Letztes und ohne Anführungszeichen, funktioniert ebenfalls. |
| `--set desktop=off` | Schaltet eine Option ein oder aus: `desktop` (die Verknüpfung), `path` (`signallab` im `PATH`), `firewall` (die Regeln, für alle). Für mehrere wiederholen Sie ihn. |
| `--no-firewall` oder `/NOFIREWALL` | Keine Firewall-Regeln, dasselbe wie `--set firewall=off`. |
| `--lang ru` | Die Sprache des Setups, einer der Sprachcodes der App. |

Es endet mit einem dieser Codes:

| Code | Bedeutung |
| --- | --- |
| `0` | Installiert, aktualisiert oder entfernt. |
| `1` | Etwas ist fehlgeschlagen; das Protokoll sagt, was. |
| `2` | Die Kommandozeile ist falsch: ein unbekannter Schalter oder eine unbekannte Option, oder ein Umfang, den das Setup nicht anbietet. |
| `4` | Die WebView2-Laufzeit fehlt. Ein stilles Setup lädt nie etwas herunter: Installieren Sie zuerst die Laufzeit. |
| `5` | Administratorrechte wurden gebraucht und verweigert. |

Zum Beispiel eine stille Installation in einen anderen Ordner, nur für Sie:

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

Um Signal Lab auf viele Rechner zu verteilen, führen Sie dieselbe Datei auf jedem Computer für alle aus,
als Administrator oder aus einem Verteilungswerkzeug. Ein MSI gibt es nicht:

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### Umstieg von Signal Lab 1.3 oder älter {#windows-older}

Signal Lab 1.3 und älter hatte ein anderes Setup und ein MSI. Das Update der App oder das Ausführen des
neuen Setups übernimmt, was es vorfindet: Es entfernt die alte Kopie still mit deren eigenem
Deinstallationsprogramm, behält dabei Ihre Einstellungen und Daten bei und installiert die neue Version in
denselben Ordner für dieselben Personen:

- **Nur für Sie installiert.** Die Kopie wird dort aktualisiert, wo sie liegt,
  `%LOCALAPPDATA%\Signal Lab`, mit ihren Verknüpfungen und ihrem `PATH`-Eintrag.
- **Für alle oder aus dem MSI installiert.** Die Kopie wird in `C:\Program Files\Signal Lab`
  aktualisiert, weiterhin für alle: Windows fragt einmal nach Administratorrechten. Die
  Firewall-Regeln, die sie hatte, bleiben; eine Kopie aus dem MSI hatte keine und bekommt keine.

### SmartScreen {#smartscreen}

Das Setup ist noch nicht codesigniert, daher kennt Windows SmartScreen seinen
Herausgeber nicht und hält das Setup womöglich mit einer Warnung an. Wählen Sie **Weitere Informationen**, prüfen Sie, dass die
Datei die ist, die Sie von der Release-Seite heruntergeladen haben, und wählen Sie dann **Trotzdem ausführen**. Um
sicherzugehen, dass die Datei unverändert ist, [prüfen Sie sie vorher gegen `SHA256SUMS.txt`](#checksums).

Die eigenen Updates der App sind signiert und werden gesondert geprüft; siehe [Updates](#updates).

## Einen Download prüfen {#checksums}

`SHA256SUMS.txt` listet die SHA-256-Prüfsumme jeder Datei des Release auf, eine pro Zeile,
gefolgt vom Dateinamen. Laden Sie sie neben die Datei herunter und vergleichen Sie.

Unter Windows, in PowerShell:

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

Die beiden Hashes müssen gleich sein (`Get-FileHash` gibt ihn in Großbuchstaben aus; die Groß- und Kleinschreibung
spielt keine Rolle).

Unter Linux, in dem Ordner, der beide Dateien enthält:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

Es gibt nach jeder gefundenen Datei `OK` aus. Alles andere bedeutet, dass der Download nicht die
veröffentlichte Datei ist: Laden Sie sie erneut herunter.

## Linux {#linux}

Die Linux-App ist für x86_64 gebaut (unter Ubuntu 22.04) und braucht WebKitGTK 4.1, die Webansicht,
mit der sie ihr Fenster zeichnet. Für Arm-Prozessoren gibt es keinen Build; auf einem Arm-Rechner
betreiben Sie stattdessen den [Server](../server/index.md).

### Das .deb-Paket {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt` installiert mit, was das Paket braucht. Das Paket legt außerdem die Kommandozeile
unter `/usr/bin/signallab` ab.

### Das .rpm-Paket {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

Unter openSUSE verwenden Sie `sudo zypper install` mit derselben Datei. Wie das `.deb` legt das Paket
die Kommandozeile unter `/usr/bin/signallab` ab.

### Das AppImage {#linux-appimage}

Das AppImage läuft ohne Installation:

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

Es enthält die Kommandozeile `signallab` nicht; nehmen Sie sie bei Bedarf aus dem
[Archiv der Kommandozeile](#cli-archives).

### Die Firewall unter Linux {#linux-firewall}

Unter Linux zeigt die App keinen Firewall-Hinweis: `ufw` und `firewalld` arbeiten nach Port, nicht nach
Programm. Ist eine davon aktiv und müssen andere Rechner einen Monitor, einen Empfänger, einen
Emulator oder ein Relais erreichen, öffnen Sie dort dessen Port, zum Beispiel:

```bash
sudo ufw allow 9000/udp
```

Loopback-Verkehr ist davon nicht betroffen.

## Die Kommandozeile einzeln {#cli-archives}

Die Desktop-Installer bringen `signallab` mit. Für einen Rechner ohne die App — einen
Build-Agenten, einen Server, einen Labor-PC — enthält jedes Release die Kommandozeile auch einzeln:

- `signallab-<version>-windows-x64.zip` enthält `signallab.exe` und die Lizenz.
- `signallab-<version>-linux-x64.tar.gz` enthält `signallab` und die Lizenz.

Entpacken Sie es in einen Ordner in Ihrem `PATH`. Unter Linux:

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

Das Docker-Image des Servers enthält sie ebenfalls. Wie Sie sie verwenden: [Die Kommandozeile](../automation/cli.md).

## Updates {#updates}

### Die Desktop-App {#updates-desktop}

Die Desktop-App aktualisiert sich nur aus veröffentlichten Releases und nur, wenn Sie es veranlassen.

- **Sie sucht einmal täglich.** Ist [[ui:settings.updates.auto.label]] eingeschaltet (das ist die Voreinstellung), sucht die App
  kurz nach dem Start nach einem neueren Release, wenn die letzte Suche einen Tag oder länger
  zurückliegt, und erneut jedes Mal, wenn im laufenden Betrieb ein weiterer Tag vergangen ist. Schalten Sie es in den
  Einstellungen unter [[ui:settings.section.updates]] aus, damit sie nicht mehr von selbst sucht.
- **Sie können sofort suchen.** Öffnen Sie die Einstellungen (das Zahnrad in der Kopfzeile oder
  <kbd>Ctrl</kbd>+<kbd>,</kbd>) und drücken Sie unter [[ui:settings.section.updates]] auf
  [[ui:settings.updates.check]].
- **Was die Prüfung sendet.** Sie fragt beim Update-Dienst des Studios (`hub.proanima.net`) an,
  welches Release diese Installation erhalten soll, und wendet sich nur dann an das neueste Release auf GitHub, wenn
  dieser Dienst nicht erreichbar ist. Die Anfrage übermittelt die Version der App, das System
  und den Prozessortyp sowie eine für diese Installation erzeugte Zufallszahl, mit der ein neues
  Release zunächst einen Teil der Installationen erreichen kann. Nichts, was Sie oder diesen Computer benennt, wird
  gesendet.
- **Wird ein Release gefunden**, meldet die Konsole es, und die Kopfzeile zeigt eine Update-Schaltfläche,
  die die Einstellungen bei [[ui:settings.section.updates]] öffnet. Dort zeigt [[ui:update.whats_new]] die Versionshinweise.
- **Nichts wird installiert, bevor Sie klicken.** Drücken Sie [[ui:update.install]] (laufen gerade
  Jobs, sagt die Schaltfläche, dass sie sie stoppt). Signal Lab speichert alles, was noch
  aussteht, stoppt jeden laufenden Job, lädt das Update herunter und prüft seine Signatur
  gegen den in die App eingebauten Schlüssel — ein Update, das nicht vom Release-Prozess signiert ist,
  wird abgelehnt —, installiert es dann und startet als neue Version neu.

Unter Windows führt das Update das Setup ohne Fenster aus: Es behält Ihren Ordner, die Einstellungen,
den `PATH` und die Firewall-Regeln bei und startet die neue Version. Unter Linux ersetzt es das AppImage oder installiert das neue `.deb`- oder
`.rpm`-Paket — bei einem Paket fragt das System zuerst nach Ihrem Passwort.

Vorabversionen und Entwürfe werden nie angeboten. Damit keine Installation eines Rechners
von selbst sucht — etwa wenn die IT Updates selbst verteilt —, setzen Sie die Umgebungsvariable
`SIGNALLAB_NO_UPDATE_CHECK` auf einen beliebigen Wert; die Schaltfläche [[ui:settings.updates.check]] funktioniert weiterhin.
Entwicklungs-Builds suchen nie von selbst.

Anonyme Nutzungsstatistiken sendet die App nur, wenn Sie zustimmen. Der letzte Schritt
des ersten Starts fragt danach, mit [[ui:consent.yes]] und [[ui:consent.no]], und vor Ihrer
Antwort wird nichts gesendet. Ändern können Sie Ihre Antwort mit
[[ui:settings.statistics.enabled.label]] unter [[ui:settings.section.privacy]] in
[[ui:settings.title]]; was sie
enthalten, steht unter [Was Signal Lab nach außen sendet](../server/security.md#stats).
`SIGNALLAB_NO_UPDATE_CHECK` schaltet auch sie ab.

Unter Windows fragt zuerst das Setup, mit einem Häkchen über *Installieren*, das gesetzt
ist, bis Sie es entfernen. Bleibt es gesetzt, gilt das als Ihre Zustimmung, und die App
fragt nicht noch einmal. Entfernen Sie es, wird nichts gesendet, und die App fragt
einmal. Ein Nein, das Sie früher in der App gegeben haben, bleibt bestehen.

### Ein Server {#updates-server}

Ein Server und die Seite, die ein Browser von ihm anzeigt, werden mit seinem Docker-Image aktualisiert, nie von
selbst: Die Einstellungen weisen unter [[ui:settings.section.updates]] darauf hin. Wie Sie einen
Server aktualisieren: [Der Server](../server/index.md).

## Deinstallieren {#uninstall}

**Windows.** Öffnen Sie *Einstellungen → Apps → Installierte Apps*, suchen Sie Signal Lab und wählen Sie
*Deinstallieren*. Das Fenster des Setups öffnet sich: Es nimmt `signallab.exe` aus dem `PATH` und
entfernt alles, was es installiert hat, die Firewall-Regeln einer Kopie für alle eingeschlossen. Ein
Kästchen, das aus ist, solange Sie es nicht ankreuzen, entfernt auch die eigenen Einstellungen der App —
die Sprache, die Größen der Bereiche, die Ansicht, in der Sie zuletzt waren, die zuletzt in die Ansichten
eingegebenen Werte —, nicht Ihre Dateien. Bei einer Kopie nur für Sie bleiben Firewall-Regeln, die der
Hinweis der App angelegt hat, weil ihr Entfernen Administratorrechte braucht; sie nennen ein Programm,
das es nicht mehr gibt, und *Windows-Sicherheit → Firewall- & Netzwerkschutz → Erweiterte Einstellungen →
Eingehende Regeln* entfernt sie (*Signal Lab* und *Signal Lab (command line)*). Ohne Fenster:

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

Für alle ist das Deinstallationsprogramm `C:\Program Files\Signal Lab\uninstall.exe`, als Administrator
ausgeführt.

`--remove-data` entfernt auch die Einstellungen.

**Linux.** Entfernen Sie das Paket mit dem Paketmanager, mit dem Sie es installiert haben, oder löschen Sie
die AppImage-Datei.

Keines von beiden rührt Ihren **Datenordner** an: Experimente, die Signal- und die Emulator-Bibliothek, Berichte
der Durchläufe und Exporte bleiben in `Documents/SignalLab` in Ihrem Benutzerordner. Löschen Sie diesen Ordner
selbst, wenn Sie sie loswerden möchten.

## Wo Ihre Daten liegen {#data}

Alles, was Sie erstellen, wird als einfache Dateien in einem Ordner aufbewahrt, `Documents/SignalLab` in Ihrem
Benutzerordner, unter Windows wie unter Linux: das aktuelle Experiment, die Signalbibliothek, die
Emulator-Bibliothek, Berichte der Durchläufe, Exporte und Mitschnitte des Inspektors. Jede Datei und ihr Format
sind unter [Dateien und Ordner](../reference/files.md) beschrieben.

## Als Server betreiben {#server}

Um Signal Lab aus einem Browser zu nutzen — auf einem Labor-PC neben der Technik, auf einem Linux-Rechner, in
Docker —, siehe [Der Server](../server/index.md). Auf einem Linux-Rechner mit Docker installiert und startet ein
einziger Befehl ihn.
