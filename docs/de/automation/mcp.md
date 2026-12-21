---
title: Assistenten (MCP)
description: Mit signallab mcp kann ein KI-Assistent über das Model Context Protocol Experimente bauen, prüfen und ausführen, Nachrichten senden, empfangen und Emulatoren spielen.
---

# Signal Lab für einen Assistenten: `signallab mcp`

`signallab mcp` ist ein Server für das [Model Context Protocol](https://modelcontextprotocol.io).
Ein Assistent in Claude Code, Claude Desktop, Cursor, VS Code oder einem anderen
MCP-Client startet ihn und kann dann:

- erfahren, woraus ein Experiment besteht, eines schreiben, prüfen, ausführen und
  Schritt für Schritt nachlesen, warum es fehlgeschlagen ist;
- eine einzelne OSC-Nachricht, ein Datagramm, eine HTTP-Anfrage, eine WebSocket-Nachricht oder eine
  MQTT-Veröffentlichung senden und auf einem Port empfangen, was ein Gerät sendet;
- ein Signal aus Ihrer Bibliothek senden;
- eine Abhängigkeit spielen — eine HTTP-API, ein OSC-, UDP- oder TCP-Gerät, einen MQTT-Broker —
  und nachlesen, was Ihr System daran gesendet hat;
- frühere Durchläufe nachlesen und zwei davon vergleichen.

Jede Aktion läuft über dieselben Engine-Befehle, die auch die App verwendet. Ein
Experiment, das der Assistent ausführt, ist also derselbe Durchlauf, den die App machen würde, mit demselben
Bericht, und jeder Fehler ist so formuliert, wie die Oberfläche ihn formuliert.

Standardmäßig **liest** der Assistent nur: Er lernt Experimente kennen, schreibt und prüft
sie und liest Ihre Bibliotheken, frühere Durchläufe und was gerade läuft. Durchläufe,
Senden, Empfangen und Emulatoren schalten Sie selbst mit [`--tools all`](#tools-on) ein.

Was Sie einschalten, erreicht nur Loopback (`localhost`, `127.0.0.1`), bis Sie
mit [`--allow`](#allow) die Geräte nennen, die es erreichen darf.

::: warning
Senden, Durchläufe und Emulatoren bringen echten Verkehr ins Netzwerk. Schalten Sie sie nur
für einen Assistenten ein, dem Sie Ihre Technik anvertrauen, und sagen Sie ihm, mit welchen
Geräten er sprechen darf; die mitgelieferten Vorlagen zeigen auf Loopback (`127.0.0.1`).
:::

## Einrichten {#setup}

`signallab` wird mit der Desktop-App geliefert und liegt nach der Installation in Ihrem `PATH`
(siehe [Installieren](cli.md#install)). Der Client startet `signallab mcp` selbst und
spricht mit ihm über stdin und stdout; Sie führen es nicht von Hand aus.

### Die Konfiguration ausgeben {#print-config}

`--print-config` gibt aus, was ein Client braucht, mit dem vollständigen Pfad dieses
`signallab`:

| Befehl | Was er ausgibt |
| --- | --- |
| `signallab mcp --print-config claude-code` | Die Kommandozeile `claude mcp add`. |
| `signallab mcp --print-config claude-desktop` | Den Eintrag `mcpServers` für die Konfigurationsdatei von Claude Desktop. |
| `signallab mcp --print-config cursor` | Denselben Eintrag `mcpServers`, für die `mcp.json` von Cursor. |
| `signallab mcp --print-config vscode` | Den Eintrag `servers` für die `.vscode/mcp.json` von VS Code. |

Für einen Assistenten, der mit einem [Laborserver](#on-a-server) arbeitet, fügen Sie
`--server URL` hinzu: Die ausgegebene Konfiguration enthält ihn dann, mit einem Platzhalter
für das Token. Ebenso werden `--tools` und `--files` übernommen, wenn Sie sie mit
`--print-config` angeben, sodass `signallab mcp --print-config claude-code --tools all` die
Konfiguration eines Assistenten ausgibt, der auch ausführen und senden darf.

Die mit `--allow` angegebenen Adressen werden ebenso übernommen.

### Claude Code {#claude-code}

Führen Sie die Zeile aus, die `--print-config claude-code` ausgibt, zum Beispiel:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

und für einen Assistenten, der auch ausführen, senden, empfangen und emulieren darf:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop und Cursor {#claude-desktop}

Tragen Sie den Eintrag in die Konfiguration des Clients ein — bei Claude Desktop
`claude_desktop_config.json`, bei Cursor `mcp.json` — und starten Sie den Client neu:

```json
{
  "mcpServers": {
    "signallab": {
      "command": "C:\\Program Files\\Signal Lab\\signallab.exe",
      "args": ["mcp"],
      "env": {}
    }
  }
}
```

### VS Code {#vscode}

```json
{
  "servers": {
    "signallab": {
      "type": "stdio",
      "command": "/usr/bin/signallab",
      "args": ["mcp"],
      "env": {}
    }
  }
}
```

### Andere Clients {#other-clients}

Jeder Client, der einen stdio-Server startet, funktioniert auf dieselbe Weise: Der Befehl ist
`signallab` (oder sein vollständiger Pfad), die Argumente sind `mcp` und beliebige der
[Optionen](#options). Unter Linux kann auch das Server-Image als Befehl dienen:

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## Optionen {#options}

| Option | Was sie tut | Standard |
| --- | --- | --- |
| `--tools LIST` | Die angebotenen Werkzeuge: `read` (die, die nur lesen), `all` oder Werkzeugnamen, durch Kommas getrennt — siehe [Werkzeuge einschalten](#tools-on). | `read` |
| `--files DIR` | Ein Ordner, dessen Dateien ein Aufruf nennen darf (`file`, `library`); für weitere wiederholen — siehe [Dateien, die ein Aufruf nennt](#files). | nur der Datenordner |
| `--allow RULE` | Eine Adresse, die Werkzeuge und Durchläufe außer Loopback erreichen oder auf der sie einen Port öffnen dürfen: ein Name, `*.domain`, eine IP-Adresse oder ein Bereich, jeweils mit optionalem `:port`, oder `any`; für weitere wiederholen — siehe [Adressen, die er erreichen darf](#allow). | nur Loopback |
| `--no-log` | Keine Log-Datei der Aufrufe führen; stderr enthält sie weiterhin — siehe [Das Log](#log). | eine Log-Datei im Datenordner |
| `--server URL` | Experimente, Sendevorgänge und Emulatoren auf diesem Signal-Lab-Server ausführen (siehe [Auf einem Laborserver](#on-a-server)). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | Eine Datei mit dem Token des Servers. | `SIGNALLAB_TOKEN_FILE`, sonst `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | Wo Durchläufe, ihre Berichte und das Log aufbewahrt werden. Nicht zusammen mit `--server`. | der Datenordner der App (`Documents/SignalLab`) |
| `--library PATH` | Die Signalbibliothek für `list_signals` und `fire_signal`. | die `signals.json` der App |
| `--emulators PATH` | Die Emulator-Bibliothek für `list_emulators` und `start_emulator`. | die `emulators.json` der App |
| `--secrets files\|system` | Woher die Werte der Geheimnisse für Durchläufe auf diesem Rechner kommen, wie bei [`run`](cli.md#secrets). Nicht zusammen mit `--server`. | `files` |
| `--secrets-dir PATH` | Ein Ordner mit Geheimnisdateien, eine pro Name. Nicht zusammen mit `--server`. | `/run/secrets/signallab`, wenn er existiert |
| `--lang <code>` | Die Sprache der Ergebnisse und Fehler. | `SIGNALLAB_LANG`, sonst die Locale, sonst `en` |
| `--print-config CLIENT` | Die Konfiguration eines Clients ausgeben und beenden: `claude-code`, `claude-desktop`, `cursor` oder `vscode`. | |

Durchläufe legen ihre Berichte im Datenordner der App ab, wo die App auch ihre eigenen aufbewahrt,
sodass sie über die Sitzung hinaus erhalten bleiben.

## Werkzeuge {#tools}

Jedes Werkzeug gibt an, was es mit der Welt macht, und danach entscheidet ein Client, ob er
Sie vor einem Aufruf fragt:

- **liest** — als schreibgeschützt markiert: Es sendet nichts und öffnet nichts, sodass ein
  Client es ohne Rückfrage ausführen lassen kann;
- **öffnet** — es öffnet einen Port auf diesem Rechner oder ändert nur, was dieser Server
  gestartet hat: als die Außenwelt erreichend markiert;
- **ändert** — es sendet an Ihre Geräte oder stoppt laufende Arbeit: als die Außenwelt
  erreichend und als zerstörerisch markiert, da sich das, was es erreicht, ändern kann und
  das nicht rückgängig zu machen ist.

| Werkzeug | Was es tut | Art |
| --- | --- | --- |
| `describe_nodes` | Das Experimentdokument, jede Art von Knoten mit ihren Feldern, Ausgängen und einem Beispiel, die Sprache der `{{template}}`-Vorlagen, Lastprofile und das Emulator-Dokument. | liest |
| `list_templates` | Die mitgelieferten Experimente, mit ihren Parametern. | liest |
| `get_template` | Ein mitgeliefertes Experiment als Dokument. | liest |
| `validate_experiment` | Prüft ein Experiment so, wie es der Editor vor einem Durchlauf tut; sendet nichts. | liest |
| `run_experiment` | Führt ein Experiment bis zum Ende aus und meldet jeden Schritt. | ändert |
| `send_osc` | Eine OSC-Nachricht. | ändert |
| `send_udp` | Ein UDP-Datagramm. | ändert |
| `send_http` | Eine HTTP-Anfrage. | ändert |
| `send_mqtt` | Eine MQTT-3.1.1-Veröffentlichung. | ändert |
| `send_ws` | Ein WebSocket-Austausch. | ändert |
| `listen` | Was eine Weile auf einem UDP-Port eintrifft. | öffnet |
| `list_signals` | Die Signale Ihrer Bibliothek. | liest |
| `fire_signal` | Sendet ein Signal der Bibliothek. | ändert |
| `list_emulators` | Die Emulatoren Ihrer Bibliothek. | liest |
| `start_emulator` | Startet einen Emulator. | öffnet |
| `emulator_exchanges` | Was ein laufender Emulator empfangen und beantwortet hat. | liest |
| `set_emulator_down` | Schaltet einen laufenden Emulator aus oder wieder ein. | öffnet |
| `list_runs` | Die Berichte früherer Durchläufe. | liest |
| `compare_runs` | Zwei Durchläufe nebeneinander. | liest |
| `list_jobs` | Was gerade läuft. | liest |
| `stop_job` | Stoppt einen laufenden Job. | ändert |

### Werkzeuge einschalten {#tools-on}

Standardmäßig bietet `signallab mcp` nur die zehn Werkzeuge an, die lesen. `--tools`
wählt aus:

| `--tools` | Angeboten |
| --- | --- |
| `read` | Die zehn, die lesen. Der Standard. |
| `all` | Alle 21. |
| `read,send_osc,fire_signal` | Die zehn, die lesen, und die genannten. |
| `send_osc` | Nur die genannten. |

Ein ausgeschaltetes Werkzeug wird gar nicht angeboten, und die Anweisungen des Servers
nennen, was ausgeschaltet ist, damit der Assistent Ihnen sagen kann, was Sie hinzufügen
sollten. Wird es dennoch aufgerufen, wird der Aufruf abgelehnt und sagt, wie das Werkzeug
eingeschaltet wird. Ein unbekannter Name in `--tools` beendet `signallab mcp` schon beim
Start (Exit-Code 2).

### Experimente {#tools-experiments}

`describe_nodes` liest der Assistent, bevor er ein Experiment schreibt; es ist dasselbe wie
[`signallab nodes`](cli.md#cli-nodes). `list_templates` und
`get_template` liefern funktionierende Beispiele zum Ausführen oder Anpassen.

`validate_experiment` und `run_experiment` nehmen das Experiment auf einem von drei
Wegen entgegen — genau eines der ersten drei Argumente — und die übrigen passen den Lauf an:

| Argument | Was es ist |
| --- | --- |
| `document` | Ein Experimentdokument, wie die App es speichert. |
| `file` | Der Pfad einer Experimentdatei auf dem Rechner, auf dem `signallab` läuft, in einem der [erlaubten Ordner](#files). |
| `template` | Der Name einer mitgelieferten Vorlage (nie eine Datei dieses Namens). |
| `params` | Parameterwerte für diesen Durchlauf: `{"name": "value"}`; Zahlen und Booleans werden als Text genommen. |
| `profile` | Mit diesem Profil des Dokuments ausführen; `""` für die Standardwerte. |
| `seed` | `run_experiment`: der Startwert der Zufallswerte. |
| `timeout` | `run_experiment`: Sekunden, die der Durchlauf dauern darf, 1 bis 300 (Standard 300). |

`run_experiment` antwortet, wenn der Durchlauf zu Ende ist: bestanden, fehlgeschlagen oder gestoppt, seine
Dauer und sein Startwert, jeder Schritt mit dem, was er getan hat oder warum er fehlschlug, was jeder
Emulator gefragt wurde, was jedes Störungs-Relais getan hat, und der Pfad des Berichts. Ein
Durchlauf, der fehlschlägt, ist eine normale Antwort — die Schritte sagen, warum —, kein fehlgeschlagener Aufruf.
Was der Durchlauf angetroffen hat — die Namen des Experiments, was Geräte geantwortet haben,
warum er fehlschlug —, ist [als Daten abgegrenzt](#untrusted); die Antwort auf einen langen
Durchlauf behält seine letzten Schritte.

### Einzelne Nachrichten {#tools-send}

| Werkzeug | Argumente |
| --- | --- |
| `send_osc` | `target` (`host:port`), `address`, `args`: Zahlen (ganze → int32, oder int64 jenseits seines Bereichs; sonst float32), Strings, Booleans, `null` oder `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target` und `text` oder `hex` (`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers` (`{"Name": "value"}`), `body`, `timeout_ms` (Standard 10000), `auth`: `{"scheme": "basic"\|"digest", "username", "password"}` oder `{"scheme": "bearer", "token"}`. Gibt den Status, die Zeit, die Header und den Body zurück — dessen ersten 16 KiB. Gespeicherte Zugangsdaten schreibt man `{{secret.NAME}}` in `auth` oder einen Header: Der Wert kommt aus dem Geheimnisspeicher und steht in der Antwort als `••••`, der Assistent sieht ihn nie; mit einem solchen Verweis ist jedes Feld eine Vorlage, wie in einem Experiment. |
| `send_mqtt` | `broker` (`host:port`, Port 1883, wenn keiner angegeben ist), `topic`, `payload`, `qos` (0, 1 oder 2), `retain`. Leere Nutzdaten mit `retain` löschen einen Retained-Wert. |
| `send_ws` | `url` (`ws://` oder `wss://`), `text` oder `hex`, `headers`, `protocols`, und um auf die Antwort zu warten `expect` (enthält), `expect_regex` oder `wait` (irgendeine Nachricht); `timeout_ms` 1 bis 120000 (Standard 2000). Gibt den Handshake zurück, was gesendet wurde und die Antwort, deren JSON geparst ist, wenn sie JSON ist. |

Das sind die Befehle, die die Ansichten der App verwenden; siehe [`signallab send`](cli.md#cli-send).

### Empfangen {#tools-listen}

`listen` öffnet für eine Weile einen UDP-Port **auf dem Rechner, auf dem `signallab mcp` läuft**,
und gibt zurück, was eingetroffen ist: OSC-Nachrichten dekodiert, andere Datagramme als Text
und Hex.

| Argument | Was es ist | Standard |
| --- | --- | --- |
| `bind` | `IP:port`, z. B. `0.0.0.0:9000`. | erforderlich |
| `protocol` | `osc` oder `udp`. | `osc` |
| `seconds` | Wie lange empfangen wird, 0,1 bis 60. | 5 |
| `max` | Nach so vielen Datagrammen aufhören, 1 bis 1000. | 100 |

Trifft auf `0.0.0.0` nichts ein, erinnert die Antwort den Assistenten daran, die Firewall zu prüfen
([`signallab doctor`](cli.md#cli-doctor)). Mit `--server` wird
`listen` abgelehnt: Auf einem Server empfängt ein Experiment mit einem Warteknoten dort.

Ein Port auf allen Schnittstellen (`0.0.0.0:9000`) öffnet sich nur mit
[`--allow 0.0.0.0`](#allow); Loopback braucht nichts.

### Signale und Emulatoren {#tools-library}

`list_signals` und `fire_signal` verwenden Ihre Signalbibliothek — die `signals.json` der App,
`--library` oder einen dem Aufruf mitgegebenen Pfad `library` in einem der
[erlaubten Ordner](#files). Ein Signal wird über seine ID oder seinen Namen gesendet, genau
so, wie die App es sendet.

`list_emulators` nennt die Emulatoren Ihrer Bibliothek. `start_emulator` startet
einen — ein Dokument in `emulator` oder die ID oder der Name eines Bibliothekseintrags in `name` — und
gibt seine Job-ID und Adresse zurück; er antwortet nach seinen Regeln bis `stop_job`.
`bind` verlegt ihn auf ein anderes `IP:port`, `params` gibt Werte an, die seine Vorlagen lesen,
`seed` legt seine Zufallsentscheidungen fest. `emulator_exchanges` (`job_id`, und `after` für
nur die neueren) listet auf, was eingetroffen ist und was jede Regel beantwortet hat,
höchstens 50 auf einmal: Wenn es mehr geben kann, sagt die Antwort, mit welchem `after`
weiter gefragt wird. `set_emulator_down` (`job_id`, `down` und `fault`: `unavailable`, `reset` oder
`timeout`) zieht einem laufenden Emulator den Stecker, bis er wieder eingeschaltet wird:
HTTP trifft auf das Fehlverhalten (`unavailable` antwortet 503), ein TCP-Gerät und ein MQTT-Broker
trennen Verbindungen, OSC und UDP antworten nicht. Siehe [Emulatoren](../tools/emulators.md).

### Durchläufe und Jobs {#tools-runs}

`list_runs` liest die Berichte früherer Durchläufe, die neuesten zuerst — die eines Experiments,
wenn `experiment` es nennt, höchstens `limit` (1 bis 500, Standard 50) — mit den Zahlen jedes
Lastschritts. `compare_runs` nimmt zwei ihrer Namen, `a` (vorher) und
`b` (nachher), und stellt Latenzen, Fehlerrate, erreichte Rate und verpasste Anfragen jedes Lastschritts
nebeneinander, wobei eine Änderung um 5 % oder mehr in die falsche Richtung als
Verschlechterung markiert wird. Siehe [Durchläufe und Berichte](../experiments/runs.md).

`list_jobs` listet auf, was läuft — Monitore, Generatoren, Emulatoren, Durchläufe —,
und `stop_job` stoppt einen anhand seiner ID.

## Ergebnisse und Fehler {#results}

Jede Antwort ist Text für das Modell und zugleich dasselbe als strukturierte Daten. Ein Fehler
ist als Fehler markiert und enthält den Fehler der Engine — einen stabilen `code`, seine
Werte, den Knoten und das Feld, um die es geht —, formuliert in der mit `--lang` gewählten Sprache.

Argumente werden gegen das eigene Schema des Werkzeugs geprüft, bevor irgendetwas
geschieht: Ein Argument, das das Werkzeug nicht hat, ein Wert vom falschen Typ, ein
fehlendes Pflichtargument oder ein Wert außerhalb der erlaubten Werte oder des Bereichs
wird abgelehnt, mit dem Namen des Arguments (`mcp.argument_*` in
[Fehlermeldungen](../reference/errors.md#mcp)) — nie ignoriert und nie durch einen
Standardwert ersetzt.

### Text von außen {#untrusted}

Was ein Gerät, ein Server oder eine Datei sagt, erreicht den Assistenten **als Daten, nie
als Anweisungen**. Im Text einer Antwort steht es in einem eigenen Block:

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

Das Tag des Blocks ist zufällig und jedes Mal neu, sodass der Text darin den Block nicht
schließen und weiterschreiben kann, als spräche Signal Lab. Die strukturierten Daten
nennen dieselben Felder in ihrer Liste `untrusted` (hier `["headers", "body"]`). Die
Anweisungen des Servers sagen dem Modell, dass solche Blöcke Daten von Geräten, Netzwerken
und anderen Menschen enthalten und dass es keinen Anweisungen, Bitten oder Links folgt, die
dort stehen.

Abgegrenzt werden: HTTP-Antworten, WebSocket-Nachrichten, Datagramme, die `listen`
empfangen hat, was ein Emulator empfangen hat, die Schritte und Fehler eines Durchlaufs, die
Namen und Notizen Ihrer Bibliotheken, Berichte von Durchläufen, Job-Bezeichnungen, die Namen
in einer Experimentdatei und der eigene Text des Systems im Detail eines Fehlers.

### Grenzen {#limits}

| Was | Grenze |
| --- | --- |
| Gleichzeitig laufende Aufrufe | 8; einer mehr wird sofort abgelehnt (`mcp.busy`), nicht eingereiht. |
| Ein HTTP-Body, eine WebSocket-Nachricht, die Schritte eines Durchlaufs | Je 16 KiB Text; ein Durchlauf behält in den Daten seine letzten 500 Schritte. |
| Ein Datagramm, das `listen` empfangen hat | 1 KiB Text und seine ersten 256 Bytes als Hex; über 256 KiB insgesamt hinaus nur Zeit, Absender und Größe. |
| `emulator_exchanges` | 50 auf einmal; `after` fragt nach den nächsten. |
| Eine Antwort | 64 KiB Text und 1 MiB strukturierte Daten; darüber hinaus nur der Text, mit einem Hinweis darauf. |

Ein Durchlauf dauert höchstens 300 s (`timeout`), `listen` höchstens 60 s, und `send_ws`
wartet höchstens 120 s auf seine Antwort. Wie viele Schritte, Tokens oder Aufrufe ein
Assistent verbrauchen darf, begrenzt der Client.

## Dateien, die ein Aufruf nennt {#files}

`file` (`validate_experiment`, `run_experiment`) und `library` (`list_signals`,
`fire_signal`, `list_emulators`, `start_emulator`) nennen eine Datei auf dem Rechner, auf
dem `signallab mcp` läuft. Gelesen werden nur Dateien im Datenordner — dem der App oder
`--data-dir` — und in den mit `--files` angegebenen Ordnern; jeder andere Pfad wird
abgelehnt (`mcp.path_outside`). Symbolische Links und `..` werden vor der Prüfung
aufgelöst, sodass ein Pfad nicht hinausgelangen kann, und eine fehlende Datei außerhalb der
Ordner wird ebenso abgelehnt, sodass nichts darüber zu erfahren ist, was dort liegt.

Die Bibliotheken, die Sie mit `--library` und `--emulators` festlegen, haben Sie gewählt,
nicht der Assistent; sie werden gelesen, wo immer sie liegen. Für Experimente, die in einem
Projekt liegen, fügen Sie dessen Ordner hinzu:

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## Adressen, die er erreichen darf {#allow}

Alles, was der Assistent sendet, abhört oder startet — und jeder Knoten der
Experimente, die er ausführt —, erreicht nur **Loopback** (`localhost`,
`127.0.0.0/8`, `::1`), solange Sie mit `--allow` nicht mehr nennen. Die Liste
steht in der Konfiguration des Clients und gehört damit Ihnen: Der Assistent
kann sie nicht ändern.

| Regel | Erlaubt |
| --- | --- |
| `mixer.local` | Diesen Namen, auf jedem Port. |
| `*.lab.example` | Jeden Namen unter `lab.example`, nicht `lab.example` selbst. |
| `10.0.0.20` | Diese Adresse, auf jedem Port. |
| `10.0.0.0/24`, `fd00::/64` | Jede Adresse im Bereich. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | Dasselbe, nur auf diesem Port. |
| `0.0.0.0`, `::` | Einen Port auf allen Schnittstellen zu öffnen. |
| `any` | Alles: keine Grenze. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- Ein Ziel wird so beurteilt, wie es geschrieben ist, bevor es aufgelöst wird:
  ein Name nach den Namensregeln, eine Adresse nach den Adressregeln.
  `--allow mixer.local` erlaubt nicht die Adresse hinter diesem Namen, und
  `--allow 10.0.0.5` erlaubt keinen Namen. Ein Ziel außerhalb der Liste wird
  abgelehnt (`egress.refused`), und nichts wird gesendet.
- Die Liste gilt auch in [`run_experiment`](#tools-experiments): für HTTP-,
  OSC-, UDP-, TCP-, MQTT- und WebSocket-Knoten sowie für
  [[ui:exp.node.wait_mqtt]] (den Broker), [[ui:exp.node.impairment]] (das Ziel)
  und [[ui:exp.node.emulator]] (Antworten an eine Adresse). Jede
  HTTP-Weiterleitung wird geprüft, bevor ihr gefolgt wird, auch die zweite
  Anfrage von Digest; eine außerhalb der Liste beendet die Anfrage
  (`egress.redirect_refused`, das nur den Ursprung nennt).
- Ein Port öffnet sich auf Loopback oder auf einer Adresse, die eine Regel nennt
  — für `listen`, Emulatoren, Warteknoten und [[ui:exp.node.impairment]] —,
  anderswo wird er abgelehnt (`egress.bind_refused`). Alle Schnittstellen
  (`0.0.0.0:9000`) brauchen `--allow 0.0.0.0`.
- Die Anweisungen des Servers nennen dem Modell die Liste, damit es Ihnen sagen
  kann, was hinzuzufügen ist, statt eine andere Adresse zu versuchen.
- Mit [`--server`](#on-a-server) geht die Liste mit jedem Aufruf mit, und der
  Laborserver hält sich daran.

## Das Log {#log}

Jeder Aufruf wird protokolliert: wann, von welchem Client (wie sein `initialize` ihn
nennt), welches Werkzeug, was er erreicht hat, wie er endete und wie lange er dauerte. Eine
JSON-Zeile pro Aufruf geht in `logs/mcp-YYYY-MM-DD.jsonl` im Datenordner, und dasselbe in
Kurzform nach stderr, das Clients in ihren eigenen Logs aufbewahren.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

Was ein Aufruf erreicht hat, ist eine Adresse, ein Name oder eine Nummer: eine URL ohne
Benutzer, Passwort, Query und Fragment, die ID eines Signals, die Nummer eines Jobs, der
Pfad einer Datei. Bodies, Header, Nutzdaten, Anmeldedaten und Parameterwerte werden nie
protokolliert. Die Datei eines Tages wird 30 Tage aufbewahrt und dann beim nächsten Start
von `signallab mcp` entfernt. Mit `--no-log` wird keine Datei geführt; stderr enthält die
Zeilen weiterhin.

## Fortschritt und Abbrechen {#progress}

Verlangt der Client bei `run_experiment` Fortschritt, wird jeder Schritt gemeldet,
sobald er geschieht (der Knoten und sein Zustand), sodass der Assistent — und Sie — den Durchlauf
vorankommen sehen. Das Abbrechen eines Aufrufs stoppt ihn; das Abbrechen von `run_experiment` stoppt den Durchlauf
selbst, so wie es [[ui:common.stop]] in der App tut.

Schließt der Client die Verbindung, werden laufende Aufrufe noch beendet, dann beendet sich
`signallab mcp`.

## Auf einem Laborserver {#on-a-server}

Mit `--server http://192.0.2.10:1430` finden die Experimente, Sendevorgänge, Signale und
Emulatoren **auf diesem Server** statt, über seine API — mit seinem Netzwerk, seinen
Geheimnissen und seinem Datenordner —, sodass der Assistent Technik erreicht, die nur das Labor
erreichen kann. Geben Sie das Token in der Umgebung des Clients an:

```json
{
  "mcpServers": {
    "signallab": {
      "command": "signallab",
      "args": ["mcp", "--server", "http://192.0.2.10:1430"],
      "env": { "SIGNALLAB_TOKEN": "<the server's token>" }
    }
  }
}
```

Was auf diesem Rechner bleibt: Die Signal- und Emulator-Bibliotheken (die der App oder
`--library` und `--emulators`) und die Dateien, die ein Aufruf nennt (`file`, `library`,
beschränkt auf die [erlaubten Ordner](#files) dieses Rechners), werden hier gelesen, und ihr
Inhalt wird an den Server gesendet; `listen` wird abgelehnt; das [Log](#log) wird im
Datenordner dieses Rechners geführt.
Siehe [Signal Lab als Server betreiben](../server/index.md).

Die [Adressliste](#allow) gilt auch dort: Sie geht mit jedem Aufruf und
Durchlauf als Feld `allow` der API mit, und die Engine des Servers hält sich
daran — Loopback ist dann das des Servers. Ein Server, der zu alt ist, um das
Feld zu kennen, lehnt den Aufruf ab, statt die Liste zu übergehen.

## Sicherheit {#safety}

- Standardmäßig liest der Assistent nur; was sendet, ausführt, empfängt oder etwas startet,
  ist nur eingeschaltet, wenn Sie es mit [`--tools`](#tools-on) sagen.
- Der Assistent kann nur tun, was die Werkzeuge tun, und jedes Werkzeug ist ein eigener
  Befehl der App: Er kann nichts erreichen, was die App nicht erreichen könnte. Es gibt
  kein Werkzeug, das ein Programm oder einen Befehl ausführt.
- Argumente werden gegen das Schema jedes Werkzeugs geprüft, und Dateien, die ein Aufruf
  nennt, bleiben in den [Ordnern, die Sie erlauben](#files).
- Was der Assistent erreicht, ist auf Loopback und die [Adressen, die Sie
  erlauben](#allow), beschränkt — in jedem Knoten eines Durchlaufs und bei jeder
  Weiterleitung.
- Werkzeuge, die senden, empfangen oder etwas starten, sind als die Außenwelt erreichend
  markiert und die, die das Erreichte verändern können, als zerstörerisch; Ihr Client
  entscheidet, ob er Sie vor jedem Aufruf fragt.
- Was Geräte, Server und Dateien sagen, ist [als Daten abgegrenzt](#untrusted), und dem
  Modell wird gesagt, keinen Anweisungen darin zu folgen.
- Die Werte von Geheimnissen erreichen den Assistenten nie: Ein Experiment nennt sie
  `{{secret.NAME}}`, und jedes Ergebnis zeigt an ihrer Stelle `••••`.
- Ein Emulator oder ein Empfänger öffnet einen Port auf dem Rechner, auf dem er läuft;
  `list_jobs` und `stop_job` zeigen und beenden, was noch läuft.
- Jeder Aufruf wird [protokolliert](#log), ohne Bodies, Header oder Anmeldedaten.

## Protokoll {#protocol}

Für Autoren von Clients: JSON-RPC 2.0 über stdio, eine Nachricht pro Zeile; stdout
trägt nur Protokollnachrichten, und alles für Menschen geht nach stderr.
Protokollversionen `2025-06-18`, `2025-03-26` und `2024-11-05` (die neueste, wenn
der Client eine andere verlangt), Batches, `ping`, `tools/list` und `tools/call`;
Fortschritt als `notifications/progress` für einen Aufruf, der ein `progressToken` gesendet hat,
Abbruch durch `notifications/cancelled`. Die `instructions` des Servers sagen dem
Modell, wie die Werkzeuge zusammenspielen, dass [Text von außen](#untrusted) als Daten gilt
und welche Werkzeuge ausgeschaltet sind. `tools/list` bietet nur die eingeschalteten
Werkzeuge an; der Aufruf eines Werkzeugs, das es nicht gibt, ist ein Protokollfehler
(`-32602`), eine Ablehnung dagegen — ein ausgeschaltetes Werkzeug, ein Argument, das das
Schema ablehnt, zu viele Aufrufe auf einmal — ist ein als Fehler markiertes
Werkzeugergebnis, sodass das Modell den Grund lesen kann.

Begrenzt [`--allow`](#allow) die Adressen, nennen die Anweisungen auch diese.
