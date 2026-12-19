//! What one step does when it runs: send, check, extract, branch or wait.
//! `experiment_run` decides which step runs next and reports it; this module
//! decides what a step does with its branch's state.

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use crate::host::Host;

use super::cookies::CookieJar;
use super::emulator_match::RequestMatcher;
use super::emulator_run::{HttpListener, HttpListeners};
use super::emulator_state::Emulation;
use super::error::{EngineError, EngineResult, Field};
use super::experiment::{NodeKind, Until};
use super::experiment_actions as actions;
use super::experiment_data as data;
use super::http::HttpResponse;
use super::listen::{Inbox, Listener, Listeners, WaitOutcome};
use super::matching::{self, Datagram, Matcher, OscMatcher, UdpMatcher};
use super::netsim::Relay;
use super::response_checks::{self as response_checks, Verdict, MAX_VERDICTS};
use super::subscribe::{self, Subscription, Subscriptions};
use super::ws::{self, By, Outgoing, RunSocket, WsConfig, WsMatcher};

/// A run's WebSocket connections, by the id of the *WebSocket connect* that opened
/// each. Dropped with the run, which closes them.
pub type RunSockets = Arc<Mutex<HashMap<String, Arc<RunSocket>>>>;

/// The state a branch carries from step to step. A Join merges the states of
/// its inputs.
#[derive(Clone, Default)]
pub struct BranchContext {
    pub last_status: Option<u16>,
    pub last_response: Option<HttpResponse>,
    /// The `Origin` the request behind `last_response` sent, if it sent one:
    /// what *Check security headers* looks for echoed in CORS headers.
    pub last_origin: Option<String>,
    pub vars: BTreeMap<String, Value>,
    /// When the latest network action on this branch started. A wait counts
    /// replies from then on — from the start of the run before any action.
    pub last_action: Option<Instant>,
    /// The Loops this branch is inside, with the iterations each has completed.
    pub loops: BTreeMap<String, u32>,
}

impl BranchContext {
    /// Several branches' states as one, in the given (document) order: later
    /// responses and variables win, the earliest action counts for waits.
    pub fn merge<'a>(states: impl IntoIterator<Item = &'a BranchContext>) -> BranchContext {
        let mut merged = BranchContext::default();
        for state in states {
            if state.last_status.is_some() {
                merged.last_status = state.last_status;
            }
            if state.last_response.is_some() {
                merged.last_response = state.last_response.clone();
                merged.last_origin = state.last_origin.clone();
            }
            merged.vars.extend(state.vars.iter().map(|(name, value)| (name.clone(), value.clone())));
            merged.last_action = match (merged.last_action, state.last_action) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            merged.loops.extend(state.loops.iter().map(|(id, done)| (id.clone(), *done)));
        }
        merged
    }
}

/// What a step produced: the output to follow and what to report.
pub struct StepOutcome {
    pub port: &'static str,
    pub detail: String,
    pub message: Option<(&'static str, Value)>,
    pub written: Option<BTreeMap<String, Value>>,
    /// The Inspector frame of the message a wait matched.
    pub frame: Option<u64>,
}

impl StepOutcome {
    fn next(detail: impl Into<String>) -> Self {
        StepOutcome::on("next", detail)
    }

    fn on(port: &'static str, detail: impl Into<String>) -> Self {
        StepOutcome { port, detail: detail.into(), message: None, written: None, frame: None }
    }

    fn said(mut self, key: &'static str, params: Value) -> Self {
        self.message = Some((key, params));
        self
    }
}

/// What a step may use besides its branch's state.
pub struct StepEnv<'a> {
    pub host: &'a Host,
    /// The node this step is.
    pub node_id: &'a str,
    pub client_id: String,
    pub seed: u64,
    pub listeners: Listeners,
    /// The MQTT subscriptions of the run's *Wait for MQTT* steps.
    pub subscriptions: Subscriptions,
    /// The HTTP listeners of the run's *Wait for HTTP request* steps.
    pub http: HttpListeners,
    /// The run's impairment relays and emulators, by node id.
    pub relays: HashMap<String, Arc<Relay>>,
    pub emulators: HashMap<String, Arc<Emulation>>,
    /// The connections the run's *WebSocket connect* steps opened so far.
    pub websockets: RunSockets,
    /// The run's cookie jar, when the experiment keeps cookies between requests.
    pub cookies: Option<Arc<CookieJar>>,
    /// The node's Timeout output is connected.
    pub has_timeout: bool,
    /// A Loop's Limit output is connected.
    pub has_limit: bool,
    /// Inputs of the node (a Join reports how many it merged).
    pub inputs: usize,
    pub run_started: Instant,
    /// What a check judged, rule by rule: set by the step, passed or failed,
    /// and reported on its event.
    pub verdicts: Mutex<Option<Vec<Verdict>>>,
}

