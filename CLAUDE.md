# Signal Lab — developer guide

OSC & network-protocol simulator. **React 19/TypeScript UI + native Rust
networking engine, run two ways:** the desktop app (Tauri 2, Windows first) —
one process, the UI calls the engine through `invoke`, telemetry comes back as
Tauri events — or `signal-lab-server`, which serves the same UI to a browser
and the same engine over HTTP + WebSocket (also as the Docker image
`ghcr.io/proanima/signallab`).

Full product documentation lives in [README.md](README.md); this file is the
short version for working on the code.

## Commands

```bash
npm install                # once
npm run tauri dev          # native window + Vite HMR + Rust rebuilds  <- normal dev loop
npm run check              # EVERYTHING CI checks — run before every push
npm run check:linux        # the same on Linux, in Docker
npm run build              # tsc (strict) + vite build  -> dist/
npm run setup:windows      # the Windows installer (ProAnima Setup, needs ../proanima-brand) -> target/release/bundle/setup/
npm run build:linux        # .deb/.rpm/.AppImage in Docker -> artifacts/linux/
npm run check:image        # server image built + smoke-tested in Docker
npm run check:webkit       # tooltips in WebKitGTK (the Linux webview), in Docker; CI runs it natively
npm run e2e                # every screen end to end: desktop app (WebView2) + server (Edge) -> artifacts/e2e/
npm run e2e:linux          # the same on Linux in Docker (WebKitGTK); -- --image signallab:dev tours the image
npm run release -- X.Y.Z --dry-run   # then --push; see docs/develop/delivery.md
cargo test --workspace     # engine, desktop shell and server tests
cargo run -p signal-lab-server   # server on 127.0.0.1:1430 serving dist/ (npm run build first)
cargo run -p signal-lab-cli -- run empty   # signallab, the command line (docs/automation/cli.md)
npm run docs:dev           # the documentation with live reload, http://localhost:5173/docs/
npm run docs:build         # the documentation -> dist/docs (npm run build does it too)
python scripts/brand-assets.py        # the brand's files: tokens, fonts, marks, app icon, the docs' tile and link card (from ../proanima-brand) -> src/brand, src-tauri/icons, docs/public
node scripts/labels.mjs check         # .github/labels.json against the repository's labels (the Labels workflow syncs them)
node scripts/install-test.mjs --image signallab:dev   # deploy/install.sh end to end on this Docker
node scripts/audit.mjs                # known vulnerabilities: RustSec (cargo audit) + npm audit; a step of npm run check
```

**Delivery** ([docs/develop/delivery.md](docs/develop/delivery.md)): `scripts/check.mjs` is the one
list of checks — CI (`.github/workflows/ci.yml`, Windows + Linux) runs that file, so
add a check there, not in YAML. clippy runs with `-D warnings` and `--locked`: no
new warnings, no lock-file drift. `scripts/audit.mjs` (a step of the check, and `.github/workflows/audit.yml` daily)
fails on any known vulnerability in `Cargo.lock` or `package-lock.json`; one that cannot be
fixed yet goes in its `ACCEPTED` with a reason and a date. Every action in a workflow is pinned to
a commit with its version in a comment (`tests/delivery.test.mjs`). The version is written only in `package.json`
(`node scripts/version.mjs set X.Y.Z` updates the Rust copies). Note user-visible
changes under *Unreleased* in `CHANGELOG.md` — it becomes the release notes.
Releases are tags pushed by `npm run release`; `.github/workflows/release.yml`
builds a draft release, a person publishes it, and publishing starts
`.github/workflows/image.yml` (the GHCR image, amd64 + arm64). Never upload
installers or push images by hand. CI also builds and smoke-tests the image
(`scripts/image.mjs smoke`) on both architectures, and runs the end-to-end tour
(`scripts/e2e.mjs`) of the desktop app, the server and the image.

`npm run dev` alone serves the UI at http://localhost:1420, but **every engine
call fails there** — no Tauri runtime and no server behind it. Use it only to
look at layout/CSS; anything functional needs `npm run tauri dev`, or
`npm run build` + `cargo run -p signal-lab-server` for the browser path.

Prerequisites: Node 22.18+ (CI and the images use 24; tests and scripts import `.ts` with
Node's type stripping), Rust as pinned in `rust-toolchain.toml`, MSVC build tools, WebView2 (ships with
Win 10/11), cargo-audit for the audit step (`cargo install cargo-audit --locked`). All present on this machine as of the initial setup.

## Layout

