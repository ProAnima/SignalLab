---
title: API-Sicherheitsprüfungen
description: Eine API, die Sie testen dürfen, gegen das prüfen, was sie tun soll — Zugriff nach Rolle, was eine Antwort preisgibt, Rate-Limits, Server-Side Request Forgery und Sicherheits-Header — mit Experimentknoten und drei Startvorlagen.
---

# API-Sicherheitsprüfungen

Ein Experiment kann die Sicherheit einer API prüfen wie alles andere: die Anfragen
senden, dann beurteilen, was zurückkam. Signal Lab sucht nicht nach Schwachstellen —
es ist kein Scanner. Sie sagen, was die API für wen tun soll, und ein Durchlauf
beweist jedes Mal, dass sie es tut, im Editor, auf der Kommandozeile oder in der CI.

::: warning
Prüfen Sie nur APIs, die Ihnen gehören oder die Sie testen dürfen. Die Startvorlagen
zeigen auf Loopback; ändern Sie ihre Parameter auf Ihre eigene Testumgebung, nie auf
den Host eines anderen.
:::

## Was jede Prüfung findet {#map}

| Zu finden | Verwenden | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| Ein Nutzer, der an die Objekte eines anderen Nutzers kommt, oder eine Funktion, die für eine andere Rolle gedacht ist | [[ui:exp.templateAccess]], mit einer Matrix ausgeführt | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| Eine Antwort mit Feldern, die sie nicht tragen soll, oder die Felder zurückgibt, die der Client nicht setzen darf | [[ui:exp.node.assert_schema]] mit `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| Keine Grenze dafür, wie schnell ein Client aufrufen darf | [[ui:exp.templateRateLimit]] — eine Last, dann eine Prüfung auf 429 und `Retry-After` | API4 Unrestricted Resource Consumption |
| Der Server ruft eine URL ab, die man ihm gegeben hat | [[ui:exp.templateSsrf]] — ein Warten, das nichts hören darf | API7 Server Side Request Forgery |
| Fehlendes HSTS, nosniff oder CSP, CORS, das jedem Origin mit Anmeldedaten traut, Cookies ohne ihre Flags | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

Öffnen Sie die Vorlagen unter [[ui:exp.templates]] oder führen Sie sie mit Namen aus:
`signallab run ssrf-canary`.

## Zugriff nach Rolle {#access}

[[ui:exp.templateAccess]] sendet dieselbe Anfrage dreimal gleichzeitig — als
Administrator, als gewöhnlicher Nutzer und ohne Anmeldedaten — und vergleicht jeden
Status mit dem, was die Rolle bekommen sollte. Die Tokens sind Geheimnisse,
`{{secret.ADMIN_TOKEN}}` und `{{secret.USER_TOKEN}}`, sie erscheinen also nie in einem
Schritt, einem Bericht oder im Inspector ([Daten und Vorlagen](data.md#secrets)).

| Parameter | Was | Standard |
| --- | --- | --- |
| `api` | Die Basis-URL der API | `http://127.0.0.1:8080` |
| `path` | Der Pfad der Anfrage | `/users/1/orders` |
| `admin`, `user`, `guest` | Der Status, den jede Rolle bekommen soll | `200`, `200`, `401` |

Ein Durchlauf prüft einen Pfad. Eine Matrix prüft viele: eine Zeile pro Objekt oder
Funktion, mit dem Status, den jede Rolle bekommen soll. Das Objekt eines anderen
Nutzers sollte dem Nutzer verweigert werden (Objektebene); die Funktion eines
Administrators sollte jedem anderen verweigert werden (Funktionsebene).

```json
[
  { "path": "/users/1/orders", "admin": 200, "user": 200, "guest": 401 },
  { "path": "/users/2/orders", "admin": 200, "user": 403, "guest": 401 },
  { "path": "/admin/users",    "admin": 200, "user": 403, "guest": 401 }
]
```

```bash
SIGNALLAB_SECRET_ADMIN_TOKEN=… SIGNALLAB_SECRET_USER_TOKEN=… \
  signallab run access-matrix --param api=http://127.0.0.1:8080 \
  --matrix-file roles.json --junit junit.xml
```