/// A Loop is reached from outside (an iteration starts) or from its body (one
/// ended): then the exit condition, when there is one, decides — Done when it
/// holds, another iteration while any are left, else Limit (or a failure when
/// Limit is not wired). Without a condition the body runs `max` times.
fn loop_step(env: &StepEnv<'_>, max: u32, until: Option<&Until>, context: &mut BranchContext) -> EngineResult<StepOutcome> {
    let id = env.node_id;
    let Some(&completed) = context.loops.get(id) else {
        context.loops.insert(id.to_string(), 0);
        return Ok(StepOutcome::on("body", format!("Iteration 1 of {max}")).said("exp.step.loopIteration", json!({ "n": 1, "max": max })));
    };
    let completed = completed + 1;
    if let Some(until) = until {
        let (holds, comparison) = data::compare(&until.value, until.op, &until.expected).map_err(|error| error.in_field(Field::new("expected")))?;
        if holds {
            context.loops.remove(id);
            return Ok(StepOutcome::on("done", comparison.text()).said("exp.step.loopDone", json!({ "n": completed })));
        }
    }
    if completed >= max {
        context.loops.remove(id);
        return match until {
            None => Ok(StepOutcome::on("done", format!("{completed} iterations")).said("exp.step.loopFinished", json!({ "n": completed }))),
            Some(_) if env.has_limit => Ok(StepOutcome::on("limit", format!("No exit after {max} iterations")).said("exp.step.loopLimit", json!({ "max": max }))),
            Some(_) => Err(EngineError::new("loop.limit").with("max", max)),
        };
    }
    context.loops.insert(id.to_string(), completed);
    let n = completed + 1;
    Ok(StepOutcome::on("body", format!("Iteration {n} of {max}")).said("exp.step.loopIteration", json!({ "n": n, "max": max })))
}

/// Checks consume the latest response on the executed path, never another branch's.
fn check_response(kind: &NodeKind, response: Option<&HttpResponse>) -> EngineResult<StepOutcome> {
    let response = response.ok_or_else(|| EngineError::new("check.no_response"))?;
    match kind {
        NodeKind::AssertBody { contains } if response.body.contains(contains.as_str()) => {}
        NodeKind::AssertBody { .. } if response.truncated => {
            return Err(EngineError::new("check.body_truncated").with("bytes", response.body_bytes));
        }
        NodeKind::AssertBody { contains } => {
            return Err(EngineError::new("check.body_missing").with("text", matching::shorten(contains)));
        }
        NodeKind::AssertHeader { name, contains } => {
            let found = response.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name.trim()));
            match found {
                Some((_, value)) if value.contains(contains.as_str()) => {}
                Some((_, value)) => {
                    return Err(EngineError::new("check.header_mismatch")
                        .with("name", name.trim())
                        .with("text", matching::shorten(contains))
                        .with("actual", matching::shorten(value)));
                }
                None => return Err(EngineError::new("check.header_missing").with("name", name.trim())),
            }
        }
        NodeKind::AssertLatency { max_ms } if response.latency_ms <= *max_ms as f64 => {}
        NodeKind::AssertLatency { max_ms } => {
            return Err(EngineError::new("check.latency_failed").with("limit", max_ms).with("actual", format!("{:.0}", response.latency_ms)));
        }
        _ => return Err(EngineError::new("run.not_a_check")),
    }
    Ok(StepOutcome::next("Check passed").said("exp.step.checked", json!({})))
}

/// One line for the timeline about a matched reply.
fn reply_summary(reply: &Value) -> String {
    if let (Some(method), Some(path)) = (reply.get("method").and_then(Value::as_str), reply.get("path").and_then(Value::as_str)) {
        return format!("{method} {path}");
    }
    match (reply.get("address").and_then(Value::as_str), reply.get("topic").and_then(Value::as_str)) {
        (Some(address), _) => {
            let args: Vec<String> = reply["args"].as_array().into_iter().flatten().map(|arg| arg.to_string()).collect();
            if args.is_empty() { address.to_string() } else { format!("{address} {}", args.join(" ")) }
        }
        (None, Some(topic)) => format!("{topic} {}", matching::shorten(reply["text"].as_str().unwrap_or_default())),
        (None, None) => matching::shorten(reply["text"].as_str().unwrap_or_default()),
    }
}

/// The matcher for a resolved wait node.
fn matcher(kind: &NodeKind) -> EngineResult<Box<dyn Matcher>> {
    match kind {
        NodeKind::WaitOsc { address, args, .. } => Ok(Box::new(OscMatcher::new(address, args)?)),
        NodeKind::WaitUdp { mode, pattern, .. } | NodeKind::WaitMqtt { mode, pattern, .. } => Ok(Box::new(UdpMatcher::new(*mode, pattern)?)),
        NodeKind::WaitWs { mode, pattern, .. } => Ok(Box::new(WsMatcher(UdpMatcher::new(*mode, pattern)?))),
        NodeKind::WaitHttp { method, path, when, .. } => Ok(Box::new(RequestMatcher::new(method, path, when)?)),
        _ => Err(EngineError::new("run.not_a_wait")),
    }
}