```
Cargo.toml                workspace: engine, server, src-tauri, cli (one version, one lock, target/)
src/                      React UI
  lib/transport.ts        the one place that knows desktop vs browser: invoke or fetch + WebSocket
  lib/platform.ts         fullscreen, downloads, sign-out — per platform
  lib/api.ts              typed command wrappers + event channels — mirrors the Rust types
  lib/store.tsx           shared jobs + console state, app_info, connection state
  lib/i18n.tsx            language provider, detection, t()
  lib/translate.ts        {placeholder} and ICU {n, plural, …} filling, numbers per language (pure)
  lib/locales/index.ts    LOCALES: the languages; adding one = a dictionary + a line (docs/develop/localization.md)
  lib/locales/en.ts       source of truth for every string; ru, de, fr, es, pt-BR, zh-Hans, ja, ko, hi, ar are typed against it
  lib/locales/codes.ts    the brand's set (src/brand/pa-lang.js) and each language's docs folder (pt-BR in pt/, zh-Hans in zh/)
  lib/language.ts         the setting `language` (system or a code), the brand's picker, 1.x's signal-lab.lang moved
  lib/flags.ts            each language's flag (flag-icons, MIT; Spain's civil flag drawn in assets/flags)
  components/LanguageMenu.tsx  the header's language switch: flag + letters, a popover list, arrows/letters/Enter/Escape
  components/Scope.tsx    canvas oscilloscope (no chart library)
  components/OscArgs.tsx  typed OSC argument editor (OSC + Broadcast + Signals share it)
  components/Palette.tsx  Ctrl+K signal palette, mounted once in the shell
  components/Onboarding.tsx  the introduction tour, mounted once: spotlight + card; Settings → General shows it again
  lib/onboarding.ts       its steps (data-tour targets), moves, skipping a missing target, the done key (pure)
  components/TooltipLayer.tsx  the one tooltip: any `data-tip`, hover + keyboard focus (placement: lib/tooltip.ts)
  components/Splitter.tsx the pane handle (console, properties, timeline): drag or arrow keys, sizes kept
  lib/signals.ts          firing, describing and capturing signals
  lib/library.ts          library folders as "/" paths, canonical bodies, the starter set's texts (pure)
  components/SaveSignal.tsx  Save… / Save / Save as… on HTTP, OSC, MQTT; Ctrl+S
  components/SignalTree.tsx  folders that open and close, drag & drop, F2 / Delete
  lib/experimentGraph.ts  pure graph edits for the experiment editor (add, splice, layout)
  lib/experimentData.ts   template suggestions, upstream variables, JSON paths
  lib/experimentText.ts   what the editor writes about a node: summaries, previews, glyphs (pure)
  lib/experimentWires.ts  wire geometry: paths, ports, the node nearest a point (pure)
  lib/experimentClipboard.ts  several nodes: copy, paste (new ids, references, free ports), remove, move, frame (pure)
  lib/clipboardSink.ts    the hidden field Ctrl+C/Ctrl+V pass through (WebKitGTK sends no paste to a button)
  lib/useExperiment*.ts   the editor's hooks: Run (run, stop, timeline), NodeTests (Send now,
                          preview), Canvas (drag, pan, wires), Shortcuts, Fullscreen
  components/Experiment*.tsx  the editor's parts: Toolbar, Canvas(+Node, Tools), Properties,
                          NodeTest, Timeline, AddMenu; NodeFields, EmulatorFields, FaultFields the forms
  lib/errors.ts           describeError: one renderer for engine errors and legacy text
  components/ErrorMessage.tsx  where · what — why, technical detail folded
  views/*.tsx             one screen per module; ExperimentView composes the node editor
  styles.css              the stylesheet: styles/*.css by area, @imported in cascade order
  lib/load.ts             load profiles: what they add up to, the chart's points, the badge (pure)
  components/ExperimentLoad.tsx  an HTTP node's Load: the profile, its chart, thresholds; the result
  components/ExperimentCompare.tsx  two runs side by side, from the timeline's Compare
  lib/emulators.ts        new emulators, presets, Mock this, the starter set's texts (pure)
  lib/emulatorStore.tsx   the emulator library, which ones run, what they received
  components/EmulatorEditor.tsx  an emulator's rules: the Emulators screen and the node's dialog
  lib/impairments.ts      impairment presets, which preset a profile is, its notation (pure)
  lib/httpAuth.ts         switching an auth scheme (pure); components/HttpAuthFields.tsx the fields,
                          plain on the HTTP screen, templated in the HTTP node
  lib/websocket.ts        subprotocol lists, JSON of a message (pure); views/WsView.tsx the screen,
                          components/ExperimentWsFields.tsx the four nodes' fields
  components/ImpairProfileFields.tsx  a profile's preset chips and values: the Impairment screen and the fault nodes
  lib/updates.tsx         the desktop app's updates (UpdatesProvider): look daily on updates.channel, install when asked
  lib/system.tsx          a run's outcome told to the system: taskbar progress and mark, the brand's sounds (pa-sound.js)
  lib/consent.ts          the statistics' answer: statistics.enabled/asked, install_id, 1.2's key moved (pure)
  lib/flush.ts            debounced writes made now (library, emulators, experiment) before an update restarts
  lib/feedback.ts         the feedback form's limits, screenshots, attached logs scrubbed (pure)
  components/SettingsDialog.tsx  the settings window (gear, Ctrl+,; the ? opens it at About): the brand's
                          sections in its order (lib/settings.ts), About last (lib/about.ts: links, copyright)
  components/InstallNumber.tsx  Privacy's row with the install number, or the one just dropped until it is closed
  components/FeedbackDialog.tsx  the header's ✉
engine/src/               signal-lab-engine — no Tauri, no window
  service.rs              THE command table: Service::invoke(name, json) for both front doors
  host.rs                 Host = EventSink + capture bus + Egress; Recorder for tests
  egress.rs               Egress: the addresses a command or run may reach and open (signallab mcp --allow)
  paths.rs                the data folder (Documents/SignalLab, or the server's)
  osc_codec.rs            hand-written OSC 1.0 encode/decode (no external OSC crate)
  osc.rs                  monitor + waveform generator
  broadcast.rs            broadcast / multicast / CIDR sweep emitter
  discovery.rs            the discovery listener: peers, multicast joins, auto-reply
  inspect.rs              the capture bus: bounded ring + batch pump to the UI
  http.rs                 request runner + concurrent burst (closed, or at a rate; missed counted)
  latency.rs              LatencyHistogram: p50…p99 within 0.5 %, atomics, constant memory, coarse bins
  load.rs                 Load on an HTTP node: profiles checked, the schedule, metrics, thresholds, the run
  experiment_compare.rs   run history from the reports, two runs compared (experiment_runs/_compare)
  netsim.rs               impairment relay: profiles, seeded per-leg decisions, live changes, phases (UDP)
  netsim_tcp.rs           the relay over TCP: a connection per client, streams delayed in order, throttled, reset, half-open
  netsim_run.rs           a run's relays (Impairment nodes), opened before the first step
  storm.rs                UDP/TCP load generator
  error.rs                EngineError {code, params, node, field, detail}
  transport.rs            network failure causes (refused, timeout, dns, …)
  experiment.rs           the document model: nodes, edges, outputs, versions
  experiment_validate.rs  structural and run-time validation: the document, the graph, loops
  experiment_fields.rs    one node's fields, its Retry and Repeat: present, in range, well formed
  experiment_data.rs      parameters, templated fields, extraction, value checks
  experiment_actions.rs   one network action, failure classified
  experiment_steps.rs     what one step does (send, check, extract, branch, wait)
  experiment_run.rs       a run started and followed (RunHandle, RunResult), Send now
  experiment_flow.rs      how a run moves: listeners armed, branches, joins, retry, repeat
  experiment_report.rs    the run report file
  matching.rs             OSC address patterns, argument rules, UDP payloads, comparisons
  listen.rs               wait listeners: one socket per bind, bounded queue
  template.rs             the {{template}} language and seeded generators (pure)
  secrets.rs              SystemStore (OS credential store), FileStore (server), masking
  experiment_files.rs     load/save/import/export, version migration
  scan.rs                 TCP connect scanner
  mqtt_codec.rs           hand-written MQTT 3.1.1 codec (no external crate)
  mqtt.rs                 one broker connection as a job; MqttHub routes commands
  http_auth.rs            Basic, Bearer, Digest (RFC 7616): challenges parsed, answers, a burst's memory
  cookies.rs              CookieJar: reqwest's cookie store, held so a jar can be listed and cleared
  ws.rs                   WebSocket client: one owner task per socket (Connection), the screen's job
                          and WsHub, a run's connections (RunSocket, an Inbox), one exchange
  mqtt_dial.rs            CONNECT/CONNACK, failures as causes, the one-shot publish
  signals.rs              signal library: file + starter set (storage only)
  jobs.rs                 job registry: start / list / stop
  emulator.rs             emulators: the document (protocols, rules, responses, faults, Outage)
  emulator_match.rs       which HTTP requests a route or wait takes: method, path pattern, conditions
  emulator_rules.rs       a document checked and compiled; which response a request gets
  emulator_state.rs       what serving shares: counters, kept exchanges, the reply Context
  emulator_http.rs        the HTTP emulator (hyper): routes, sequences, faults, outages
  emulator_net.rs         OSC/UDP responders (also a run listener's Tap) and the TCP device
  emulator_mqtt.rs        the MQTT broker: routing, QoS 0/1/2, retained, wills, device rules
  emulator_job.rs         an emulator as a job of its own; EmulatorHub answers what arrived
  emulator_run.rs         a run's emulators and HTTP listeners, opened before the first step
  emulator_files.rs       the emulator library (emulators.json) and its starter set
  firewall.rs             Windows Firewall per program: status (COM, any language), allow (UAC)
  feedback.rs             feedback_send: the form to the studio's hub, its limits checked first
  hub.rs                  where the hub is (SIGNALLAB_HUB_URL) and Signal Lab's project on it (docs/develop/hub.md)
  stats.rs                the desktop app's usage statistics: launch, then a heartbeat every 5 min, to the hub's events
engine/tests/burst.rs     the HTTP burst against loopback: closed, paced, missed, stopped
engine/tests/egress.rs    a list kept by every command, node, redirect and bind; commands that cannot, refused
engine/tests/load.rs      a node under load: a ramp failing p95 for the right reason, progress, statuses and
                          causes, missed, Stop, validation, two runs compared
engine/tests/websocket.rs the screen's job, a run's connect/send/wait/close, server closes, failed upgrades
engine/tests/http_auth.rs Basic/Bearer/Digest checked by the server's own hashing, a burst's one challenge, jars
engine/tests/ping_reply.rs  an experiment run end to end over loopback (repeat_loop.rs: Repeat and Loop;
                          emulators.rs: Emulator nodes, Wait for HTTP request, the flaky-API template)
tests/e2e/tour.ts         the end-to-end tour, run inside the page: every screen, by its visible labels
  dsl.ts, steps/*.ts      finding by label, clicking, waiting; the steps by screen (STEPS in tour.ts)
scripts/e2e.mjs           its runner: builds, starts the app / server + a browser, steps, screenshots
scripts/e2e/fixtures.mjs  loopback stand-ins the tour talks to: HTTP API, UDP/TCP sinks, OSC device, MQTT broker
src-tauri/src/lib.rs      the desktop shell: one `engine` command + Tauri events; `open_docs`, the documentation's window;
                          setup-choice.json beside the program handed to the page (inst-handoff, lib/language.ts)
server/src/               signal-lab-server (axum)
  config.rs               options + env vars, checked once (no token => loopback only)
  auth.rs                 token, sessions, Host/Origin rules
  routes.rs               /api/invoke, /api/events, /api/files, /api/health, /login, static UI
  events.rs               engine events fanned out to every page's WebSocket
  run.rs                  POST /api/run: a run waited for, or its steps as NDJSON lines
server/tests/server.rs    the server end to end, like a browser and a script (run.rs: /api/run)
docs/                     the documentation, a VitePress site: every page in every language, built into
                          dist/docs (the app and the server serve it at /docs/, offline) and onto GitHub Pages
  <section>/<page>.md     English, the source; <code>/<section>/<page>.md the other ten languages
  develop/                for contributors, English only: delivery, localization, hub, writing-docs, design notes
  .vitepress/             structure.ts (the pages; F1's map), i18n.ts (the site's own texts), config.mts, theme/
  api/openapi.json        the API described (served at /api/openapi.json; a test checks it)
scripts/docs.mjs          the generated pages (reference/errors, from the dictionaries), lint, the build
src/lib/docs.ts           which page F1 opens on each screen; platform.ts openDocs, the shell's open_docs
tests/docs.test.mjs       the documentation against the code: languages, ids, labels, commands, events, nodes
cli/                      `signallab`, the command line for scripts and CI (docs/automation/cli.md)
  src/run.rs              run / validate / templates, in this process or on a server (remote.rs)
  src/send.rs             send osc|udp|http|mqtt, fire a library signal — the app's own commands
  src/i18n.rs             the interface's dictionaries (build.rs embeds them) and translate.ts in Rust
  src/junit.rs            the JUnit report; src/fail.rs the exit codes 0/1/2/3
  src/matrix.rs           --matrix / --matrix-file: combinations, each a run of its own (prepare in run.rs)
  src/mcp.rs              `signallab mcp`: the Model Context Protocol on stdio, for an LLM
  src/mcp_tools.rs        its tools' schemas and the experiment tools; mcp_send.rs, mcp_library.rs the rest
  src/mcp_schema.rs       a call's arguments checked against its tool's schema, before anything runs
  src/mcp_log.rs          the call log: logs/mcp-<date>.jsonl in the data folder and stderr, no secrets
  src/emulate.rs          `emulate` / `emulators`: emulators from files or the library, followed until Ctrl+C
  src/catalog.rs          every kind of node with fields, outputs, an example (describe_nodes, `nodes`)
  src/doctor.rs           `doctor` and `firewall allow`
cli/tests/cli.rs          the binary as a pipeline runs it, against loopback and a server started there
cli/tests/nodes.rs        every kind of node in one experiment, here and on a server, against loopback gear (common/)
cli/tests/mcp.rs          `signallab mcp` driven like an LLM client: every tool, progress, cancel, --server
cli/tests/emulate.rs      `signallab emulate` in the background, here and on a server
action.yml                the GitHub Action: signallab from the image, a JUnit report
Dockerfile, deploy/compose.yaml, scripts/image.mjs   the server image and its smoke test
deploy/install.sh         the server on a Linux host in one command (Docker, host network, token)
src-tauri/installer/      the Windows installer: setup.toml (ProAnima Setup's manifest, schema 2: both scopes,
                          PATH, firewall, WebView2, 1.x's NSIS/MSI taken over), proanima-setup.json (the brand commit)
scripts/windows-setup.mjs builds it: the app, signallab, the brand's setup/ at the pin (git archive), packed
                          -> target/release/bundle/setup/Signal-Lab-Setup-<version>.exe (tests/installer.test.mjs)
.github/actions/proanima-setup  CI's checkout of proanima-brand/setup at the pin (PROANIMA_BRAND_TOKEN)
scripts/cli-bundle.mjs    builds signallab for the installers (beforeBundleCommand, windows-setup.mjs)
src/components/FirewallBanner.tsx  the desktop app's firewall notice, with Allow
```

