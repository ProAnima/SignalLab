---
title: Server security
description: Who can use a Signal Lab server and how it keeps others out — tokens, sessions, host and origin checks, secrets — and what Signal Lab sends to the outside world.
---

# Server security

A Signal Lab server sends real traffic from the machine it runs on: OSC, UDP,
HTTP, MQTT, storms, scans, broadcasts. Whoever can use it can do all of that
from that machine, so the server is closed by default and opens only with a
token.

::: warning
Treat the access token like a password to the machine's network. Anyone who
has it can send traffic from the server to anything the server reaches.
:::

## At a glance {#summary}

- **No token, this machine only.** Without a token the server listens on
  loopback and answers only to loopback host names. On any other address it
  refuses to start.
- **A token for everyone else.** Browsers sign in once and get a session
  cookie; scripts send the token with every request.
- **Only its own pages.** Requests that change something, and the event
  WebSocket, must come from the server's own origin; commands take JSON only.
- **Only its own names.** A host name the server does not answer to is refused,
  which stops DNS rebinding.
- **Secrets stay inside.** Read-only, from the environment or files, never
  returned, masked wherever they would show.
- **Nothing beyond its job.** It never changes the host's firewall, serves no
  file outside its data folder, and needs no privileges.

## Without a token: this machine only {#loopback}

Started without a token, the server listens on `127.0.0.1:1430` and needs no
sign-in: it is a tool for the person at this machine. To keep a web page in
any browser on this machine from reaching it through a name that resolves to
`127.0.0.1` (DNS rebinding), it answers only requests whose `Host` is a
loopback name — `localhost`, a name ending in `.localhost`, a loopback address
written as one (`127.x.x.x`, `[::1]`) — or a name you allow with
`--allowed-host`. A DNS name that only starts like an address
(`127.0.0.1.example.com`) is not one: anyone can point it at `127.0.0.1`. A
request with two `Host` headers, or one that is not a `host[:port]`, is refused
too.

Asked to listen on any other address without a token, it does not start: it
says why and exits with code `2`.

## The token {#token}

