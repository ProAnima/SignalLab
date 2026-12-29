---
title: Das Fenster
description: Sich im Fenster von Signal Lab zurechtfinden — die Ansichten der Seitenleiste, die Kopfzeile, Konsole und Inspektor, die Signalpalette, Bereiche, Tooltips und Sprachen.
---

# Das Fenster

Das Fenster von Signal Lab besteht aus vier Teilen: Die **Seitenleiste** links listet die Ansichten auf, die
**Kopfzeile** oben enthält, was überall gilt, die gewählte **Ansicht** füllt
die Mitte, und der **untere Bereich** zeigt die Konsole, die laufenden Jobs und den
Inspektor. Die Desktop-App und die Seite eines Servers im Browser sehen gleich aus; die wenigen
Unterschiede stehen unter [Im Browser](#browser).

## Die Seitenleiste {#sidebar}

Jede Ansicht ist ein eigenes Werkzeug. Klicken Sie auf eine, um sie zu öffnen:

| Ansicht | Wofür sie da ist |
| --- | --- |
| [[ui:nav.experiment]] | Testabläufe auf einer Arbeitsfläche bauen, ausführen und jeden Durchlauf Schritt für Schritt lesen. [Experimente](../experiments/index.md) |
| [[ui:nav.signals]] | Die Signalbibliothek: benannte Nachrichten in Ordnern, zum Bearbeiten und erneuten Senden. [Signale](../tools/signals.md) |
| [[ui:nav.emulators]] | Nachgebildete HTTP-APIs, OSC-, UDP- und TCP-Geräte und MQTT-Broker, die nach Regeln antworten. [Emulatoren](../tools/emulators.md) |
| [[ui:nav.osc]] | OSC-Nachrichten senden, einen Port überwachen, eine Wellenform auf einen Endpunkt geben. [OSC](../protocols/osc.md) |
| [[ui:nav.mqtt]] | Mit einem Broker verbinden, jedes Topic sehen, das er hält, veröffentlichen und Retained-Werte löschen. [MQTT](../protocols/mqtt.md) |
| [[ui:nav.broadcast]] | An viele Hosts auf einmal senden — eine Liste, Broadcast, Multicast, ein Subnetz-Sweep — und mithören, wer antwortet. [Broadcast und Erkennung](../protocols/broadcast.md) |
| [[ui:nav.http]] | Eine Anfrage mit ihrer ganzen Antwort, dann ein Last-Burst gegen denselben Endpunkt. [HTTP](../protocols/http.md) |
| [[ui:nav.ws]] | Mit einem WebSocket-Dienst verbinden, Text oder Bytes senden, jede Nachricht lesen. [WebSocket](../protocols/websocket.md) |
| [[ui:nav.netsim]] | Ein Relais, das UDP- oder TCP-Verkehr zwischen einem Client und seinem Ziel verschlechtert. [Störung](../tools/impairment.md) |
| [[ui:nav.storm]] | Rohe UDP- oder TCP-Last gegen Ihre eigenen Server und Leitungen. [Sturm](../tools/storm.md) |
| [[ui:nav.scan]] | Welche TCP-Ports eines Hosts offen sind und was der Dienst als Erstes sagt. [Scanner](../tools/scanner.md) |

Die Seitenleiste erscheint zunächst schmal, mit dem Symbol und einem Kurznamen jeder Ansicht; fahren Sie mit der Maus über einen Eintrag,
um seinen vollen Namen zu sehen. Das **☰** links in der Kopfzeile ([[ui:app.expandNav]] /
[[ui:app.collapseNav]]) wechselt zwischen der schmalen Form und der vollständigen Liste, und Signal Lab
merkt sich Ihre Wahl.

Eine Zahl am Eintrag einer Ansicht zählt die Jobs, die von dort aus laufen, etwa einen Monitor oder einen
Emulator, sodass Sie sehen, was noch läuft, ohne die Ansicht zu öffnen. Am unteren Ende der
Seitenleiste öffnet die Version „Über“ in den Einstellungen, und die Zeile darunter zählt alle
laufenden Jobs.

Signal Lab öffnet sich in der Ansicht, die Sie zuletzt verwendet haben.

## Die Kopfzeile {#header}

Von links nach rechts:

| Element | Was es tut |
| --- | --- |
| **☰** | Zeigt die Seitenleiste schmal oder als vollständige Liste. |
| Der Host | [[ui:app.host]], dann Name und Netzwerkadresse des Computers, auf dem die Engine läuft: dieser Computer in der Desktop-App, der Server im Browser. Im Browser steht dort außerdem [[ui:app.server]] — fahren Sie mit der Maus darüber, um zu sehen, wo der Server seine Dateien ablegt —, und der Punkt daneben ändert sich, wenn die Seite ihre Verbindung verliert. |
| Die Update-Schaltfläche | Erscheint in der Desktop-App, wenn ein neueres Release gefunden wurde, und öffnet die Einstellungen bei [[ui:settings.section.updates]], um es zu installieren. Siehe [Updates](install.md#updates). |
| Das Buch | [[ui:app.docs]]: diese Dokumentation, auf der Seite der Ansicht, in der Sie gerade sind. <kbd>F1</kbd> tut dasselbe von überall. |
| **✉** | [[ui:feedback.title]]: eine Nachricht an die Entwickler. Siehe [An die Entwickler schreiben](#feedback). |
| Das Zahnrad | [[ui:settings.title]]: die Sprache, Updates, Datenschutz und mehr. Siehe [Einstellungen](#settings). <kbd>Ctrl</kbd>+<kbd>,</kbd> öffnet sie von überall. |
| **?** | [[ui:about.open]]: die Einstellungen bei [[ui:settings.section.about]]. Siehe [Über](#about). |
| Die Flagge | [[ui:settings.language.label]]: die Sprache der Oberfläche. Siehe [Sprachen](#languages). |
| [[ui:app.signOut]] | Im Browser, wenn der Server ein Zugriffstoken verlangt: beendet die Sitzung dieses Browsers. |
| [[ui:app.stopAll]] | Stoppt alle laufenden Jobs auf einmal: Monitore, Generatoren, Beacons, Emulatoren, Relais, Stürme, Scans, Durchläufe. Ist ausgegraut, solange nichts läuft. |

### Die Dokumentation {#docs}

Die Dokumentation ist in die App und in den Server eingebaut, daher ist sie ohne
Internetverbindung verfügbar, in der Sprache der Oberfläche. Die Desktop-App zeigt sie in einem eigenen
Fenster — drücken Sie die Schaltfläche erneut in einer anderen Ansicht, springt dieses Fenster zur Seite
dieser Ansicht — und öffnet Links, die die Dokumentation verlassen, in Ihrem Browser. Im
Browser öffnet sie sich in einem eigenen Tab. Auch „Über“ in den Einstellungen hat einen Link
[[ui:app.docs]], der [Was ist Signal Lab](index.md) öffnet.

### Einstellungen {#settings}

Die Einstellungen sind ein Fenster, in jedem Produkt von ProAnima dasselbe: Das Zahnrad in der
Kopfzeile oder <kbd>Ctrl</kbd>+<kbd>,</kbd> öffnet es. Seine Abschnitte stehen links in der
Reihenfolge des Studios, und eine Änderung gilt sofort; zu speichern gibt es nichts.

| Abschnitt | Was er enthält |
| --- | --- |
| [[ui:settings.section.general]] | [[ui:settings.language.label]] ([[ui:settings.language.system]] oder eine der Sprachen; die Flagge in der Kopfzeile ändert dieselbe Einstellung) und [[ui:tour.start]], das die Einstellungen schließt und [die Einführungstour](#tour) erneut startet. [[ui:settings.sound.signals.label]]: Endet ein Lauf, während Signal Lab nicht im Vordergrund ist, sagt ein kurzer Ton, ob er bestanden hat, und seine Markierung erscheint auf der Taskleistenschaltfläche. |
| [[ui:settings.section.hotkeys]] | Die Tasten, die überall wirken, und [[ui:prefs.allShortcuts]]: [Tastenkürzel](../reference/shortcuts.md). |
| [[ui:settings.section.updates]] | In der Desktop-App: die Version, [[ui:settings.updates.check]], ein gefundenes Release und seine Installation sowie [[ui:settings.updates.auto.label]]. Siehe [Updates](install.md#updates). Im Browser steht dort [[ui:update.server]]. [[ui:settings.updates.channel.label]]: [[ui:settings.updates.stable]] oder [[ui:settings.updates.beta]], wo das Studio eine Version zum frühen Ausprobieren anbietet; „Über“ nennt den Kanal neben der Version, wenn er nicht der stabile ist. |
| [[ui:settings.section.privacy]] | In der Desktop-App: [[ui:settings.statistics.enabled.label]]. Die Option ist aus, bis Sie dem Senden anonymer Nutzungsstatistiken zustimmen, am Ende des ersten Starts oder hier. Eine Änderung gilt sofort, und wenn Sie sie ausschalten, bekommt diese Installation eine neue Zufallszahl; siehe [Was Signal Lab nach außen sendet](../server/security.md#stats). Darunter steht [[ui:settings.install_id.label]]: diese Zahl mit einer Schaltfläche zum Kopieren. Damit findet das Studio die Daten dieser Installation, wenn Sie um ihre Löschung bitten. |
| [[ui:settings.section.advanced]] | [[ui:settings.data.reset]]: Die Sprache folgt wieder dem System, und nach Updates wird wieder von selbst gesucht. Ihre Signale, Experimente und Emulatoren sowie Ihre Antwort zu den Statistiken bleiben, wie sie sind. |
| [[ui:settings.section.about]] | Siehe [Über](#about). |

### Über {#about}

„Über“, der letzte Abschnitt der Einstellungen, zeigt die Kachel von Signal Lab, seinen Namen,
„by ProAnima“, die Version und den Build, aus dem sie stammt, sowie das Copyright. Seine Links
öffnen [[ui:about.site]] (die Seite des Produkts auf der Website des Studios),
[[ui:update.whats_new]] (die Versionshinweise dieser Version), [[ui:feedback.title]] (das Formular
unten), [[ui:about.licences]], [[ui:about.privacy]] (was Signal Lab irgendwohin sendet), [[ui:about.legal]] (die Bedingungen des Studios), den
Quellcode und diese Dokumentation. [[ui:about.copy]] legt die Version, den Build, das System
und die Sprache in die Zwischenablage, um sie in eine Nachricht einzufügen.

### An die Entwickler schreiben {#feedback}

Das **✉** in der Kopfzeile öffnet ein Formular, das direkt an die Entwickler geht:

| Feld | Was hineingehört |
| --- | --- |
| [[ui:feedback.message]] | Was passiert ist und was Sie stattdessen erwartet haben. Pflichtfeld; höchstens 20.000 Zeichen. |
| [[ui:feedback.email]] | Optional: wohin die Entwickler Ihnen antworten können. Nur sie sehen die Adresse. |
| [[ui:feedback.screenshots]] | Bis zu 6 Bilder (PNG, JPEG, WebP oder GIF), je 8 MB und zusammen 15 MB. Fügen Sie eines mit <kbd>Ctrl</kbd>+<kbd>V</kbd> ein, ziehen Sie Dateien auf das Fenster, oder drücken Sie [[ui:feedback.screenshot]]. |
| [[ui:feedback.logs]] | Die Zeilen der Konsole und [[ui:feedback.systemInfo]], jeweils als eigene Datei angehängt. [[ui:feedback.show]] zeigt genau, was gesendet wird; entfernen Sie einen der Haken, um den Teil wegzulassen. |

Die angehängten Logs lassen den Namen dieses Computers, seine Netzwerkadresse und die Namen in
den Pfaden Ihrer Ordner weg. <kbd>Ctrl</kbd>+<kbd>Enter</kbd> sendet das Formular; ist es abgeschickt,
erhalten Sie eine Referenznummer, die auch die Konsole festhält. Die Nachricht läuft über
den eigenen Dienst des Studios, der sie per E-Mail weiterleitet; die App enthält dafür kein Passwort.

Kann das Formular nicht gesendet werden, sagt es [[ui:feedback.failed]] und behält Ihren Text für einen neuen Versuch; daneben steht die Adresse des Studios mit [[ui:feedback.copyContact]], für den Fall, dass das Formular das Studio gar nicht erreicht.

## Der untere Bereich {#bottom-panel}

Der Bereich unter jeder Ansicht hat zwei Registerkarten, [[ui:console.title]] und
[[ui:dock.inspector]], und zwischen ihnen und den Schaltflächen des Bereichs die Leiste der laufenden
Jobs.

- Der **Pfeil** links ([[ui:console.collapse]] / [[ui:console.expand]]) klappt den
  Bereich bis auf seine Leiste ein oder wieder auf. Eingeklappt zeigt die Leiste weiterhin die neueste
  Zeile der Konsole; klicken Sie auf diese Zeile, um den Bereich zu öffnen.
- Ziehen Sie die Oberkante des Bereichs, um ihn höher oder niedriger zu machen (siehe [Bereiche anpassen](#panes)).
- Die Schaltfläche rechts ([[ui:dock.maximise]]) bringt ihn auf die Höhe des Fensters und wieder zurück
  ([[ui:dock.restore]]).

Ob der Bereich offen ist, welche Registerkarte er zeigt und wie hoch er ist, bleibt für das nächste
Mal erhalten.

### Die Konsole {#console}

Die Konsole sagt, was jedes Werkzeug getan hat und was schiefging, das Neueste zuletzt: eine gesendete Nachricht
und ihre Größe, ein gestarteter Monitor, Status und Dauer einer Antwort, ein beendeter Job und
warum er endete. Jede Zeile hat die Uhrzeit (auf die Millisekunde), ein Kürzel für das Werkzeug und die Meldung,
gefärbt nach ihrer Art — erledigt, Information, Warnung oder Fehler.

- Mit [[ui:console.autoscroll]] bleibt die neueste Zeile sichtbar, während Zeilen eintreffen; entfernen Sie den Haken, um
  zurückzulesen, während weitere hinzukommen.
- [[ui:common.clear]] leert sie.
- Sie behält die letzten 500 Zeilen.
- Ein Wechsel der Sprache schreibt die ganze Konsole in der neuen Sprache neu.

### Jobs {#jobs-strip}

Jeder laufende Job — ein Monitor, ein Generator, ein Beacon, eine Broker-Verbindung, ein Emulator,
ein Relais, ein Sturm, ein Scan, ein Durchlauf eines Experiments — hat in der Leiste ein Kärtchen mit seiner Nummer
und seiner Art und eine eigene Schaltfläche, um ihn zu stoppen. Läuft nichts, steht in der Leiste
[[ui:console.empty]]. Siehe [Jobs](concepts.md#jobs).

### Die Registerkarte Inspektor {#inspector-tab}

Die Registerkarte [[ui:dock.inspector]] zeigt jeden Frame, den die Werkzeuge senden und empfangen, solange
der Mitschnitt läuft, neben der Ansicht, in der Sie gerade arbeiten. Ihr Punkt leuchtet, solange
der Mitschnitt läuft, und eine Zahl zählt die mitgeschnittenen Frames. Der Bereich öffnet sich hoch genug
für die Liste des Inspektors und die Details eines Frames; ein Link auf einen Frame an anderer Stelle — in der
Zeitleiste eines Durchlaufs oder in der Liste eines Emulators — öffnet diese Registerkarte bei diesem Frame. Einmal geöffnet,
behält der Inspektor seine Liste und Auswahl, auch während der Bereich geschlossen ist. Wie Sie ihn verwenden:
[Inspektor](../tools/inspector.md).

## Ein Signal von überall senden {#palette}

Drücken Sie in jeder Ansicht <kbd>Ctrl</kbd>+<kbd>K</kbd>, um die Palette [[ui:sig.paletteTitle]] zu öffnen: Tippen Sie
ein paar Buchstaben aus dem Namen, Ordner oder Ziel eines Signals, wählen Sie mit <kbd>↑</kbd> und
<kbd>↓</kbd> und drücken Sie <kbd>Enter</kbd>, um es zu senden. Sie listet bis zu 12 Signale auf
einmal auf. <kbd>Esc</kbd>, ein Klick außerhalb oder erneut <kbd>Ctrl</kbd>+<kbd>K</kbd> schließt
sie. Die Konsole sagt, was wohin gesendet wurde. Siehe [Signale](../tools/signals.md).

## Bereiche anpassen {#panes}

Zwischen Bereichen, deren Größe Sie ändern können, sitzt ein schmaler Griff: an der Oberkante des unteren Bereichs
([[ui:layout.console]]) und in der Ansicht der Experimente am Rand der Eigenschaften
([[ui:layout.properties]]) und an der Oberkante der Zeitleiste des Durchlaufs ([[ui:layout.timeline]]).

- Ziehen Sie den Griff.
- Oder fokussieren Sie ihn mit <kbd>Tab</kbd> und verwenden Sie die Pfeiltasten: Jeder Druck verschiebt ihn um 16 Pixel,
  mit <kbd>Shift</kbd> viermal so weit; <kbd>Home</kbd> und <kbd>End</kbd> springen zur
  kleinsten und größten Größe.
- Ein Doppelklick darauf oder <kbd>Enter</kbd> gibt dem Bereich seine Standardgröße
  zurück.

Die Größen bleiben für das nächste Mal erhalten.

## Tooltips {#tooltips}

Ansichten zeigen Beschriftungen, Werte und Zustände und verlagern ihre Erklärungen in Tooltips: was
ein Feld erwartet, was `0` dort bedeutet, welche Taste dasselbe tut. Ein Tooltip erscheint, wenn
Sie den Mauszeiger etwa eine halbe Sekunde auf einem Element ruhen lassen, und sofort, wenn Sie es
mit der Tastatur erreichen; ein Feld zeigt den Tooltip seiner Beschriftung. <kbd>Esc</kbd>, Tippen,
ein Klick oder Scrollen blendet ihn aus. Screenreader lesen denselben Text vor.

Fehlermeldungen sagen, wo und was schiefging und warum; der Wortlaut des Systems selbst ist
unter [[ui:err.details]] eingeklappt.

## Ansichten behalten ihren Zustand {#state}

Eine Ansicht öffnet sich, wenn Sie sie zum ersten Mal aufrufen, und bleibt dann, wie sie ist, während Sie in
einer anderen arbeiten: was Sie eingegeben haben, die letzte Antwort, die Nachrichtenliste eines Monitors und der Job
dahinter, sogar die Scrollposition sind alle noch da, wenn Sie zurückkehren. Ein laufender Job
läuft weiter, gleich welche Ansicht Sie betrachten.

Manche Werte bleiben auch über Neustarts hinweg erhalten: die OSC-Nachricht, die Sie gesendet haben, die HTTP-Anfrage,
die WebSocket-Adresse, die Größen der Bereiche, die Ansicht, in der Sie waren.

## Der Firewall-Hinweis {#firewall-notice}

Die Windows Defender Firewall entscheidet Programm für Programm, ob andere Rechner es erreichen
dürfen. Sobald ein Programm zum ersten Mal auf einem Port empfängt, fragt Windows die Person am Bildschirm — und ein
*Abbrechen* dort oder ein Netzwerk, das Windows als öffentlich einstuft, verwirft stillschweigend alles, was andere
Rechner senden. Ein Monitor, der nichts anzeigt, ist das übliche Anzeichen.

Deshalb prüft Signal Lab in der Desktop-App unter Windows die Firewall einmal, sobald zum ersten Mal etwas auf Empfang geht — ein OSC-Monitor,
der Erkennungsempfänger, ein Störungs-Relais, ein Emulator oder ein Durchlauf eines Experiments.
Steht die Firewall im Weg, meldet das ein Hinweis unter
der Kopfzeile:

- [[ui:fw.allow]] fordert mit der Abfrage von Windows selbst Administratorrechte an und lässt dann
  andere Rechner Signal Lab in privaten und Domänennetzwerken erreichen.
- In einem Netzwerk, das Windows als öffentlich einstuft — oft das WLAN einer Spielstätte —, heißt die Schaltfläche stattdessen
  [[ui:fw.allowPublic]].
- [[ui:action.not_now]] blendet den Hinweis für diese Sitzung aus.

Das Zulassen ersetzt die eingehenden Firewall-Regeln von Signal Lab durch eine einzige Zulassungsregel. Verkehr
auf diesem Computer selbst (`127.0.0.1`) ist nie betroffen, daher können Sie den Hinweis ignorieren,
solange Sie über Loopback arbeiten. Für alle installiert, legt das Setup die Regeln selbst an;
nur für Sie kann es das nicht — siehe [Was das Setup hinzufügt](install.md#windows-setup-adds). `signallab doctor` meldet dasselbe
im Terminal, und `signallab firewall allow` behebt es dort — siehe
[Die Kommandozeile](../automation/cli.md). Unter Linux und im Browser gibt es keinen Hinweis: Die
Firewall eines Servers ist Sache seines Administrators.

## Im Browser {#browser}

Die Seite eines [Servers](../server/index.md) ist dieselbe Oberfläche, mit wenigen Unterschieden:

- Der Host in der Kopfzeile nennt den Server, mit [[ui:app.server]] daneben.
- Verlangt der Server ein Zugriffstoken, melden Sie sich einmal an, und [[ui:app.signOut]] in
  der Kopfzeile beendet die Sitzung.
- Verliert die Seite ihre Verbindung zum Server, zeigt eine Leiste
  [[ui:app.connectionLost]], bis sie wieder besteht; die Konsole vermerkt beides.
- Berichte der Durchläufe, Exporte und Mitschnitte des Inspektors lädt der Browser herunter, statt
  einen Pfad anzuzeigen.
- Die Einstellungen haben keinen Abschnitt Datenschutz, und [[ui:settings.section.updates]]
  sagt, dass der Server mit seinem Image aktualisiert wird.

Alles, was die Seite eines Servers tut, geschieht auf dem Server: Der Verkehr geht von ihm aus, Monitore
empfangen auf seinen Ports, Dateien landen in seinem Datenordner. Siehe
[Konzepte](concepts.md#desktop-and-server).

## Sprachen {#languages}

Die Flagge in der Kopfzeile zeigt die aktuelle Sprache und ihre zwei Buchstaben. Klicken Sie darauf, um
die Liste aller Sprachen zu öffnen, jede mit ihrer Flagge und ihrem eigenen Namen, und wählen Sie eine. In
der Liste bewegen <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd> und <kbd>End</kbd> die Auswahl, ein Buchstabe
springt zur nächsten Sprache, die mit ihm beginnt — im eigenen Namen oder auf Englisch, sodass
<kbd>g</kbd> Deutsch findet —, <kbd>Enter</kbd> wählt aus und <kbd>Esc</kbd> schließt die Liste.

Die Oberfläche wechselt sofort, ohne Neustart: jede Ansicht, jeder Tooltip und jeder Fehler, und
auch die früheren Zeilen der Konsole. Der erste Eintrag der Liste, [[ui:settings.language.system]],
ist von Anfang an gewählt: Signal Lab nimmt die erste der Sprachen Ihres Systems, die es kennt
(jedes Portugiesisch als brasilianisches, jedes Chinesisch als vereinfachtes), sonst Englisch, und
folgt dem System, wenn sich dessen Sprache ändert. Eine Sprache, die Sie wählen, bleibt erhalten;
im Browser für diesen Browser.

Arabisch stellt das ganze Fenster auf rechts nach links um. Was Daten sind, bleibt so von links nach rechts, wie es
geschrieben ist: Adressen, Hex-Dumps, Code und die Arbeitsfläche der Experimente.

## Die Einführungstour {#tour}

Beim ersten Start — als Desktop-App oder als Seite eines Servers im Browser — bietet Signal Lab eine
kurze Tour durch das Fenster in der Sprache der Oberfläche an. Das Fenster wird abgedunkelt, jeweils
ein Teil davon bleibt sichtbar, und eine Karte daneben sagt, wofür er da ist: die Ansichten der
Seitenleiste, [[ui:nav.experiment]], [[ui:nav.signals]] mit <kbd>Ctrl</kbd>+<kbd>K</kbd>,
[[ui:nav.emulators]], der untere Bereich, die laufenden Jobs und [[ui:app.stopAll]], die Sprache, die
Dokumentation und „Über Signal Lab“.

- [[ui:tour.start]] beginnt sie. [[ui:tour.skip]] auf jeder Karte beendet sie.
- [[ui:tour.next]] und [[ui:tour.back]] wechseln zwischen den Karten, ebenso
  <kbd>Enter</kbd>, <kbd>→</kbd> und <kbd>←</kbd> (im Arabischen wirken die Pfeile umgekehrt);
  <kbd>Esc</kbd> überspringt den Rest.
- Die letzte Karte bietet [[ui:onboarding.firstSteps]] an, die Seite, die Sie durch eine erste
  Sitzung führt; [[ui:tour.done]] schließt die Tour.
- Ein Teil des Fensters, der nicht angezeigt wird — etwa in einem sehr schmalen Fenster —, wird
  übergangen.

Solange die Tour offen ist, nimmt das Fenster dahinter weder Klicks noch Tasten an. Haben Sie sie
beendet oder übersprungen, kommt sie nicht von selbst wieder — im Browser für diesen Browser. Um sie
erneut zu sehen, öffnen Sie die Einstellungen (das Zahnrad in der Kopfzeile oder
<kbd>Ctrl</kbd>+<kbd>,</kbd>) und drücken Sie [[ui:tour.start]] unter
[[ui:settings.section.general]].

In der Desktop-App endet der erste Start mit einer weiteren Karte, ob die Tour beendet
oder übersprungen wurde: ob Signal Lab anonyme Nutzungsstatistiken senden darf. Sie sagt,
was gesendet würde und dass die Update-Prüfung davon getrennt ist, und bietet
[[ui:consent.yes]] und [[ui:consent.no]] nebeneinander an. Vor Ihrer Antwort wird nichts
gesendet, und die Karte lässt sich auf keine andere Weise schließen. Eine Installation, die
von einer früheren Version aktualisiert wurde, fragt ebenfalls einmal; hatten Sie die
Statistiken dort ausgeschaltet, bleibt diese Antwort erhalten und es wird nichts gefragt.

Unter Windows fragt zuerst das Setup, mit einem Häkchen über *Installieren*, das gesetzt
ist, bis Sie es entfernen. Bleibt es gesetzt, gilt das als Ihre Zustimmung, und die App
fragt nicht noch einmal. Entfernen Sie es, wird nichts gesendet, und die App fragt
einmal. Ein Nein, das Sie früher in der App gegeben haben, bleibt bestehen.