## Invariants worth not breaking

- **Adding an engine command** means three edits: the function in
  `engine/src/*.rs`, one arm in `Service::invoke` (`engine/src/service.rs`,
  arguments through `args!`, camelCase, unknown fields refused), and a typed
  wrapper in `src/lib/api.ts`. If it starts a job, add it to `JOB_COMMANDS`
  (the server logs those with the client address). Neither front door changes:
  the desktop shell and the server both just forward to `Service`.
- **The engine never depends on Tauri.** Events go through `Host::emit`, the
  Inspector through `host.capture()`, files under `paths::data_dir()`. Anything
  desktop-only (fullscreen, a file dialog) lives in `src/lib/platform.ts` with
  a browser equivalent, and capabilities come from `app_info`, never guessed.
- **The server is safe by default.** No token means it binds only loopback and
  accepts only loopback `Host` names; any other address without a token is a
  startup error (exit 2). Commands take JSON only, state-changing requests and
  the WebSocket must match `Origin`, sessions are `HttpOnly` + `SameSite=Strict`.
  Keep `Referrer-Policy: same-origin` — `no-referrer` makes the sign-in form
  send `Origin: null`. A loopback name is parsed (`localhost`, `*.localhost`, a
  loopback IP), never matched by prefix — `127.x.attacker.example` is DNS
  rebinding. `/api/files` judges a path by its name before opening it (UNC,
  pipes). `lib.rs` serves connections itself: a 30 s head deadline, at most 1024
  at once, 5 s to drain on stop. `server/tests/server.rs` and
  `server/tests/hostile.rs` pin these rules.
  `--generate-token` (on in the image) is the one way to start with nothing set
  up: it makes `<data dir>/token` (0600) once, prints it once, and keeps it —
  never a server without a token on a reachable address.