/// The socket this run opened for `bind`; `field` is where a wrong one is shown.
fn listener_for(listeners: &Listeners, bind: &str, field: &'static str) -> EngineResult<Arc<Listener>> {
    bind.trim()
        .parse::<SocketAddr>()
        .ok()
        .and_then(|address| listeners.get(&address).cloned())
        .ok_or_else(|| EngineError::new("wait.not_listening").with("target", bind).in_field(Field::new(field)))
}

/// What a wait listens to: one of the run's UDP sockets, MQTT subscriptions,
/// HTTP listeners or WebSocket connections.
enum Source {
    Socket(Arc<Listener>),
    Broker(Arc<Subscription>),
    Http(Arc<HttpListener>),
    Ws(Arc<RunSocket>),
}

impl Source {
    fn inbox(&self) -> &Inbox {
        match self {
            Source::Socket(listener) => listener.inbox(),
            Source::Broker(subscription) => subscription.inbox(),
            Source::Http(listener) => &listener.inbox,
            Source::Ws(socket) => &socket.sink.inbox,
        }
    }

    fn target(&self) -> String {
        match self {
            Source::Socket(listener) => listener.local().to_string(),
            Source::Broker(subscription) => subscription.broker().to_string(),
            Source::Http(listener) => listener.local.to_string(),
            Source::Ws(socket) => socket.connection.handshake.url.clone(),
        }
    }
}

/// The connection a *WebSocket connect* (`connection`, its id) opened in this run.
fn run_socket(env: &StepEnv<'_>, connection: &str) -> EngineResult<Arc<RunSocket>> {
    env.websockets
        .lock()
        .unwrap()
        .get(connection)
        .cloned()
        .ok_or_else(|| EngineError::new("ws.not_connected").with("id", connection).in_field(Field::new("connection")))
}

/// *WebSocket connect*, *send* and *close*.
async fn websocket(env: &StepEnv<'_>, kind: &NodeKind, context: &mut BranchContext) -> EngineResult<StepOutcome> {
    match kind {
        NodeKind::WsConnect { url, headers, protocols, timeout_ms } => {
            let config = WsConfig { url: url.clone(), headers: headers.clone(), protocols: protocols.clone(), timeout_ms: *timeout_ms };
            // Run again (a Loop): the old connection closes first — a device taking one
            // client at a time would refuse the new one, or drop the old one unasked.
            let previous = env.websockets.lock().unwrap().remove(env.node_id);
            if let Some(previous) = previous {
                previous.connection.close(1000, "").await;
            }
            // Before connecting: a greeting can arrive the moment the upgrade is done.
            context.last_action = Some(Instant::now());
            let socket = ws::open(env.host, &config, "experiment", None).await?;
            let handshake = socket.connection.handshake.clone();
            // Run again (a Loop), it replaces its connection; the old one closes.
            env.websockets.lock().unwrap().insert(env.node_id.to_string(), Arc::new(socket));
            Ok(match &handshake.protocol {
                Some(protocol) => StepOutcome::next(format!("{} ({protocol}) · {} ms", handshake.url, handshake.ms))
                    .said("exp.step.wsConnectedAs", json!({ "url": handshake.url, "ms": handshake.ms, "protocol": protocol })),
                None => StepOutcome::next(format!("{} · {} ms", handshake.url, handshake.ms)).said("exp.step.wsConnected", json!({ "url": handshake.url, "ms": handshake.ms })),
            })
        }
        NodeKind::WsSend { connection, text, binary } => {
            let socket = run_socket(env, connection)?;
            let message = Outgoing::of(text, *binary).map_err(|error| error.in_field(Field::new("payload")))?;
            // Answers count from the write: anything read before it is not one.
            let sent = socket.connection.send(message).await?;
            context.last_action = Some(sent.at);
            let bytes = sent.bytes;
            Ok(StepOutcome::next(format!("Sent {bytes} B")).said("exp.step.wsSent", json!({ "bytes": bytes })))
        }
        NodeKind::WsClose { connection, code, reason } => {
            // Rendered, the reason may have grown past what a close frame carries.
            ws::check_reason(reason)?;
            let socket = env.websockets.lock().unwrap().remove(connection);
            let socket = socket.ok_or_else(|| EngineError::new("ws.not_connected").with("id", connection).in_field(Field::new("connection")))?;
            let closed = socket.connection.close(*code, reason).await;
            let by = match closed.by {
                By::Client => "client",
                By::Server => "server",
                By::Lost => "lost",
            };
            Ok(StepOutcome::next(format!("Closed {} by the {by}", closed.code)).said("exp.step.wsClosed", json!({ "code": closed.code, "by": by })))
        }
        _ => Err(EngineError::new("run.not_an_action")),
    }
}

