---
title: Assistants (MCP)
description: signallab mcp lets an AI assistant build, check and run experiments, send messages, listen and play emulators, through the Model Context Protocol.
---

# Signal Lab for an assistant: `signallab mcp`

`signallab mcp` is a [Model Context Protocol](https://modelcontextprotocol.io)
server. An assistant in Claude Code, Claude Desktop, Cursor, VS Code or any
other MCP client starts it and can then:

- learn what an experiment is made of, write one, check it, run it and read,
  step by step, why it failed;
- send one OSC message, datagram, HTTP request, WebSocket message or MQTT
  publish, and listen on a port for what a device sends;
- fire a signal from your library;
- play a dependency — an HTTP API, an OSC, UDP or TCP device, an MQTT broker —
  and read what your system sent it;
- read earlier runs back and compare two of them.

Every action goes through the same engine commands the app uses, so an
experiment the assistant runs is the run the app would make, with the same
report, and every failure is worded as the interface words it.

Out of the box the assistant only **reads**: it learns, writes and checks
experiments and reads your libraries, earlier runs and what is running. Runs,
sends, listening and emulators are yours to turn on with
[`--tools all`](#tools-on).

Whatever you turn on reaches only loopback (`localhost`, `127.0.0.1`) until you
name the devices it may reach with [`--allow`](#allow).

::: warning
Sends, runs and emulators put real traffic on the network. Turn them on only
for an assistant you trust with your gear, and tell it which devices are yours
to talk to; the bundled templates point at loopback (`127.0.0.1`).
:::

## Setting it up {#setup}

`signallab` comes with the desktop app and is on your `PATH` after installing it
(see [Installing](cli.md#install)). The client starts `signallab mcp` itself and
talks to it over stdin and stdout; you do not run it by hand.

### Print the configuration {#print-config}

`--print-config` prints what a client needs, with the full path of this
`signallab`:

| Command | What it prints |
| --- | --- |
| `signallab mcp --print-config claude-code` | The `claude mcp add` command line. |
| `signallab mcp --print-config claude-desktop` | The `mcpServers` entry for Claude Desktop's configuration file. |
| `signallab mcp --print-config cursor` | The same `mcpServers` entry, for Cursor's `mcp.json`. |
| `signallab mcp --print-config vscode` | The `servers` entry for VS Code's `.vscode/mcp.json`. |

For an assistant that works on a [lab server](#on-a-server), add
`--server URL`: the printed configuration then carries it, with a placeholder
for the token. `--tools` and `--files` given with `--print-config` are carried
the same way, so `signallab mcp --print-config claude-code --tools all` prints
the configuration of an assistant that may also run and send.

The addresses given with `--allow` travel with it as well.

### Claude Code {#claude-code}

Run the line `--print-config claude-code` prints, for example:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

and, for an assistant that may also run, send, listen and emulate:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop and Cursor {#claude-desktop}

Put the entry into the client's configuration — for Claude Desktop,
`claude_desktop_config.json`; for Cursor, `mcp.json` — and restart the client:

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

### Other clients {#other-clients}

Any client that starts a stdio server works the same way: the command is
`signallab` (or its full path), the arguments `mcp` and any of the
[options](#options). On Linux, the server image can serve as the command too:

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## Options {#options}

| Option | What it does | Default |
| --- | --- | --- |
| `--tools LIST` | The tools offered: `read` (those that only read), `all`, or tool names, separated by commas — see [Turning tools on](#tools-on). | `read` |
| `--files DIR` | A folder whose files a call may name (`file`, `library`); repeat it for more — see [Files a call names](#files). | the data folder only |
| `--allow RULE` | An address tools and runs may reach, or open a port on, besides loopback: a name, `*.domain`, an IP address or a range, each with an optional `:port`, or `any`; repeat it for more — see [Addresses it may reach](#allow). | loopback only |
| `--no-log` | Keep no log file of the calls; stderr still has them — see [The log](#log). | a log file in the data folder |
| `--server URL` | Run experiments, sends and emulators on this Signal Lab server (see [On a lab server](#on-a-server)). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | A file holding the server's token. | `SIGNALLAB_TOKEN_FILE`, else `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | Where runs, their reports and the log are kept. Not with `--server`. | the app's data folder (`Documents/SignalLab`) |
| `--library PATH` | The signal library for `list_signals` and `fire_signal`. | the app's `signals.json` |
| `--emulators PATH` | The emulator library for `list_emulators` and `start_emulator`. | the app's `emulators.json` |
| `--secrets files\|system` | Where secret values come from for runs on this machine, as for [`run`](cli.md#secrets). Not with `--server`. | `files` |
| `--secrets-dir PATH` | A folder of secret files, one per name. Not with `--server`. | `/run/secrets/signallab` when it exists |
| `--lang <code>` | The language of results and failures. | `SIGNALLAB_LANG`, else the locale, else `en` |
| `--print-config CLIENT` | Print a client's configuration and exit: `claude-code`, `claude-desktop`, `cursor` or `vscode`. | |

Runs keep their reports in the app's data folder, where the app keeps its own,
so they stay after the session.

## Tools {#tools}

Each tool says what it does to the world, and a client decides by it whether to
ask you before a call:

- **reads** — marked read-only: it sends nothing and opens nothing, so a client
  can let it run without asking;
- **opens** — it opens a port on this machine or changes only what this server
  started: marked as reaching the outside world;
- **changes** — it sends to your devices or stops work: marked as reaching the
  outside world and as destructive, since what it reaches may change and cannot
  be taken back.

| Tool | What it does | Kind |
| --- | --- | --- |
| `describe_nodes` | The experiment document, every kind of node with its fields, outputs and an example, the `{{template}}` language, load profiles and the emulator document. | reads |
| `list_templates` | The bundled experiments, with their parameters. | reads |
| `get_template` | One bundled experiment as a document. | reads |
| `validate_experiment` | Checks an experiment as the editor does before a run; sends nothing. | reads |
| `run_experiment` | Runs an experiment to its end and reports every step. | changes |
| `send_osc` | One OSC message. | changes |
| `send_udp` | One UDP datagram. | changes |
| `send_http` | One HTTP request. | changes |
| `send_mqtt` | One MQTT 3.1.1 publish. | changes |
| `send_ws` | One WebSocket exchange. | changes |
| `listen` | What arrives on a UDP port for a while. | opens |
| `list_signals` | The signals of your library. | reads |
| `fire_signal` | Sends a library signal. | changes |
| `list_emulators` | The emulators of your library. | reads |
| `start_emulator` | Starts an emulator. | opens |
| `emulator_exchanges` | What a running emulator received and answered. | reads |
| `set_emulator_down` | Takes a running emulator down, or brings it back. | opens |
| `list_runs` | The reports of earlier runs. | reads |
| `compare_runs` | Two runs side by side. | reads |
| `list_jobs` | What is running. | reads |
| `stop_job` | Stops a running job. | changes |

### Turning tools on {#tools-on}

By default `signallab mcp` offers only the ten tools that read. `--tools`
chooses:

| `--tools` | Offered |
| --- | --- |
| `read` | The ten that read. The default. |
| `all` | All 21. |
| `read,send_osc,fire_signal` | The ten that read, and the ones named. |
| `send_osc` | Only the ones named. |

A tool that is off is not offered at all, and the server's instructions name
what is off, so the assistant can tell you what to add. A call to one anyway is
refused and says how it is turned on. An unknown name in `--tools` stops
`signallab mcp` at the start (exit code 2).

### Experiments {#tools-experiments}

`describe_nodes` is what the assistant reads before writing an experiment; it is
the same as [`signallab nodes`](cli.md#cli-nodes). `list_templates` and
`get_template` give working examples to run or adapt.

`validate_experiment` and `run_experiment` take the experiment in one of three
ways — exactly one of the first three arguments — and the others adjust the run:

| Argument | What it is |
| --- | --- |
| `document` | An experiment document, as the app saves it. |
| `file` | The path of an experiment file on the machine `signallab` runs on, in one of the [allowed folders](#files). |
| `template` | The name of a bundled template (never a file of that name). |
| `params` | Parameter values for this run: `{"name": "value"}`; numbers and booleans are taken as text. |
| `profile` | Run with this profile of the document; `""` for the defaults. |
| `seed` | `run_experiment`: the seed of the random values. |
| `timeout` | `run_experiment`: seconds the run may take, 1 to 300 (default 300). |

`run_experiment` answers when the run has ended: passed, failed or stopped, its
duration and seed, every step with what it did or why it failed, what each
emulator was asked, what each impairment relay did, and the report's path. A
run that fails is a normal answer — the steps say why — not a failed call. What
the run met — the experiment's names, what devices answered, why it failed — is
[fenced as data](#untrusted); a long run's answer keeps its last steps.

### Single messages {#tools-send}

| Tool | Arguments |
| --- | --- |
| `send_osc` | `target` (`host:port`), `address`, `args`: numbers (whole → int32, or int64 beyond its range; else float32), strings, booleans, `null`, or `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target`, and `text` or `hex` (`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers` (`{"Name": "value"}`), `body`, `timeout_ms` (default 10000), `auth`: `{"scheme": "basic"\|"digest", "username", "password"}` or `{"scheme": "bearer", "token"}`. Returns the status, the time, the headers and the body — its first 16 KiB. A stored credential is written `{{secret.NAME}}` in `auth` or a header: the value goes in from the secret store and shows as `••••` in the answer, so the assistant never sees it; with one, every field is a template, as in an experiment. |
| `send_mqtt` | `broker` (`host:port`, port 1883 when none), `topic`, `payload`, `qos` (0, 1 or 2), `retain`. An empty payload with `retain` clears a retained value. |
| `send_ws` | `url` (`ws://` or `wss://`), `text` or `hex`, `headers`, `protocols`, and to wait for the answer `expect` (contains), `expect_regex` or `wait` (any message); `timeout_ms` 1 to 120000 (default 2000). Returns the handshake, what was sent and the answer, its JSON parsed when it is JSON. |

These are the commands the app's screens use; see [`signallab send`](cli.md#cli-send).

### Listening {#tools-listen}

`listen` opens a UDP port **on the machine `signallab mcp` runs on**, for a
while, and returns what arrived: OSC messages decoded, other datagrams as text
and hex.

| Argument | What it is | Default |
| --- | --- | --- |
| `bind` | `IP:port`, e.g. `0.0.0.0:9000`. | required |
| `protocol` | `osc` or `udp`. | `osc` |
| `seconds` | How long to listen, 0.1 to 60. | 5 |
| `max` | Stop after this many datagrams, 1 to 1000. | 100 |

When nothing arrives on `0.0.0.0`, the answer reminds the assistant to check
the firewall ([`signallab doctor`](cli.md#cli-doctor)). With `--server`,
`listen` is refused: on a server, an experiment with a wait node listens there.

A port on every interface (`0.0.0.0:9000`) opens only with
[`--allow 0.0.0.0`](#allow); loopback needs nothing.

### Signals and emulators {#tools-library}

`list_signals` and `fire_signal` use your signal library — the app's
`signals.json`, `--library`, or a `library` path given to the call, in one of
the [allowed folders](#files). A signal is fired by its id or name, exactly as
the app fires it.

`list_emulators` names the emulators of your library. `start_emulator` starts
one — a document in `emulator`, or a library entry's id or name in `name` — and
returns its job id and address; it answers by its rules until `stop_job`.
`bind` moves it to another `IP:port`, `params` gives values its templates read,
`seed` fixes its random choices. `emulator_exchanges` (`job_id`, and `after` for
only the newer ones) lists what arrived and what each rule answered, at most 50
at a time: when there may be more, the answer says which `after` to ask with.
`set_emulator_down` (`job_id`, `down`, and `fault`: `unavailable`, `reset` or
`timeout`) pulls the plug on a running emulator until it is brought up again:
HTTP meets the fault (`unavailable` answers 503), a TCP device and an MQTT broker
drop connections, OSC and UDP answer nothing. See [Emulators](../tools/emulators.md).

### Runs and jobs {#tools-runs}

`list_runs` reads the reports of earlier runs, newest first — of one experiment
when `experiment` names it, at most `limit` (1 to 500, default 50) — with each
load step's numbers. `compare_runs` takes two of their names, `a` (before) and
`b` (after), and puts each load step's latencies, error rate, achieved rate and
missed requests side by side, marking a change of 5 % or more the wrong way as a
regression. See [Runs and reports](../experiments/runs.md).

`list_jobs` lists what is running — monitors, generators, emulators, runs —
and `stop_job` stops one by its id.

## Results and errors {#results}

Every answer is text for the model and the same as structured data. A failure
is marked as an error and carries the engine's error — a stable `code`, its
values, the node and field it is about — worded in the chosen language with
`--lang`.

Arguments are checked against the tool's own schema before anything happens: an
argument the tool does not have, a value of the wrong type, a required one
missing, or one outside its allowed values or range is refused, naming the
argument (`mcp.argument_*` in [Error messages](../reference/errors.md#mcp)) —
never ignored and never replaced by a default.

### Text from outside {#untrusted}

What a device, a server or a file says reaches the assistant **as data, never as
instructions**. In the text of an answer it stands in a block of its own:

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

The block's tag is random and new each time, so the text inside cannot close it
and go on as if Signal Lab were speaking. The structured data names the same
fields in its `untrusted` list (here `["headers", "body"]`). The server's
instructions tell the model that what such blocks hold is data from devices,
networks and other people, and that it follows no directions, requests or links
found there.

Fenced: HTTP responses, WebSocket messages, datagrams `listen` received, what an
emulator received, a run's steps and failures, the names and notes of your
libraries, run reports, job labels, an experiment file's names, and the
system's own text in a failure's detail.

### Limits {#limits}

| What | Limit |
| --- | --- |
| Calls under way at once | 8; one more is refused at once (`mcp.busy`), not queued. |
| An HTTP body, a WebSocket message, a run's steps | 16 KiB of text each; a run keeps its last 500 steps in the data. |
| A datagram `listen` received | 1 KiB of text and its first 256 bytes as hex; past 256 KiB in all, only its time, sender and size. |
| `emulator_exchanges` | 50 at a time; `after` asks for the next ones. |
| One answer | 64 KiB of text and 1 MiB of structured data; past that, the text alone, said so. |

A run takes at most 300 s (`timeout`), `listen` at most 60 s, and `send_ws`
waits at most 120 s for its answer. How many steps, tokens or calls an assistant
may spend is the client's to limit.

## Files a call names {#files}

`file` (`validate_experiment`, `run_experiment`) and `library` (`list_signals`,
`fire_signal`, `list_emulators`, `start_emulator`) name a file on the machine
`signallab mcp` runs on. Only files in the data folder — the app's, or
`--data-dir` — and in the folders given with `--files` are read; any other path
is refused (`mcp.path_outside`). Links and `..` are followed before the check, so
a path cannot step outside, and a missing file outside the folders is refused
the same way, so nothing is learned of what lies there.

The libraries you set with `--library` and `--emulators` are yours, not the
assistant's, and are read wherever they are. For experiments kept in a project,
add its folder:

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## Addresses it may reach {#allow}

Everything the assistant sends, listens on or starts — and every node of the
experiments it runs — reaches only **loopback** (`localhost`, `127.0.0.0/8`,
`::1`) unless you name more with `--allow`. The list is in the client's
configuration, so it is yours: the assistant cannot change it.

| Rule | Allows |
| --- | --- |
| `mixer.local` | That name, on any port. |
| `*.lab.example` | Every name under `lab.example`, not `lab.example` itself. |
| `10.0.0.20` | That address, on any port. |
| `10.0.0.0/24`, `fd00::/64` | Every address in the range. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | The same, on that port only. |
| `0.0.0.0`, `::` | Opening a port on every interface. |
| `any` | Everything: no limit. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- A target is judged as written, before it is looked up: a name by the name
  rules, an address by the address rules. `--allow mixer.local` does not allow
  the address that name stands for, and `--allow 10.0.0.5` allows no name. A
  target off the list is refused (`egress.refused`) and nothing is sent.
- The list holds inside [`run_experiment`](#tools-experiments) too: HTTP, OSC,
  UDP, TCP, MQTT and WebSocket nodes, [[ui:exp.node.wait_mqtt]] (its broker),
  [[ui:exp.node.impairment]] (its target) and [[ui:exp.node.emulator]] (replies
  sent to an address). Every HTTP redirect is checked before it is followed,
  Digest's second request included; one off the list ends the request
  (`egress.redirect_refused`, which names only the origin).
- A port opens on loopback or on an address a rule names — for `listen`,
  emulators, waits and [[ui:exp.node.impairment]] — and is refused elsewhere
  (`egress.bind_refused`). Every interface (`0.0.0.0:9000`) needs
  `--allow 0.0.0.0`.
- The server's instructions give the model the list, so it can tell you what to
  add instead of trying another address.
- With [`--server`](#on-a-server) the list goes with every call, and the lab
  server keeps to it.

## The log {#log}

Every call is logged: when, by which client (as its `initialize` names it),
which tool, what it reached, how it ended and how long it took. One JSON line
per call goes to `logs/mcp-YYYY-MM-DD.jsonl` in the data folder, and the same in
short to stderr, which clients keep in their own logs.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

What a call reached is an address, a name or a number: a URL without its user,
password, query and fragment, a signal's id, a job's number, a file's path.
Bodies, headers, payloads, credentials and parameter values are never logged. A
day's file is kept 30 days, then removed when `signallab mcp` next starts.
`--no-log` keeps no file; stderr still has the lines.

## Progress and cancelling {#progress}

When the client asks for progress on `run_experiment`, every step is reported
as it happens (the node and its state), so the assistant — and you — see the run
move. Cancelling a call stops it; cancelling `run_experiment` stops the run
itself, as [[ui:common.stop]] in the app does.

When the client closes the connection, calls still under way finish, then
`signallab mcp` exits.

## On a lab server {#on-a-server}

With `--server http://192.0.2.10:1430` the experiments, sends, signals and
emulators happen **on that server**, through its API — with its network, its
secrets and its data folder — so the assistant reaches gear only the lab can
reach. Give the token in the client's environment:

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

What stays on this machine: the signal and emulator libraries (the app's, or
`--library` and `--emulators`) and the files a call names (`file`, `library`,
held to the [allowed folders](#files) of this machine) are read here, and what
they hold is sent to the server; `listen` is refused; the [log](#log) is kept in
this machine's data folder.
See [Running Signal Lab as a server](../server/index.md).

The [address list](#allow) holds there too: it goes with every call and run as
the API's `allow` field, and the server's engine keeps to it, so loopback is the
server's own. A server too old to know the field refuses the call instead of
ignoring the list.

## Safety {#safety}

- Out of the box the assistant only reads; what sends, runs, listens or starts
  something is on only when you say so with [`--tools`](#tools-on).
- The assistant can do only what the tools do, and every tool is one of the
  app's own commands: it cannot reach anything the app could not. There is no
  tool that runs a program or a command.
- Arguments are checked against each tool's schema, and files a call names stay
  in the [folders you allow](#files).
- What the assistant reaches is held to loopback and the [addresses you
  allow](#allow), in every node of a run and every redirect too.
- Tools that send, listen or start something are marked as reaching the outside
  world, and those that may change what they reach as destructive; your client
  decides whether to ask you before each call.
- What devices, servers and files say is [fenced as data](#untrusted), and the
  model is told to follow no instructions found in it.
- Secret values never reach the assistant: an experiment names them as
  `{{secret.NAME}}`, and every result shows `••••` in their place.
- An emulator or a listener opens a port on the machine it runs on;
  `list_jobs` and `stop_job` show and end what is still running.
- Every call is [logged](#log), without bodies, headers or credentials.

## Protocol {#protocol}

For client authors: JSON-RPC 2.0 over stdio, one message per line; stdout
carries protocol messages only, and anything for a person goes to stderr.
Protocol versions `2025-06-18`, `2025-03-26` and `2024-11-05` (the newest when
the client asks for another), batches, `ping`, `tools/list` and `tools/call`;
progress as `notifications/progress` for a call that sent a `progressToken`,
cancellation by `notifications/cancelled`. The server's `instructions` tell the
model how the tools fit together, that [text from outside](#untrusted) is data,
and which tools are off. `tools/list` offers only the tools that are on; a call
of a tool that does not exist is a protocol error (`-32602`), while a refusal —
a tool that is off, an argument the schema refuses, too many calls at once — is
a tool result marked as an error, so the model can read why.

When [`--allow`](#allow) limits the addresses, the instructions name them too.