- **Both front doors send one Content Security Policy.** The server's (`CSP` in
  `server/src/routes.rs`) and the desktop window's (`app.security.csp` in
  `tauri.conf.json`, never null) are the same, the desktop's `connect-src` adding only
  Tauri's IPC (`ipc:`, `http://ipc.localhost`). Scripts come only from the app — no
  inline script, no `eval` — and the built pages carry no inline `<script>`, `<style>`
  or handler: a `<style>` element would make Tauri give `style-src` a nonce, which
  switches off the `'unsafe-inline'` React's style attributes need. `tests/csp.test.mjs`
  pins it; the e2e tour fails on any violation (`tests/e2e/page.ts`).
- **A run is followed, not polled.** `Service::run` / `experiment_run::start_followed`
  give a `RunHandle` (each step, then the `RunResult`) for the same run
  `experiment_start` makes — one runner, one report. The server's `/api/run`
  and the command line both use it; a client that goes away does not stop the
  run. `signallab` speaks the interface's texts (`cli/build.rs` reads
  `src/lib/locales`), exits 0 passed / 1 failed / 2 invalid / 3 could not run,
  and its own codes need `err.<code>` texts like the engine's (the scan in
  `engine/src/error.rs` covers `cli/src`).
- **Every kind of node is in two lists.** `cli/src/catalog.rs` (what an LLM
  and `signallab nodes` read) and `cli/tests/nodes.rs` (one experiment with
  all of them, run here and on a server); both fail on a `NodeKind` they lack.
- **`signallab mcp` owns stdout.** One JSON-RPC message per line and nothing
  else; people's text goes to stderr. Every action is an engine command, as in
  the app.
- **`signallab mcp` treats a model as untrusted (ProAnima Brand `sec-ai-*`).**
  Each tool is `Reach::Reads`, `Opens` or `Changes` (`mcp_tools.rs`; its
  annotations follow, a test pins all of them), and only the readers are on
  unless `--tools` says so — a tool that is off is neither listed nor run, and
  the instructions name it. Arguments pass `mcp_schema::check` first, so a schema
  uses only the keywords it knows (a test). Text from outside — responses,
  messages, datagrams, steps, library and report text, a failure's detail —
  goes into an answer only through `mcp::fenced`, its field named in
  `untrusted`. A file a call names goes through `mcp::confined` (the data folder,
  `--files`). At most `MAX_CALLS` at once; answers and structured data are
  bounded. Every call is logged (`mcp_log`), its target an address, a name or a
  number — never a body, a header, a credential or a URL's query.
- **Where a command reaches is its `Host`'s `Egress`.** `Service::invoke_within`
  and `run_within` give a command or run a Host holding the list (`Host::within`),
  and every target and bind is checked against `host.egress()` before a lookup or
  a socket: `egress::resolve` in place of `transport::resolve`, `Egress::bind`
  before a listener, `host_port` for MQTT, `target` for WebSocket, a reqwest
  redirect policy and Digest's own hops for HTTP (`http::reach`; a refused
  redirect names only the origin). A rule matches what is written — a name by
  name rules, an address by address rules — so a name never passes by what it
  resolves to, and anything unclear is refused. Under a list, a command outside
  `WITHIN_EGRESS` is refused (`egress.unsupported`): add one there only when every
  address it reaches is checked. `signallab mcp` keeps to loopback + `--allow`
  (`mcp::allowed`; `listen` binds itself, so it checks itself); the server takes
  `allow` in `/api/invoke` and `/api/run`, which only narrows. `engine/tests/egress.rs`,
  `cli/tests/mcp.rs` and `server/tests/run.rs` pin it.