/// A matched reply: its value with the time it took since `since`, and how the
/// timeline says it.
struct Reply {
    value: Value,
    summary: String,
    from: String,
    ms: u64,
}

fn reply_of(datagram: &Datagram, mut value: Value, since: Instant) -> Reply {
    let ms = datagram.at.saturating_duration_since(since).as_millis() as u64;
    value["ms"] = ms.into();
    if let Some(topic) = &datagram.topic {
        value["topic"] = topic.clone().into();
    }
    Reply { summary: reply_summary(&value), from: datagram.from.to_string(), ms, value }
}

fn timed_out(source: &Source, timeout_ms: u64, unmatched: usize) -> EngineError {
    let error = EngineError::new("wait.timeout").with("ms", timeout_ms).with("unmatched", unmatched).with("target", source.target());
    // A full queue may have pushed the reply out; say so for diagnosis.
    match source.inbox().dropped() {
        0 => error,
        dropped => error.because(format!("listener queue full: {dropped} older datagrams dropped")),
    }
}

/// The source a wait node listens to.
fn source_of(env: &StepEnv<'_>, kind: &NodeKind) -> EngineResult<Source> {
    if let Some((host, port, topic)) = kind.subscription() {
        let key = subscribe::key(host, port, topic);
        return env.subscriptions.get(&key).cloned().map(Source::Broker).ok_or_else(|| {
            EngineError::new("wait.not_listening").with("target", format!("{} {}", key.0, key.1)).in_field(Field::new("topic"))
        });
    }
    if let NodeKind::WaitWs { connection, .. } = kind {
        return run_socket(env, connection).map(Source::Ws);
    }
    if let NodeKind::WaitHttp { bind, .. } = kind {
        let listener = bind.trim().parse::<SocketAddr>().ok().and_then(|address| env.http.get(&address).cloned());
        return listener.map(Source::Http).ok_or_else(|| EngineError::new("wait.not_listening").with("target", bind).in_field(Field::new("bind")));
    }
    let bind = kind.bind().ok_or_else(|| EngineError::new("run.not_a_wait"))?;
    listener_for(&env.listeners, bind, "bind").map(Source::Socket)
}

async fn wait(env: &StepEnv<'_>, kind: &NodeKind, context: &BranchContext) -> EngineResult<StepOutcome> {
    let (NodeKind::WaitOsc { timeout_ms, variable, .. }
    | NodeKind::WaitUdp { timeout_ms, variable, .. }
    | NodeKind::WaitMqtt { timeout_ms, variable, .. }
    | NodeKind::WaitHttp { timeout_ms, variable, .. }
    | NodeKind::WaitWs { timeout_ms, variable, .. }) = kind
    else {
        return Err(EngineError::new("run.not_a_wait"));
    };
    let matcher = matcher(kind)?;
    let source = source_of(env, kind)?;
    let since = context.last_action.unwrap_or(env.run_started);
    let outcome = source.inbox().wait(matcher.as_ref(), since, Duration::from_millis(*timeout_ms)).await?;
    if kind.is_canary() {
        return canary(&source, outcome, since, *timeout_ms);
    }
    match outcome {
        WaitOutcome::Matched(datagram, value) => {
            let Reply { value, summary, from, ms } = reply_of(&datagram, value, since);
            Ok(StepOutcome {
                port: "matched",
                detail: format!("{summary} ← {from} · {ms} ms"),
                message: Some(("exp.step.matched", json!({ "summary": summary, "from": from, "ms": ms }))),
                written: Some(BTreeMap::from([(variable.clone(), value)])),
                frame: datagram.frame,
            })
        }
        WaitOutcome::TimedOut { unmatched } if env.has_timeout => Ok(StepOutcome {
            port: "timeout",
            detail: format!("No match in {timeout_ms} ms · {unmatched} other"),
            message: Some(("exp.step.timedOut", json!({ "ms": timeout_ms, "unmatched": unmatched }))),
            written: None,
            frame: None,
        }),
        WaitOutcome::TimedOut { unmatched } => Err(timed_out(&source, *timeout_ms, unmatched)),
    }
}