A token has at least 24 characters, without spaces or line breaks.
`signal-lab-server token` prints a random one of 64 hexadecimal characters, and
`--generate-token` (on in the image) makes one on the first start, keeps it in
the data folder readable by the server's own user only, and prints it once. See
[The access token](index.md#token) for every way to give one.

Comparing a token takes the same time wherever it differs, and a wrong token
costs a one-second wait and a warning in the log — guessing is slow and leaves
a trace.

## Browsers: sessions {#sessions}

A browser that is not signed in is sent to the sign-in page. The page speaks the
browser's language; the list at its foot, or `?lang=` with a language's code in
its address, chooses another. Its token is exchanged once for a session, held in
a cookie that is:

- `HttpOnly` — no script in a page can read it;
- `SameSite=Strict` — no other site's page can make the browser send it;
- valid for 7 days;
- `Secure` with `--secure-cookie`, so it travels over HTTPS only (set it behind
  an HTTPS proxy).

Sessions live in the server's memory: a restart signs everyone out, and
[[ui:app.signOut]] ends one at once. At most 1024 sessions are kept; the oldest
goes first.

## Scripts: the bearer token {#bearer}

A script, `signallab --server` and CI send the token with every request:

```http
Authorization: Bearer <token>
```

Every endpoint needs the token or a session, except `GET /api/health` (whether
the server answers, its version, whether it asks for a token) and the sign-in
page with its own files (`/login/…`: its styles, fonts and the mark). A request to the API without one gets `401` with the error `auth.required`;
a page gets the sign-in page.

## Host names {#hosts}

| Server started | Host names it answers to |
| --- | --- |
| without a token | loopback names, and the names in `--allowed-host` |
| with a token, without `--allowed-host` | any name |
| with a token and `--allowed-host` | loopback names, and the names in `--allowed-host` |

`--allowed-host` (`SIGNALLAB_ALLOWED_HOSTS`) takes names separated by commas,
compared without the port and ignoring case:

```bash
signal-lab-server --listen 0.0.0.0:1430 --token-file token.txt --allowed-host lab-pc.example.com,192.0.2.10
```

Any other `Host` gets `403` with the error `auth.host`. Set it on a server that
is reachable under known names, so a page on another site cannot reach it
through a name of its own.

## Origin and content type {#origin}

- Every request that changes something (anything but `GET` and `HEAD`), and the
  WebSocket of events, must carry no `Origin`, or the server's own — the same
  host and port as its `Host`. A page on another site, or one that sends
  `Origin: null`, gets `403` with `auth.origin`. Scripts and `curl` send no
  `Origin` and are not affected.
- Commands take `Content-Type: application/json` only (`415` with
  `command.json_required` otherwise), so a form on another site cannot send one.
- The server answers no cross-origin (CORS) requests.

## Response headers {#headers}

Every response carries:

| Header | Value |
| --- | --- |
| `Content-Security-Policy` | `default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'` |
| `X-Content-Type-Options` | `nosniff` |
| `X-Frame-Options` | `DENY` |
| `Referrer-Policy` | `same-origin` |
| `Cache-Control` | `no-store` for the API and the sign-in page; a day for the sign-in page's own files |

The interface loads nothing but what the server serves, talks to nothing but
the server, and cannot be framed by another page.

The desktop app's window has the same policy, with one addition: it may also call its
own engine (`connect-src ipc: http://ipc.localhost`).

## Files and sizes {#files}

- A download (`GET /api/files?path=…`) is served only from inside the data
  folder, at most 256 MiB; anything else is `404`. The path is judged by its
  name before anything is opened: a path with `..`, another drive, a share on
  another machine (`\\host\share`), a device or a named pipe is refused
  without being touched.
- A request body is at most 24 MiB.

## Slow and idle clients {#connections}

- A client must send a request's head within 30 seconds; one that sends half of
  it and stops is disconnected, and so is a connection idle that long.
- At most 1024 connections are served at once; more are closed as they arrive.
- When the server stops, requests under way get 5 seconds to finish (a waited
  run answers that it was stopped); a client that would hold it longer is cut
  off.

## Secrets {#secrets}

A secret's value never leaves the engine:

- On a server, values are **read-only**: the environment variable
  `SIGNALLAB_SECRET_<NAME>`, or the file `<NAME>` in the secrets folder
  (`/run/secrets/signallab` by default). Setting or removing one from the
  browser is refused (`secret.read_only`), so a value typed into a page never
  ends up stored somewhere weaker. See [Secrets](index.md#secrets).
- No command returns a value; the interface learns only whether a name is set.
- Experiments name secrets as `{{secret.NAME}}`. While a run or a send uses
  them, every text it reports — steps, errors, the run report — shows `••••` in
  their place, and frames in the [[ui:dock.inspector]] are masked byte for byte.
- An HTTP node's credentials become an `Authorization` header only as the
  request is sent; steps, frames and reports carry the response, never that
  header.

## What is logged {#audit}

The log records, with the client's address: every job started — storms, scans,
broadcasts, monitors, generators, runs, emulators — every sign-in, and every
sign-in with a wrong token. See [Logs](index.md#logs).

## What the server never does {#never}

- **Change the host's firewall.** The desktop app can add a firewall rule when
  you ask it to; on a server that command is refused (`firewall.server`). The
  host's firewall belongs to whoever runs the host. (The one-command install
  script offers to open the server's port in ufw or firewalld, and asks first —
  see [The host's firewall](index.md#firewall).)
- **Start reachable without a token**, on any address but loopback.
- **Serve a file from outside its data folder.**
- **Store a secret** typed into a browser.
- **Speak TLS** itself: put an HTTPS proxy in front of it (see
  [Behind an HTTPS proxy](index.md#https)).

Every limit of the engine — at most 1024 hosts in a sweep, at most 50 000
packets a second from a beacon — holds on a server as in the app. They are
guard rails, not permission: send traffic only to systems you own or may test.

## The container {#container}

The image runs as an unprivileged user (uid and gid 10001) and writes only to
`/data`. It runs unchanged with a read-only root filesystem, no capabilities
and `no-new-privileges` — as the install script and `deploy/compose.yaml`
start it. Each image is published with an SBOM, build provenance and a signed
GitHub attestation:

```bash
gh attestation verify oci://ghcr.io/proanima/signallab:[[version]] -R ProAnima/SignalLab
```

## What Signal Lab sends to the outside world {#outside}

Besides the traffic you send, Signal Lab sends three things, all to the studio's hub
(`hub.proanima.net`): update checks, anonymous usage statistics and feedback. Only an
update check goes to GitHub, when the hub cannot be reached.

### Update checks {#update-check}

Only the **desktop app** looks for updates; a server and a browser never do.
With [[ui:settings.updates.auto.label]] on (in [[ui:settings.title]]), once a day, and whenever you
press [[ui:settings.updates.check]], the app asks the studio's hub
(`hub.proanima.net`) — and GitHub's latest release only when the hub cannot be
reached. The question carries:

- the app's version;
- the operating system and the processor architecture;
- a random number of this install (`X-Install-Id`), made once and kept with the
  app's settings, so a new release can reach a share of installs first. It says
  nothing about you or the computer, and a new one is made when you turn usage
  statistics off.

Only published releases are offered. A download whose signature does not match
the key built into the app is not installed, and nothing is installed until you
press [[ui:update.install]].

### Usage statistics {#stats}

Only the **desktop app** sends them; a server, a browser and the command line never
do, and the desktop app only if you agree. The last step of its first launch asks, and
nothing is sent before you answer; an install updated from an earlier version asks once
too, and keeps a no given there. After [[ui:consent.yes]], or with
[[ui:settings.statistics.enabled.label]] on (under [[ui:settings.section.privacy]] in
[[ui:settings.title]]; off until you agree), the app tells the hub that it has started, then
every 5 minutes while it runs that it is still running. Each message carries:

- the same random number of this install that the update check sends;
- the app's version;
- the operating system and the processor architecture.

Nothing else: not your name, the computer's name or address, nor anything you send,
open or type. The hub uses the address a message comes from only to limit how often it
is written to, and keeps none. Turn [[ui:settings.statistics.enabled.label]] off and
nothing more is sent from that moment; the install also gets a new random number, so
what is sent after you turn it on again cannot be tied to what was sent before. Nothing
waits to be sent: when the hub cannot be reached, the app tries the start message again
at the next tick, without a word. Development builds never send, nor does an app started with
`SIGNALLAB_NO_UPDATE_CHECK` set.

On Windows the setup asks first, with a tick above *Install* that is on until you take
it off. Left on, it is your yes, and the app does not ask again. Taken off, nothing is
sent, and the app asks once. A no you gave in the app before stays.

Under [[ui:settings.statistics.enabled.label]],
[[ui:settings.install_id.label]] shows this install's random number, with
[[ui:action.copy]] beside it. The studio can find what this install has sent only by that
number: to have it deleted, e-mail the number to `info@proanima.net`. When turning the
statistics off replaces the number, the previous one stands in its place until you close
the message. The app remembers it only while it runs and shows it nowhere else, so copy it
first. The same message is there after a setup whose tick you took off, if the statistics
were on before.

### Feedback {#feedback}

[[ui:feedback.title]] (the ✉ in the header, also in [[ui:settings.title]]) sends a message to the
developers through the studio's hub, which mails it on; the app holds no
password for it. It sends only what the form shows: your message, your e-mail if
you give one, the screenshots you add, and — under [[ui:feedback.logs]] — the
console log and [[ui:feedback.systemInfo]], each of which you can open before
sending and untick. This computer's name, its address and your folders are left
out of them. From a browser, the server sends the form.

With the message go the app's version, the system, the language and the name of the screen the form was opened on, as the tip of [[ui:common.send]] says; nothing else.