- **The firewall changes only when a person says so.** The desktop app's notice
  and `signallab firewall allow` run the system's administrator prompt
  (`firewall::allow`); the setup adds one rule per program only when installed
  for everyone (`[[firewall]]` in `setup.toml`, the notice's names; `--no-firewall`
  skips it) and its uninstaller removes them;
  a server never changes its host's firewall (`firewall.server`). Reading the
  rules goes through the firewall's COM interface, never netsh's localized text.
- **An emulator is one document everywhere.** The Emulators screen, the
  *Emulator* node (`NodeKind::Emulator { emulator }`), `signallab emulate`, MCP
  and the API all hand an `emulator::Emulator` to `emulator_rules::compile`
  (`emulator::check` outside the engine), which checks it (problems carry
  `rule`/`retained`/`response` params, shown by `describeError` as *Rule n ·
  Response n*) and the protocol modules serve it. Its matching patterns take
  parameters only (`emulator.params_only`); replies are templates
  read with `request` and parameters, never secrets. A run opens its emulators
  in `emulator_run::arm_run` before the first step, like waits: an HTTP emulator's
  server is also what *Wait for HTTP request* reads (`HttpListener` inbox; a bind
  with only waits answers 204), and an OSC/UDP emulator answers through the run's
  `Listener` on its port (`listen::Tap`), so waits there see the same datagrams.
  Two emulators of one transport cannot share a port (`check_run_binds`). An
  `Outage` is a schedule from the start, read by `Context::down_for`; what met
  it is counted as `down`, never as *no rule*. The MQTT broker keeps the
  client's rules — 3.1.1, plain TCP, clean sessions, QoS 0/1/2 — and an MQTT
  wait subscribes to it like to any broker. Starter emulators stay on
  loopback; `EMULATOR_SEED_IDS` must equal `seed()` (a test).
- **Faults are nodes, opened like waits, closed with the run.** An *Impairment*
  node's relay is opened in `netsim_run::arm_run` before the first step (its
  listen and target take parameters only) and closed when the run ends in any
  way; *Change impairment* calls `Relay::set`, which closes the phase so far
  (`Phase`, counted in the report) without rebinding; *Emulator down/up* sets
  `Emulation::force`, which `Context::down` reads before any outage schedule.
  Both name another node by id (`impair.relay_unknown`, `emulator.node_unknown`).
  Every relay decision draws from the run's seed per direction (`Leg`), so the
  same seed and traffic drop the same packets — keep it that way: no
  `thread_rng` in the relay. A relay's `protocol` is UDP or TCP; each reads only
  its own values (`ImpairProfile::for_protocol`, applied on `Relay::new` and
  `set`). Over TCP (`netsim_tcp`) a chunk is never due before the one ahead of it,
  the bandwidth limit holds the reader back past a second of queue (backpressure,
  never a drop), a reset closes both sockets with `set_zero_linger`, and a
  half-open connection keeps both open, untouched, until the relay goes — its
  connections are children of the relay's task, so a run's end closes them.
- **Credentials go only into the request.** `HttpRequest::auth` (Basic,
  Bearer, Digest) becomes an `Authorization` header in `http::builder` as the
  request is sent; frames, steps and reports carry the response, never that
  header, and a node's credentials are templated fields (`{{secret.NAME}}`,
  masked — Basic's base64 of one too, `experiment_data::derived_masks`). Digest
  answers a 401's challenge and sends again (`http::digest`, which follows
  redirects itself: the URL that asks is answered, never another origin), and
  again while the server says stale or names another nonce (`DIGEST_ROUNDS`; a
  refusal of the nonce just answered is final); a burst shares one
  `DigestMemory` — one origin, its last few nonces, each with a count that never
  repeats and a cnonce of its own, kept when a late reply meets it again — so
  one challenge serves all its requests. The RFC
  2617/7616 examples are unit tests, and the e2e fixture checks answers
  (uri included) with hashing of its own.
- **Cookies are a jar a person can see.** `cookies::CookieJar` is reqwest's
  cookie store (RFC 6265 rules) held by us: the HTTP screen's (in `Service`,
  used while *Keep cookies* is on — by the library's HTTP signals too, through
  `fireSignal` — listed by `http_cookies`; on a server, one for every page) and one per run
  (`Experiment::cookies`, default on; files before version 8 open with it off
  so they run as before). *Send now* uses none.