/// A wait that expects no request: quiet until its timeout is passed, on Next;
/// a request that matches fails it at once, naming the request — its method,
/// path, sender and when — and the Inspector frame it is (`frame`, which the
/// timeline opens), so an SSRF or an injected call is seen where it happened.
fn canary(source: &Source, outcome: WaitOutcome, since: Instant, timeout_ms: u64) -> EngineResult<StepOutcome> {
    match outcome {
        WaitOutcome::TimedOut { unmatched } => Ok(StepOutcome::next(format!("No request in {timeout_ms} ms · {unmatched} other"))
            .said("exp.step.quiet", json!({ "ms": timeout_ms, "unmatched": unmatched }))),
        WaitOutcome::Matched(datagram, value) => {
            let Reply { value, from, ms, .. } = reply_of(&datagram, value, since);
            let error = EngineError::new("wait.unexpected")
                .with("method", value["method"].as_str().unwrap_or_default())
                .with("path", matching::shorten(value["path"].as_str().unwrap_or_default()))
                .with("from", from)
                .with("ms", ms)
                .with("target", source.target());
            Err(match datagram.frame {
                Some(frame) => error.with("frame", frame),
                None => error,
            })
        }
    }
}

/// *Check JSON schema* and *Check security headers*: the verdicts go on the
/// step's event whether it passes or fails; it fails when any verdict did.
fn check_verdicts(env: &StepEnv<'_>, kind: &NodeKind, context: &BranchContext) -> EngineResult<StepOutcome> {
    let response = context.last_response.as_ref().ok_or_else(|| EngineError::new("check.no_response"))?;
    let (mut verdicts, outcome) = match kind {
        NodeKind::AssertSchema { schema } => {
            let violations = response_checks::check_schema(schema, response)?;
            let outcome = match violations.first() {
                None => Ok(StepOutcome::next("Matches the schema").said("exp.step.schemaMatched", json!({}))),
                Some(first) => Err(EngineError::new("check.schema_failed")
                    .with("n", violations.len())
                    .with("pointer", first.params.get("pointer").map(String::as_str).unwrap_or("/"))
                    .with("keyword", first.params.get("keyword").map(String::as_str).unwrap_or_default())),
            };
            (violations, outcome)
        }
        NodeKind::AssertSecurity { rules } => {
            let verdicts = response_checks::check_security(rules, response, context.last_origin.as_deref());
            let failed = verdicts.iter().filter(|verdict| verdict.failed()).count();
            let skipped = verdicts.iter().filter(|verdict| verdict.state == response_checks::VerdictState::Skipped).count();
            let passed = verdicts.len() - failed - skipped;
            let outcome = if failed == 0 {
                Ok(StepOutcome::next(format!("{passed} passed · {skipped} not applicable")).said("exp.step.securityPassed", json!({ "n": passed, "skipped": skipped })))
            } else {
                Err(EngineError::new("check.security_failed").with("n", failed).with("rules", response_checks::failed_rules(&verdicts)))
            };
            (verdicts, outcome)
        }
        _ => return Err(EngineError::new("run.not_a_check")),
    };
    verdicts.truncate(MAX_VERDICTS);
    *env.verdicts.lock().unwrap() = Some(verdicts);
    outcome
}

/// An OSC message or datagram that expects an answer: sent from the socket the
/// run opened on the reply's bind (a device answering the sender is heard),
/// then the reply is awaited there. No reply in time fails the step, which a
/// retry can repeat.
async fn send_and_wait(env: &StepEnv<'_>, kind: &NodeKind, context: &mut BranchContext) -> EngineResult<StepOutcome> {
    let (bind, timeout_ms, variable, matcher): (&str, u64, &str, Box<dyn Matcher>) = match kind {
        NodeKind::Osc { reply: Some(reply), .. } => {
            let matcher = OscMatcher::new(&reply.address, &reply.args).map_err(|error| error.in_field(Field::new("reply_address")))?;
            (&reply.bind, reply.timeout_ms, &reply.variable, Box::new(matcher))
        }
        NodeKind::Udp { reply: Some(reply), .. } => {
            let matcher = UdpMatcher::new(reply.mode, &reply.pattern).map_err(|error| error.in_field(Field::new("reply_pattern")))?;
            (&reply.bind, reply.timeout_ms, &reply.variable, Box::new(matcher))
        }
        _ => return Err(EngineError::new("run.not_an_action")),
    };
    let listener = listener_for(&env.listeners, bind, "reply_bind")?;
    let since = Instant::now();
    context.last_action = Some(since);
    let sent = actions::send_via(env.host, &listener, kind).await?;
    match listener.wait(matcher.as_ref(), since, Duration::from_millis(timeout_ms)).await? {
        WaitOutcome::Matched(datagram, value) => {
            let Reply { value, summary, from, ms } = reply_of(&datagram, value, since);
            context.vars.insert(variable.to_string(), value.clone());
            Ok(StepOutcome {
                port: "next",
                detail: format!("{} · {summary} ← {from} · {ms} ms", sent.detail),
                message: Some(("exp.step.replied", json!({ "summary": summary, "from": from, "ms": ms }))),
                written: Some(BTreeMap::from([(variable.to_string(), value)])),
                frame: datagram.frame,
            })
        }
        WaitOutcome::TimedOut { unmatched } => Err(timed_out(&Source::Socket(listener), timeout_ms, unmatched).in_field(Field::new("reply_bind"))),
    }
}