Jede Zeile ist ein eigener Durchlauf, in der Zusammenfassung und im JUnit-Bericht
nach ihren Werten benannt. Siehe [Eine Matrix von Durchläufen](../automation/cli.md#matrix).

## Was eine Antwort preisgibt {#schema}

Ein [[ui:exp.node.assert_schema]]-Knoten nach einer [[ui:exp.node.http]]-Anfrage
prüft das JSON der Antwort gegen ein Schema dessen, was die API zurückgeben soll.
Schreiben Sie die Felder auf, die sie zurückgeben darf, und
`"additionalProperties": false` an jedes Objekt:

```json
{
  "type": "object",
  "required": ["id", "name"],
  "additionalProperties": false,
  "properties": {
    "id": { "type": "integer" },
    "name": { "type": "string" },
    "owner": { "type": "object", "additionalProperties": false, "properties": { "id": { "type": "integer" } } }
  }
}
```

Eine Antwort mit `password_hash` oder `is_admin` scheitert, und die Urteile nennen
jedes Feld mit seinem JSON-Pointer: `/password_hash`, `/owner/email`. Um nach Mass
Assignment zu suchen, senden Sie ein Feld, das der Client nicht setzen darf —
`"is_admin": true` im Body einer Anfrage — und prüfen Sie, dass die Antwort es nicht
übernimmt. Siehe [JSON-Schema](nodes.md#node-assert_schema).

## Rate-Limits {#rate-limit}

[[ui:exp.templateRateLimit]] sendet einen Burst unter [Last](load.md) — eine Sekunde
lang 20 Anfragen pro Sekunde, 4 gleichzeitig — gegen eine emulierte API, die fünf
erlaubt, mit dem Schwellenwert `error_rate > 0`: Der Burst muss auf Ablehnungen
treffen. Eine weitere Anfrage muss dann 429 bekommen, mit einem `Retry-After` von
mindestens einer Sekunde.

Zeigen Sie `api` auf Ihren eigenen Dienst und entfernen Sie den Emulator, um das
echte Limit zu prüfen; erhöhen Sie Rate und Dauer, bis das Limit greifen müsste. Die
Schwellenwerte einer Last entscheiden, ob der Schritt besteht; siehe
[Lasttests](load.md#thresholds).

## Server-Side Request Forgery {#canary}

[[ui:exp.templateSsrf]] bittet eine API, eine URL abzurufen — `POST {{api}}/fetch` mit
`{"url": "{{canary}}/latest/meta-data/"}` —, wobei die URL ein emulierter interner
Dienst auf Loopback ist, der für die Metadaten einer Cloud steht. Ein
[[ui:exp.node.wait_http]] auf derselben Adresse erwartet keine Anfrage: Ruft die API
die URL je ab, fängt das Warten die Anfrage, und der Durchlauf scheitert und nennt
Methode, Pfad und Absender.

| Parameter | Was | Standard |
| --- | --- | --- |
| `api` | Die API, die eine URL annimmt | `http://127.0.0.1:8080` |
| `canary` | Die Adresse, auf der das Warten und der Emulator lauschen | `http://127.0.0.1:18199` |

Ändern Sie die Anfrage auf die, in der Ihre API eine URL annimmt — ein Avatar zum
Herunterladen, ein Webhook zum Aufrufen, ein Dokument zum Importieren. Derselbe
Canary fängt auch einen eingeschleusten Callback: Geben Sie dem zu prüfenden System
die Adresse des Canary überall dort, wo es nie anrufen sollte. Siehe
[Ein Canary](nodes.md#canary).

## Sicherheits-Header {#headers}

Ein [[ui:exp.node.assert_security]]-Knoten nach einer Anfrage beurteilt HSTS,
nosniff, CSP, CORS und Cookie-Flags, jede Regel mit einem eigenen Urteil. Um CORS zu
prüfen, setzen Sie einen fremden Origin auf die Anfrage davor:

1. Fügen Sie am [[ui:exp.node.http]]-Knoten den Header `Origin` mit
   `https://attacker.example` hinzu.
2. Fügen Sie danach [[ui:exp.node.assert_security]] hinzu.
3. Führen Sie aus. Eine API, die diesen Origin mit
   `Access-Control-Allow-Origin: https://attacker.example` und
   `Access-Control-Allow-Credentials: true` beantwortet, scheitert an der Regel.

Eine Regel, die nicht zutrifft — HSTS über einfaches http, CORS ohne `Origin`,
Cookies, wenn keine gesetzt werden —, ist nicht anwendbar und lässt den Schritt nicht
scheitern. Siehe [Sicherheits-Header](nodes.md#node-assert_security).

## Ergebnisse {#results}

Jede Prüfung ist ein Schritt wie jeder andere: Sie besteht oder lässt den Durchlauf
scheitern, die Zeitleiste zeigt sie, und der Bericht des Durchlaufs behält sie. Eine
Schema- oder Sicherheitsprüfung behält außerdem ihre Urteile — Regel, Zustand, Grund
und die gelesenen Werte — auf ihrem Schritt, im Bericht und im JSON von
`signallab run --json`; die Kommandozeile und der JUnit-Bericht listen eine Zeile pro
Urteil, ebenso die Antwort von [`run_experiment`](../automation/mcp.md#tools-experiments) an einen Assistenten. Wählen Sie nach einem Durchlauf den Knoten, um sie unter
[[ui:exp.verdicts]] zu sehen.