- **A WebSocket is one socket, one owner.** `ws::Connection::spawn` hands the
  stream to a task that alone reads and writes; sends and closes reach it by
  channel, what arrives goes to a `ws::Sink` (the screen's batch, every 100 ms;
  a run's `Inbox`, read by *Wait for WebSocket* like any wait) and to the
  Inspector under a per-second `inspect::Budget`, so a reply a millisecond after
  its request is never dropped. Dropping the last handle sends a close frame — a
  run that ends or is stopped says goodbye (`RunSockets` cleared in
  `CancelBranches`). A run's connections open when *WebSocket connect* runs (its
  URL and headers are templates, unlike waits' binds); the other three name it by
  id (`ws.connection_unknown`, `ws.not_connected`). wss:// uses reqwest's TLS
  stack (native-tls), so it trusts what https:// does.
- **Updates come only from published, signed releases.** The updater plugin
  (through the shell's `update_check`, which puts the person's `updates.channel`
  into the hub's address: `hub::update_endpoints`) asks the studio's hub first
  (`/v1/signal-lab/update/…?channel=`: the release its stable
  channel offers this install, or `204` — then it looks no further, so a pause
  or a partial rollout holds), and GitHub's `releases/latest/download/latest.json`
  only when the hub cannot be reached (docs/develop/hub.md); `tests/delivery.test.mjs`
  ties that list to `engine/src/hub.rs`. Either way it installs nothing whose
  signature fails against `plugins.updater.pubkey`; only the release workflow
  signs (`tauri.updater.conf.json` + the two `TAURI_SIGNING_*` secrets), so local
  builds need no key. The check carries `X-Install-Id`, a random UUID kept with
  the app's settings (`installId`), and the *Check once a day* tip says so.
  Installing is a person's click: `flushAll`, jobs stopped, then the installer.
  Debug builds and the tour (`SIGNALLAB_NO_UPDATE_CHECK`) never look on their own.
- **The Windows installer is ProAnima Setup** (ProAnima Brand `inst-*`), never a
  wizard of our own: `src-tauri/installer/setup.toml` is the product's manifest, and
  `proanima-setup.json` the brand commit whose `setup/` builds it — `windows-setup.mjs`
  takes that commit by `git archive`, CI checks it out with `PROANIMA_BRAND_TOKEN`. A
  change to the installer itself goes into the brand first, then the pin moves to the
  pushed commit. Schema 2: the brand gives the name and palette (`inst-brand`); the
  rest are capabilities (`inst-caps`). One file, no MSI, no NSIS: *Just for me* by
  default, *For everyone* asking for administrator rights once (`inst-scope`;
  `--silent --scope machine` for a fleet); `[path]` puts the install folder on PATH,
  `[[firewall]]` adds the notice's two rules for everyone only, `[[prereq]] webview2`
  checks the runtime (a silent run exits 4). Tauri's updater runs it as it would an NSIS
  setup (`/P /UPDATE /R /ARGS`); Setup takes `/P` for `/S` and `/R` restarts the app,
  so `latest.json`'s `windows-x86_64` is the setup (`github-release.mjs updater`,
  signed by `tauri signer sign`). Its uninstall key is `SignalLab`, never 1.x's
  `Signal Lab`: `[migrate]` finds 1.x's NSIS copy by that name (HKCU or HKLM) and its
  MSI by Tauri's upgrade code, removes it by its own means and installs in the same
  scope and folder. `tests/installer.test.mjs` runs all of that in Setup's sandbox
  (`PROANIMA_SETUP_SANDBOX`); never click through the real window to check it —
  `--shots` saves its pages.
- **Usage statistics come only from the desktop app, and only with consent.**
  `engine/src/stats.rs` posts `launch` once, then `heartbeat` every 5 minutes, to
  `hub::endpoint("events")`: the update check's install id (`stats_configure` from
  the interface; no id, nothing sent), version, `os`/`arch` as the updater's
  `{{target}}`/`{{arch}}`, channel `stable` — nothing else. A launch not taken goes
  again at the next tick; failures are silent. Nothing goes before the person's
  answer (ProAnima Brand `stat-consent`): the first launch's last card asks once
  (`Onboarding.tsx`), kept as `statistics.enabled` + `statistics.asked`, the brand's
  shared keys (`src/lib/consent.ts`, which moves 1.2's `signal-lab.stats.enabled`:
  an unticked box stays a no, its default of on is no answer). `Stats::sending_as`
  needs both `asked` and `enabled`; `engine/tests/stats.rs` pins no call before the
  answer and none after a no. The switch is in Settings → Privacy, acts at once (a
  change wakes the sender), and off drops `install_id`, so on again is a new
  install with its own launch. Under it stands the install number (`stat-number`),
  or the dropped one until the person closes its message (`stat-number-old`):
  `consent.ts` keeps that one in memory only, never in storage or a log. The shell
  starts it only where `update_checks` is true (`hub::automatic_here`: never a debug
  build or the tour); the server and the CLI never send (`tests/delivery.test.mjs`).
- **The app carries no secret for feedback.** `feedback_send` posts to the
  studio's hub (`hub::endpoint("feedback")`; `SIGNALLAB_HUB_URL`, default
  hub.proanima.net), which alone holds the mailbox's password and fixes the
  recipient; never put an SMTP password (encrypted or not) into the app or the
  repository. The engine maps the hub's codes through `feedback::refusal`
  (literals, so the error scan sees them) and checks the hub's limits first
  (they are its `src/feedback/form.rs`: change both; `src/lib/feedback.ts`
  follows the engine's, a test says so), and attached logs leave out the host
  name, its address and the user's folders (`scrub`). The tour sends to a
  fixture, never to the real hub.
- **Long-running work is a job.** Register it with `JobRegistry` so the console
  strip can list and stop it, and call `finish(id)` when it ends on its own.
- **Modules never call the Inspector directly** — publish a normalized `Frame`
  to `engine::inspect`. Capture is armed explicitly; while disarmed the publish
  path is a single atomic load. High-rate sources go through the rate gate and
  report what wasn't drawn as *"N not shown"*.
- **The languages are the brand's set.** `LOCALES` lists ProAnima Brand's
  `standard.languages` in its order, under its codes and own names (a test);
  the setting is `language` (`system` by default). Shared strings
  (`src/brand/l10n/proanima-common.<code>.json`) are copied, never reworded:
  `node scripts/brand-strings.mjs --write` sets them, a test fails otherwise.
- **`en.ts` defines the `Dict` type.** A key missing from another dictionary is
  a compile error, so `npm run build` is the translation check; `tests/i18n.test.mjs`
  adds that every language asks for the same values, has every plural form its
  rules need, and that every literal key in the code exists. Console lines store
  key + params, never finished text — that's what makes live language switching
  re-render the backlog. A count is a plural (`{n, plural, one {# x} other {# xs}}`)
  and gets the number itself, not `fmtNum(n)`; numbers and sizes go through
  `fmtNum`/`fmtBytes`, which follow the language. A language is in these places
  besides its dictionary — `LOCALES`, `flags.ts`, the CLI's `Lang` (plural rules
  and number style, tested against `Intl`), the server's `LoginText`, the
  installer's `languages` and texts (`src-tauri/installer/setup.toml`), and the documentation (`docs/<code>/`, its `TEXT` in
  `docs/.vitepress/i18n.ts`, `LANGUAGES` in `docs/.vitepress/theme/index.ts`) —
  and the tests fail on one that lacks it. Arabic reads right to
  left: write sides as inline-start/end (`margin-inline-start`, `text-align:
  start`, `inset-inline-end`), never left/right unless it is data that stays
  left to right (`styles/rtl.css`: the canvas, hex, code). See docs/develop/localization.md.
- **Every clickable thing is a real `<button>`**, sidebar nav and filter chips
  included; they need focus rings and Space/Enter. Never put a click target
  inside a `<label>`. `--text-faint` carries the 9.5px labels and is tuned to
  clear WCAG AA on all three surfaces — don't darken it.
- **Every field has a name.** A `.field` label is tied to its control
  (`htmlFor` / `id` from `useFieldIds()`, unique per mounted screen) or wraps
  it; a control without a visible label, and an icon-only button, gets an
  `aria-label`. The e2e tour fails a screen that has a nameless control.