/// Run one step whose templates are already resolved.
pub async fn execute(env: &StepEnv<'_>, kind: &NodeKind, context: &mut BranchContext) -> EngineResult<StepOutcome> {
    match kind {
        NodeKind::Start => Ok(StepOutcome::next("Started").said("exp.step.started", json!({ "seed": env.seed }))),
        NodeKind::End => Ok(StepOutcome::next("Complete").said("exp.step.complete", json!({}))),
        NodeKind::Fork => Ok(StepOutcome::next("Forked 2 branches").said("exp.step.forked", json!({}))),
        NodeKind::Join => Ok(StepOutcome::next("Synchronized branches").said("exp.step.joined", json!({ "count": env.inputs }))),
        NodeKind::Log { message } => Ok(StepOutcome::next(message.clone())),
        kind if kind.expects_reply() => send_and_wait(env, kind, context).await,
        NodeKind::WsConnect { .. } | NodeKind::WsSend { .. } | NodeKind::WsClose { .. } => websocket(env, kind, context).await,
        kind if kind.is_action() => {
            // Before sending: a reply can arrive while the send is still being reported.
            context.last_action = Some(Instant::now());
            let outcome = actions::execute(env.host, env.client_id.clone(), kind, env.cookies.clone()).await?;
            if let Some(response) = outcome.response {
                context.last_status = Some(response.status);
                context.last_response = Some(response);
                context.last_origin = match kind {
                    NodeKind::Http { request } => request.headers.iter().find(|(name, _)| name.trim().eq_ignore_ascii_case("origin")).map(|(_, value)| value.clone()),
                    _ => None,
                };
            }
            Ok(StepOutcome::next(outcome.detail))
        }
        NodeKind::Delay { ms } => {
            tokio::time::sleep(Duration::from_millis(*ms)).await;
            Ok(StepOutcome::next(format!("Waited {ms} ms")).said("exp.step.waited", json!({ "ms": ms })))
        }
        NodeKind::AssertBody { .. } | NodeKind::AssertHeader { .. } | NodeKind::AssertLatency { .. } => {
            check_response(kind, context.last_response.as_ref())
        }
        NodeKind::AssertSchema { .. } | NodeKind::AssertSecurity { .. } => check_verdicts(env, kind, context),
        NodeKind::AssertStatus { status } => match context.last_status {
            Some(actual) if actual == *status => Ok(StepOutcome::next(format!("HTTP {actual} = {status}"))),
            Some(actual) => Err(EngineError::new("check.status_failed").with("expected", status).with("actual", actual)),
            None => Err(EngineError::new("check.no_response")),
        },
        NodeKind::BranchStatus { status } => {
            let actual = context.last_status.ok_or_else(|| EngineError::new("check.no_response"))?;
            let (port, key) = if actual == *status { ("yes", "exp.step.yes") } else { ("no", "exp.step.no") };
            Ok(StepOutcome { port, detail: format!("HTTP {actual} = {status} → {port}"), message: Some((key, json!({ "status": actual }))), written: None, frame: None })
        }
        NodeKind::Extract { variable, from, expr } => {
            let value = data::extract(*from, expr, context.last_response.as_ref()).map_err(|error| error.in_field(data::extract_field(*from)))?;
            let preview = data::value_preview(&value);
            context.vars.insert(variable.clone(), value.clone());
            Ok(StepOutcome {
                port: "next",
                detail: format!("{variable} = {preview}"),
                message: Some(("exp.step.extracted", json!({ "name": variable, "value": preview }))),
                written: Some(BTreeMap::from([(variable.clone(), value)])),
                frame: None,
            })
        }
        NodeKind::AssertValue { value, op, expected } => {
            let (holds, comparison) = data::compare(value, *op, expected).map_err(|error| error.in_field(Field::new("expected")))?;
            if !holds {
                return Err(comparison.failed());
            }
            Ok(StepOutcome::next(comparison.text()).said("exp.step.compared", comparison.params()))
        }
        NodeKind::BranchValue { value, op, expected } => {
            let (holds, comparison) = data::compare(value, *op, expected).map_err(|error| error.in_field(Field::new("expected")))?;
            let (port, key) = if holds { ("yes", "exp.step.valueYes") } else { ("no", "exp.step.valueNo") };
            Ok(StepOutcome { port, detail: comparison.text(), message: Some((key, comparison.params())), written: None, frame: None })
        }
        NodeKind::Loop { max, until } => loop_step(env, *max, until.as_ref(), context),
        // It has been serving since before the first step; the flow just passes.
        NodeKind::Emulator { emulator } => {
            let (name, local) = (emulator.name.trim(), emulator.bind.trim());
            Ok(StepOutcome::next(format!("{name} on {local}")).said("exp.step.emulating", json!({ "name": name, "local": local })))
        }
        // Impairing since before the first step, too.
        NodeKind::Impairment { .. } => {
            let relay = env.relays.get(env.node_id).ok_or_else(|| EngineError::new("impair.not_running").with("id", env.node_id))?;
            if let Some(error) = relay.failed() {
                return Err(error);
            }
            // What it impairs with now: a Change impairment may have run before (a Loop).
            let (listen, target, label) = (relay.listen.to_string(), relay.target.to_string(), relay.profile().label());
            Ok(StepOutcome::next(format!("{listen} → {target}: {label}")).said("exp.step.impairing", json!({ "listen": listen, "target": target, "profile": label })))
        }
        NodeKind::ImpairmentChange { relay, profile } => {
            let running = env.relays.get(relay).ok_or_else(|| EngineError::new("impair.not_running").with("id", relay).in_field(Field::new("relay")))?;
            if let Some(error) = running.failed() {
                return Err(error.in_field(Field::new("relay")));
            }
            let before = running.profile().label();
            running.set(profile.clone());
            let label = profile.label();
            Ok(StepOutcome::next(format!("{before} → {label}")).said("exp.step.impaired", json!({ "profile": label, "before": before })))
        }
        NodeKind::EmulatorState { emulator, down, fault } => {
            let emulation = env.emulators.get(emulator).ok_or_else(|| EngineError::new("emulator.not_in_run").with("id", emulator).in_field(Field::new("emulator")))?;
            emulation.force(down.then_some(*fault));
            let name = emulation.name.clone();
            let (detail, key) = if *down { (format!("{name} down"), "exp.step.emulatorDown") } else { (format!("{name} up"), "exp.step.emulatorUp") };
            Ok(StepOutcome::next(detail).said(key, json!({ "name": name })))
        }
        kind if kind.is_wait() => {
            let outcome = wait(env, kind, context).await?;
            if let Some(written) = &outcome.written {
                context.vars.extend(written.iter().map(|(name, value)| (name.clone(), value.clone())));
            }
            Ok(outcome)
        }
        _ => Err(EngineError::new("run.not_an_action")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn response() -> HttpResponse {
        HttpResponse {
            ok: true,
            status: 200,
            status_text: "OK".into(),
            latency_ms: 100.0,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: "{\"ready\":true}".into(),
            body_bytes: 14,
            truncated: false,
            error: None,
            cause: None,
            digest: None,
            url: None,
            refused: None,
        }
    }

    fn code(result: EngineResult<StepOutcome>) -> String {
        result.err().unwrap().into_code()
    }

    #[test]
    fn response_checks_cover_boundaries_and_truncation() {
        let mut reply = response();
        let body = NodeKind::AssertBody { contains: "ready".into() };
        assert_eq!(code(check_response(&body, None)), "check.no_response");
        assert!(check_response(&body, Some(&reply)).is_ok());
        let missing = NodeKind::AssertBody { contains: "missing".into() };
        assert_eq!(code(check_response(&missing, Some(&reply))), "check.body_missing");
        reply.truncated = true;
        assert!(check_response(&body, Some(&reply)).is_ok());
        assert_eq!(code(check_response(&missing, Some(&reply))), "check.body_truncated");
        let header = |name: &str, contains: &str| NodeKind::AssertHeader { name: name.into(), contains: contains.into() };
        assert!(check_response(&header("CONTENT-type", "json"), Some(&reply)).is_ok());
        assert_eq!(code(check_response(&header("missing", ""), Some(&reply))), "check.header_missing");
        let mismatch = check_response(&header("content-type", "xml"), Some(&reply)).err().unwrap();
        assert_eq!((mismatch.code.as_str(), mismatch.params["actual"].as_str()), ("check.header_mismatch", "application/json"));
        assert!(check_response(&NodeKind::AssertLatency { max_ms: 100 }, Some(&reply)).is_ok());
        let slow = check_response(&NodeKind::AssertLatency { max_ms: 99 }, Some(&reply)).err().unwrap();
        assert_eq!((slow.params["limit"].as_str(), slow.params["actual"].as_str()), ("99", "100"));
    }

    #[test]
    fn merged_branches_keep_the_earliest_action() {
        let early = Instant::now();
        let late = early + Duration::from_millis(5);
        let a = BranchContext { last_action: Some(late), last_status: Some(200), ..Default::default() };
        let b = BranchContext { last_action: Some(early), vars: BTreeMap::from([("x".into(), json!(1))]), ..Default::default() };
        let none = BranchContext::default();
        let merged = BranchContext::merge([&a, &none, &b]);
        assert_eq!((merged.last_action, merged.last_status, merged.vars.len()), (Some(early), Some(200), 1));
        assert_eq!(BranchContext::merge([&none]).last_action, None);
    }

    fn wait_osc(bind: SocketAddr, timeout_ms: u64) -> NodeKind {
        serde_json::from_value(json!({
            "type": "wait_osc", "bind": bind.to_string(), "address": "/pong*", "timeout_ms": timeout_ms,
            "args": [{ "index": 0, "op": "eq", "value": "42" }]
        }))
        .unwrap()
    }

    async fn send_osc(to: SocketAddr, address: &str, args: &[crate::osc_codec::OscArg]) {
        let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        socket.send_to(&crate::osc_codec::encode_message(address, args), to).await.unwrap();
    }

    fn env<'a>(host: &'a Host, listeners: &Listeners, has_timeout: bool, started: Instant) -> StepEnv<'a> {
        StepEnv {
            host,
            node_id: "wait",
            client_id: "test".into(),
            seed: 0,
            listeners: listeners.clone(),
            subscriptions: Subscriptions::new(),
            http: HttpListeners::new(),
            relays: HashMap::new(),
            emulators: HashMap::new(),
            websockets: RunSockets::default(),
            cookies: None,
            has_timeout,
            has_limit: false,
            inputs: 1,
            run_started: started,
            verdicts: Mutex::new(None),
        }
    }

    /// `wait` as the old signature read, for the tests below.
    async fn wait(listeners: &Listeners, has_timeout: bool, started: Instant, kind: &NodeKind, context: &BranchContext) -> EngineResult<StepOutcome> {
        let host = Host::new(Arc::new(crate::host::NoEvents), crate::inspect::Capture::new());
        super::wait(&env(&host, listeners, has_timeout, started), kind, context).await
    }

    #[tokio::test]
    async fn a_wait_matches_the_reply_writes_it_and_follows_matched_or_timeout() {
        use crate::listen::{Listener, NoFrames};
        use crate::osc_codec::OscArg;
        let listener = Arc::new(Listener::arm("127.0.0.1:0".parse().unwrap(), Arc::new(NoFrames)).await.unwrap());
        let bind = listener.local();
        let listeners = Listeners::from([(bind, listener)]);
        let started = Instant::now();

        // A reply with the wrong argument, then the right one: only the second matches.
        send_osc(bind, "/pong", &[OscArg::Int(7)]).await;
        send_osc(bind, "/pongs", &[OscArg::Int(42), OscArg::Str("ready".into())]).await;
        let context = BranchContext::default();
        let outcome = wait(&listeners, false, started, &wait_osc(bind, 2000), &context).await.unwrap();
        assert_eq!(outcome.port, "matched");
        let reply = &outcome.written.as_ref().unwrap()["reply"];
        assert_eq!((reply["address"].as_str(), reply["args"].clone()), (Some("/pongs"), json!([42, "ready"])));
        assert!(reply["ms"].is_u64() && reply["from"].as_str().unwrap().starts_with("127.0.0.1:"));
        assert_eq!(outcome.message.unwrap().0, "exp.step.matched");

        // Nothing more arrives: Timeout when it is wired, an error naming the wait otherwise.
        let timed_out = wait(&listeners, true, started, &wait_osc(bind, 60), &context).await.unwrap();
        assert_eq!((timed_out.port, timed_out.written.is_none()), ("timeout", true));
        assert_eq!(timed_out.message.unwrap().1["unmatched"], 1, "the /pong 7 arrived and did not match");
        let failed = wait(&listeners, false, started, &wait_osc(bind, 60), &context).await.err().unwrap();
        assert_eq!((failed.code.as_str(), failed.params["ms"].as_str()), ("wait.timeout", "60"));

        // A reply from before the branch's last request does not count.
        send_osc(bind, "/pong", &[OscArg::Int(42)]).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        let after = BranchContext { last_action: Some(Instant::now()), ..Default::default() };
        assert_eq!(wait(&listeners, true, started, &wait_osc(bind, 60), &after).await.unwrap().port, "timeout");

        let elsewhere = wait(&Listeners::new(), true, started, &wait_osc(bind, 60), &after).await.err().unwrap();
        assert_eq!(elsewhere.code, "wait.not_listening");
    }

    #[test]
    fn reply_summaries_read_like_the_monitor() {
        assert_eq!(reply_summary(&json!({ "address": "/pong", "args": [42, "ok"] })), "/pong 42 \"ok\"");
        assert_eq!(reply_summary(&json!({ "address": "/pong", "args": [] })), "/pong");
        assert_eq!(reply_summary(&json!({ "text": "PONG" })), "PONG");
        assert_eq!(reply_summary(&json!({ "method": "POST", "path": "/hook", "body": "{}" })), "POST /hook");
    }
}