- **Settings are one window, in the studio's order.** `SettingsDialog` shows the
  brand's sections (`standard.sections`) in its order, leaving out those with
  nothing in them (`sectionsFor`, a test against `src/brand/standard.json`); About
  is its last section, with the studio's copyright and no person's name or address.
  Shared settings use the brand's keys (`language`, `updates.auto`,
  `statistics.*`); a change applies at once, Ctrl+, opens it.
- **No explanatory captions on screen.** Labels, values, states and errors only;
  any help, shortcut or "0 = …" goes in a localized `data-tip` on the control or
  its label, shown by the one `TooltipLayer` (hover + keyboard focus, top layer,
  `aria-describedby`). Never the native `title`; `tests/tooltip.test.mjs` fails
  on `title=` and on the old caption classes. Empty states are a few words.
- **One socket, one owner.** The MQTT connection is a single task that owns the
  stream; `MqttHub` maps a job id to its command channel, so publish/subscribe
  from the UI reach it without a lock on the wire. Inbound messages are batched
  to the UI every 100 ms — a `#` scan is a firehose — and the batch reports what
  it had to shed rather than dropping it silently.
- **MQTT is 3.1.1, plain TCP, clean session, QoS 0/1/2.** Show and installation
  gear routinely uses QoS 2 for subscribe, publish *and* its last-will, so none
  of that is optional; clean sessions are why there is no offline queue to
  persist. The MQTT screen alone lets a person turn *Clean session* off (the flag
  goes to the broker as set, so a broker may replay what it kept); the node,
  waits, signals and the command line always connect clean. No MQTT 5, no TLS —
  adding either is a decision, not a detail. The
  broker emulator (`emulator_mqtt.rs`) is the other side of the same rules,
  on the same codec (`mqtt_codec`'s broker side): a client asking to keep its
  session gets a fresh one.

- **A signal is not a second send path.** `engine/signals.rs` only stores; the
  UI fires through `osc_send` / `broadcast_send` / `http_request`, so a library
  signal is byte-identical to a hand-typed one and shows up in the Inspector
  under its real source. Adding a transport means a `SignalBody` variant plus a
  branch in `fireSignal` — never a new command.
- **The library file is someone else's document.** It lives in
  `Documents/SignalLab/signals.json`, is written whole on a debounce, and a
  parse error is reported with the path rather than silently overwritten with
  the starter set. Shipped seed targets stay on loopback; a test enforces it.
  A folder is a "/" path in `group`; `folders` (version 2) keeps empty ones.
  The starter set is renamed into the interface language once, when it is
  written (`seeded`, `localizeSeed`); `SEED_IDS` must equal `seed()` (a test).
- **A sender stays tied to its signal.** HTTP, OSC and MQTT keep the id of the
  signal they were saved as or opened from; *Save* overwrites that one,
  "changed" compares `canonicalBody` (sorted keys, OSC floats as f32 — what the
  engine stores), never the raw JSON.
- **The Inspector lives in the bottom panel**, a tab next to the console, so it
  is there on every screen; it mounts on first show and then only hides, like a
  screen. Anything that shows a frame (`showFrame`) opens that tab. It is not a
  sidebar screen again.

- **Templates are resolved only by the engine.** `template.rs` is the language;
  the editor's preview calls `experiment_resolve` and *Send now* calls
  `experiment_send_node` (the runner's own `experiment_steps::execute`) instead of
  reimplementing it, so a field means the same thing everywhere. Unknown names
  are errors, never empty strings. A new templated field goes in
  `experiment_data::texts_mut` — validation, preview and execution all read it.
- **Secret values never leave the engine.** They live in the OS credential
  store on a Windows desktop (keyring is built for Windows, and macOS, which no
  release ships; the Linux desktop has no store and answers `secret.unsupported`),
  and in read-only files (`/run/secrets/signallab/<NAME>`)
  or `SIGNALLAB_SECRET_<NAME>` on a server (`engine/src/secrets.rs`); a server
  refuses to set one (`secret.read_only`). No command returns one, and while a
  run or a *Send now* uses them every string it reports is passed through
  `secrets::mask`, and Inspector frames are redacted. Tests use `MemoryStore`,
  never the real credential store.

- **The engine never builds sentences.** Every command fails with an
  `EngineError` whose `code` is the translation key `err.<code>`, with values
  in `params`, the `node` and `field` it is about, and the OS/library text in
  `detail`. Write codes as literals (`EngineError::new("wait.timeout")`,
  `Field::new("bind")`): a test scans the engine and fails if `en.ts` has no
  `err.<code>` / `field.<key>` text, or keeps one nobody uses. The UI shows any
  failure through `describeError`/`ErrorMessage` and stores the failure, not its
  text. That holds for the tool screens too (OSC, Broadcast, MQTT, …) and for
  event payloads (`job://ended`, `osc://message`, `mqtt://state`); a job's
  label is `job.<kind>` filled from `JobInfo::params` (a test in `jobs.rs`
  checks every kind has one), `label` stays English for server logs. Network
  causes reuse `transport.*` (`transport::of_io`, `net::bind_error`). What
  the Inspector decodes (summaries, verdicts) is protocol notation, not a
  sentence.
- **The introduction tour points by `data-tour`, never by class.** `TOUR_STEPS`
  (`lib/onboarding.ts`) names shell elements by their `data-tour` attribute; a missing
  or hidden one is passed over, so the tour can always be finished — never add a step
  it cannot get past. Finished or skipped sets `signal-lab.onboarding.done` (without
  storage: once a session); it opens by itself only on the first launch and from
  Settings → General, *Show the introduction tour*. The e2e tour walks it first.
- **Screens stay mounted.** `App.tsx` mounts a view on first visit and only
  hides it afterwards, so nothing typed or received is lost on a tab switch. A
  view must therefore not assume it is visible (a canvas measures 0 wide while
  hidden — see `Scope`) and must not grab global keys.
- **An output may have several wires.** Each wire past the first runs as a
  parallel branch with a copy of the variables (as Fork does); a Join waits for
  every incoming wire; End passes once, in `experiment_flow::run` after the last
  branch, and not at all if one failed. `connect()` adds, never replaces;
  `disconnect()` and an `Anchor` name one wire with `to`. A dragged wire always
  adds (`addBranch` on empty canvas); *A* / *Add next* / ＋ splice (`addAfter`).
  The same wire twice is `doc.connection_duplicate`.
- **Retry and replies are node settings, not nodes.** `Node::retry` applies to
  actions and waits (`NodeKind::retries`); the runner repeats only execution,
  emits a `retry` step per failed attempt, and Stop ends a pause by aborting the
  branch. An OSC/UDP node with `reply` sends from the listener on `reply.bind`
  (`Listener::send_to`, port 0 allowed) and waits there in the same step; its
  variable is written on Next. Both are document version 4.
- **Load is a node setting, measured, not checked.** `Node::load` (version 9)
  applies to HTTP nodes only, never with Repeat or Retry (`node.load_alone`);
  `load::check` bounds it (rates as the burst's, the whole profile within
  `RUN_LIMIT`). `load::run` renders the request once, sends it on a `Schedule` —
  each moment computed from the profile, so a late wake-up never shifts the rest;
  Poisson gaps from the run's seed — `concurrency` at a time with the run's
  cookie jar and one Digest memory, and skips what a busy worker could not send
  within `MISS_AFTER` (counted as missed). Its `LoadMetrics`, thresholds read,
  ride on the step's last event (`RunEvent::load`, passed or failed) and so in the
  report (version 6); progress is a `load` step at most once a second. A load
  leaves no response, so a check after it is `graph.needs_http`. A run is named
  by its report's file name (`experiment_compare::check_name`), never a path.
- **Repeat is a node setting; Loop is the one cycle.** `Node::repeat` applies
  to actions: the runner sends again (`experiment_flow::repeated`), rendering
  templates per send, retrying each, reporting progress at most once a second;
  jitter comes from the seed. A Loop's body (`LoopShape`: reached from Body,
  leading back) may wire back to it — validation, ordering and the editor
  (`isBackEdge`, `loopBody`) see the graph without those wires, so any other
  cycle is still an error. A body runs as one branch: no fan-out, Fork, Join,
  End or nested Loop, entered only through Body. The exit condition is read
  after each iteration and is not rendered on entry. Both are document version 5.
- **UDP receive loops survive ICMP news.** Windows reports "port unreachable"
  for an earlier send as `ConnectionReset` on the next receive (a connected
  socket elsewhere as `ConnectionRefused`); `net::udp_transient` says so, and
  every receive loop (monitor, discovery, relay, listeners) carries on. A loop
  that really cannot receive ends its job with the reason, never silently.
- **Inspector frames are numbered under the ring's lock**, so the ring is in
  number order and `drain` ships each frame once; the view also drops a frame
  it already holds (snapshot and first batch overlap).
- **A frame keeps its bytes; a batch never carries them.** `Frame::payload` keeps
  the masked payload up to `FRAME_LIMIT` (256 KiB, `kept` says how much) and a
  256-byte hex preview; `data` is `serde(skip)`, so batches stay light, and
  `inspect_payload` hands the rest out by number (binary search: the ring is in
  number order). The ring is bounded by frames and by `RING_BYTES` (64 MiB).
  *Save as signal* takes the engine's bytes, never a parsed dump, and refuses a
  frame not kept whole.
- **Waits read an `Inbox`.** A UDP `Listener` and an MQTT `Subscription`
  (`subscribe.rs`) each fill one; matching and consumption are the same.
  Subscriptions open before the first step, so their broker and topic take
  parameters only; retained replays are ignored. A matched datagram carries its
  Inspector frame number (`Datagram::frame`), reported as the step's `frame`.
- **Waits listen from the start of the run.** `listen::Listener`s are opened in
  `experiment_run::start` before the job exists (a taken port is a Run error at
  the wait), shared per bind, and dropped with the run. A wait counts datagrams
  since the latest action on its branch and consumes the one it matches.

- **The documentation is part of the change.** `docs/` is a page per subject in
  every language of the interface (`docs/develop/writing-docs.md` is the guide):
  a change users see changes its English page and every translation in the same
  commit. Pages name the interface as `[[ui:key]]` — the dictionary's text in the
  page's language, a missing key fails the build — and give every heading an
  explicit `{#id}`, the same in every language (links and F1 rely on it).
  `tests/docs.test.mjs` fails on a language missing a page, an id or a label, and
  on a reference page that lacks an API command (`Service::invoke`), an event
  (`EV`), a kind of node, a command of `signallab` or an option of the server;
  `reference/errors.md` is written from the dictionaries (`scripts/docs.mjs`).
  The site obeys the server's CSP: `scripts/docs.mjs` moves VitePress's inline
  scripts into files, and nothing in the site's config is a function (site data
  reaches the browser, and a function there would need `eval`) — the search's
  tokenizer is given to the build's MiniSearch and to the browser's separately.
  In the desktop app the documentation is a window of its own (`open_docs`) that
  shows only the app's pages — links out go to the system's browser — and cannot
  call the engine (`engine` answers only the `main` window). `open_docs` is an
  async command, as any command that builds a window must be: built in a
  synchronous one (inside WebView2's callback) it never finishes and the app
  freezes on Windows; the e2e tour's `docs` step opens it on the desktop. Every
  window takes `e2e_devtools` — WebView2 refuses a second webview whose
  arguments differ from the first's.
- **Keep `cargo test --workspace` green**: it covers the OSC codec, the
  CIDR/target resolver, socket-option paths, the capture ring, the signal
  library, an experiment run end to end, and the server's security rules.
- **Keep the e2e tour green on all four targets** (Windows/Linux × desktop/
  server). A new screen or control the tour cannot find by its label is a
  step to add in `tests/e2e/steps/` (and `STEPS` in `tour.ts`, the plan in
  `scripts/e2e.mjs`); `npm run build` type-checks the tour
  against `en.ts`, so a renamed text breaks the build, not the run.
- **The image runs unprivileged.** uid 10001, read-only root, no capabilities;
  it writes only to `/data`. Its Rust and Node versions equal
  `rust-toolchain.toml` and the Linux builder (a test checks). Broadcast,
  multicast and discovery reach the LAN only with `--network host` on Linux.

## Responsible use

Storm, Scanner and Broadcast emit real traffic at real hosts, and sweep/
broadcast reach the whole segment. Engine guard rails cap a sweep at 1024 hosts
and a beacon at 50 000 pps — guard rails, not permission. **Never commit a
default target pointing at a host we don't own.**

## Brand and themes

The look of this product comes from ProAnima Brand: https://github.com/ProAnima/proanima-brand. What is taken from it and which palettes the product offers is in `AGENTS.md`, section "Brand and themes".
