//! API security checks in a run, end to end over loopback: the canary wait
//! that must hear nothing, the JSON schema check, the security headers check,
//! and the three starter templates built on them — against small stand-in
//! APIs written here, one that behaves and one that does not.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::{json, Value};
use signal_lab_engine::experiment::Experiment;
use signal_lab_engine::experiment_run::{Outcome, RunEvent, RunOptions, RunResult};
use signal_lab_engine::host::Recorder;
use signal_lab_engine::response_checks::VerdictState;
use signal_lab_engine::secrets::FileStore;
use signal_lab_engine::{paths, Capture, Host, Mode, Service};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn scratch_data_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("signallab-api-checks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        paths::set_data_dir(dir.clone());
        paths::data_dir()
    })
    .clone()
}

/// The tokens the access matrix's roles send, as a server reads them.
const ADMIN_TOKEN: &str = "admin-token-7f3a";
const USER_TOKEN: &str = "user-token-91c2";

fn service() -> Service {
    scratch_data_dir();
    let host = Host::new(Recorder::new(), Capture::new());
    let store = FileStore::new(None).with_env(|key| match key {
        "SIGNALLAB_SECRET_ADMIN_TOKEN" => Some(ADMIN_TOKEN.to_string()),
        "SIGNALLAB_SECRET_USER_TOKEN" => Some(USER_TOKEN.to_string()),
        _ => None,
    });
    Service::new(host, Mode::Server, Arc::new(store))
}

fn tcp_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn node(id: &str, x: f64, kind: Value) -> Value {
    let mut value = kind;
    value["id"] = json!(id);
    value["x"] = json!(x);
    value["y"] = json!(0);
    value
}

/// Nodes in a line, each wired to the next on its first output.
fn chain(name: &str, nodes: Vec<Value>) -> Experiment {
    let edges: Vec<Value> = nodes.windows(2).map(|pair| json!({ "from": pair[0]["id"], "to": pair[1]["id"], "port": "next" })).collect();
    serde_json::from_value(json!({ "version": 10, "name": name, "params": [], "profiles": [], "profile": null, "seed": 5, "nodes": nodes, "edges": edges })).unwrap()
}

async fn run(service: &Service, doc: Experiment) -> RunResult {
    let handle = service.run(doc, RunOptions { limit: Some(Duration::from_secs(30)), ..Default::default() }).await.unwrap();
    handle.finished().await
}

fn failure(result: &RunResult) -> String {
    format!("{:?} {:#?}", result.error, result.steps.iter().filter(|step| step.state == "failed").collect::<Vec<_>>())
}

fn step<'a>(result: &'a RunResult, id: &str) -> &'a RunEvent {
    result.steps.iter().rev().find(|step| step.node_id == id && step.state != "running").unwrap_or_else(|| panic!("no step for {id}: {}", failure(result)))
}

fn get(url: String, headers: Value) -> Value {
    json!({ "type": "http", "request": { "method": "GET", "url": url, "headers": headers, "body": null, "timeout_ms": 3000 } })
}

// ---- A stand-in API ---------------------------------------------------------------

struct Request {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: String,
}

struct Response {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: String,
}

impl Response {
    fn new(status: u16, body: &str) -> Self {
        Response { status, headers: vec![("Content-Type", "application/json".into())], body: body.into() }
    }

    fn header(mut self, name: &'static str, value: &str) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

type Handler = Arc<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;

/// An HTTP/1.1 server on a loopback port, one request per connection, until the test ends.
async fn serve(handler: Handler) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let handler = handler.clone();
            tokio::spawn(async move {
                let mut bytes = Vec::new();
                let mut chunk = [0u8; 4096];
                let head_end = loop {
                    let n = stream.read(&mut chunk).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    bytes.extend_from_slice(&chunk[..n]);
                    if let Some(at) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
                        break at + 4;
                    }
                };
                let head = String::from_utf8_lossy(&bytes[..head_end]).into_owned();
                let mut lines = head.split("\r\n");
                let mut first = lines.next().unwrap_or_default().split(' ');
                let (method, path) = (first.next().unwrap_or_default().to_string(), first.next().unwrap_or_default().to_string());
                let headers: BTreeMap<String, String> = lines.filter_map(|line| line.split_once(':')).map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string())).collect();
                let length: usize = headers.get("content-length").and_then(|value| value.parse().ok()).unwrap_or(0);
                while bytes.len() < head_end + length {
                    let n = stream.read(&mut chunk).await.unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    bytes.extend_from_slice(&chunk[..n]);
                }
                let body = String::from_utf8_lossy(&bytes[head_end..]).into_owned();
                let response = handler(Request { method, path, headers, body }).await;
                let mut text = format!("HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n", response.status, response.body.len());
                for (name, value) in &response.headers {
                    text.push_str(&format!("{name}: {value}\r\n"));
                }
                text.push_str("\r\n");
                text.push_str(&response.body);
                let _ = stream.write_all(text.as_bytes()).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    format!("http://{address}")
}

fn handler(answer: impl Fn(Request) -> Response + Send + Sync + 'static) -> Handler {
    let answer = Arc::new(answer);
    Arc::new(move |request| {
        let answer = answer.clone();
        Box::pin(async move { answer(request) })
    })
}

// ---- The canary -------------------------------------------------------------------

/// Silence passes; the request the canary is there for fails the step, which
/// names it and the Inspector frame it arrived in.
#[tokio::test]
async fn a_canary_passes_on_silence_and_fails_on_the_request_it_catches() {
    let service = service();
    service.invoke("inspect_set_enabled", json!({ "enabled": true })).await.unwrap();
    let port = tcp_port();
    let canary = || json!({ "type": "wait_http", "bind": format!("127.0.0.1:{port}"), "method": "ANY", "path": "/*", "when": [], "timeout_ms": 300, "variable": "request", "expect": "none" });

    let quiet = run(&service, chain("Quiet", vec![node("start", 0.0, json!({ "type": "start" })), node("canary", 200.0, canary()), node("end", 400.0, json!({ "type": "end" }))])).await;
    assert_eq!(quiet.outcome, Outcome::Passed, "{}", failure(&quiet));
    let heard = step(&quiet, "canary");
    assert_eq!((heard.message_key, heard.message_params["ms"].as_u64()), (Some("exp.step.quiet"), Some(300)));
    assert!(heard.vars.is_none(), "a canary writes no variable");

    let reached = run(&service, chain("Reached", vec![
        node("start", 0.0, json!({ "type": "start" })),
        node("fetch", 200.0, get(format!("http://127.0.0.1:{port}/latest/meta-data/?role=x"), json!([]))),
        node("canary", 400.0, canary()),
        node("end", 600.0, json!({ "type": "end" })),
    ])).await;
    assert_eq!(reached.outcome, Outcome::Failed);
    let error = reached.error.as_ref().unwrap();
    assert_eq!((error.code.as_str(), error.node.as_deref()), ("wait.unexpected", Some("canary")));
    assert_eq!((error.params["method"].as_str(), error.params["path"].as_str()), ("GET", "/latest/meta-data/"));
    let failed = step(&reached, "canary");
    assert!(failed.frame.is_some(), "the request's Inspector frame is on the step: {failed:?}");
    assert!(reached.steps.iter().all(|step| step.node_id != "end"), "End is never reached");
}

/// A retry would consume the caught request and then pass: refused before the run.
#[tokio::test]
async fn a_canary_cannot_retry() {
    let service = service();
    let mut canary = json!({ "type": "wait_http", "bind": format!("127.0.0.1:{}", tcp_port()), "method": "ANY", "path": "/*", "when": [], "timeout_ms": 300, "variable": "request", "expect": "none" });
    canary["retry"] = json!({ "attempts": 2, "delay_ms": 100 });
    let doc = chain("Retried canary", vec![node("start", 0.0, json!({ "type": "start" })), node("canary", 200.0, canary), node("end", 400.0, json!({ "type": "end" }))]);
    let refused = service.run(doc, RunOptions::default()).await.err().expect("refused");
    assert_eq!((refused.code.as_str(), refused.node.as_deref(), refused.field.as_ref().map(|field| field.key.as_str())), ("node.retry_canary", Some("canary"), Some("retry")));
}

// ---- Schema and security headers --------------------------------------------------

/// An API that says too much: an extra field, a cookie without flags, no CSP,
/// and any Origin echoed back with credentials.
fn leaky(request: Request) -> Response {
    let origin = request.headers.get("origin").cloned().unwrap_or_default();
    Response::new(200, r#"{"id":7,"name":"Ada","password_hash":"$2b$12$secret"}"#)
        .header("X-Content-Type-Options", "nosniff")
        .header("Set-Cookie", "sid=abc123; Path=/")
        .header("Access-Control-Allow-Origin", &origin)
        .header("Access-Control-Allow-Credentials", "true")
}

/// The same API with its headers in order.
fn careful(_: Request) -> Response {
    Response::new(200, r#"{"id":7,"name":"Ada"}"#)
        .header("X-Content-Type-Options", "nosniff")
        .header("Content-Security-Policy", "default-src 'none'")
        .header("Set-Cookie", "sid=abc123; Path=/; Secure; HttpOnly; SameSite=Lax")
        .header("Access-Control-Allow-Origin", "https://app.example")
        .header("Access-Control-Allow-Credentials", "true")
}

fn checks(api: &str) -> Experiment {
    chain("Checks", vec![
        node("start", 0.0, json!({ "type": "start" })),
        node("me", 200.0, get(format!("{api}/me"), json!([["Origin", "https://attacker.example"]]))),
        node("shape", 400.0, json!({ "type": "assert_schema", "schema": {
            "type": "object", "required": ["id", "name"], "additionalProperties": false,
            "properties": { "id": { "type": "integer" }, "name": { "type": "string" } }
        } })),
        node("headers", 600.0, json!({ "type": "assert_security" })),
        node("end", 800.0, json!({ "type": "end" })),
    ])
}

#[tokio::test]
async fn a_response_that_says_too_much_fails_with_each_verdict_on_its_step() {
    let service = service();
    let api = serve(handler(leaky)).await;
    let result = run(&service, checks(&api)).await;
    assert_eq!(result.outcome, Outcome::Failed);
    let error = result.error.as_ref().unwrap();
    assert_eq!((error.code.as_str(), error.params["n"].as_str(), error.params["pointer"].as_str()), ("check.schema_failed", "1", "/password_hash"));
    let shape = step(&result, "shape");
    let verdicts = shape.verdicts.as_ref().unwrap();
    assert_eq!((verdicts.len(), verdicts[0].reason.as_str(), verdicts[0].params["keyword"].as_str()), (1, "additional", "additionalProperties"));

    // The same response, headers only.
    let mut doc = checks(&api);
    doc.nodes.retain(|node| node.id != "shape");
    doc.edges.retain(|edge| edge.from != "shape" && edge.to != "shape");
    doc.edges.push(serde_json::from_value(json!({ "from": "me", "to": "headers", "port": "next" })).unwrap());
    let result = run(&service, doc).await;
    let error = result.error.as_ref().unwrap();
    assert_eq!((error.code.as_str(), error.params["n"].as_str(), error.params["rules"].as_str()), ("check.security_failed", "3", "csp, cors, cookies"));
    let judged: Vec<(&str, VerdictState, &str)> = step(&result, "headers").verdicts.as_ref().unwrap().iter().map(|verdict| (verdict.rule.as_str(), verdict.state, verdict.reason.as_str())).collect();
    assert_eq!(judged, [
        ("hsts", VerdictState::Skipped, "not_https"),
        ("nosniff", VerdictState::Passed, "ok"),
        ("csp", VerdictState::Failed, "missing"),
        ("cors", VerdictState::Failed, "echoed"),
        ("cookies", VerdictState::Failed, "flags"),
    ]);
    // The report keeps the verdicts, and never a cookie's value.
    let report = std::fs::read_to_string(result.report_path.as_ref().unwrap()).unwrap();
    let parsed: Value = serde_json::from_str(&report).unwrap();
    let headers = parsed["steps"].as_array().unwrap().iter().find(|step| step["node_id"] == "headers" && step["state"] == "failed").unwrap();
    assert_eq!(headers["verdicts"][3]["params"]["origin"], "https://attacker.example");
    assert_eq!(headers["verdicts"][4]["params"]["missing"], "Secure, HttpOnly, SameSite");
    assert!(!report.contains("abc123"), "a cookie's value is never read");
}

#[tokio::test]
async fn a_careful_response_passes_both_checks() {
    let service = service();
    let api = serve(handler(careful)).await;
    let result = run(&service, checks(&api)).await;
    assert_eq!(result.outcome, Outcome::Passed, "{}", failure(&result));
    assert_eq!(step(&result, "shape").message_key, Some("exp.step.schemaMatched"));
    let headers = step(&result, "headers");
    assert_eq!((headers.message_key, headers.message_params["n"].as_u64(), headers.message_params["skipped"].as_u64()), (Some("exp.step.securityPassed"), Some(4), Some(1)));
}

/// CORS reads the Origin the request before it sent; with none it is not tried.
#[tokio::test]
async fn cors_without_an_origin_is_skipped_not_passed() {
    let service = service();
    let api = serve(handler(leaky)).await;
    let doc = chain("No origin", vec![
        node("start", 0.0, json!({ "type": "start" })),
        node("me", 200.0, get(format!("{api}/me"), json!([]))),
        node("headers", 400.0, json!({ "type": "assert_security", "rules": ["cors"] })),
        node("end", 600.0, json!({ "type": "end" })),
    ]);
    let result = run(&service, doc).await;
    assert_eq!(result.outcome, Outcome::Passed, "{}", failure(&result));
    let verdicts = step(&result, "headers").verdicts.clone().unwrap();
    assert_eq!((verdicts.len(), verdicts[0].state, verdicts[0].reason.as_str()), (1, VerdictState::Skipped, "no_origin"));
}

// ---- The starter templates --------------------------------------------------------

fn template(text: &str, replacements: &[(&str, &str)]) -> Experiment {
    let text = replacements.iter().fold(text.to_string(), |text, (from, to)| text.replace(from, to));
    signal_lab_engine::experiment_files::parse(&text).unwrap()
}

/// An API that fetches whatever URL it is given (SSRF), or one that refuses to.
fn fetcher(fetches: bool) -> Handler {
    Arc::new(move |request: Request| {
        Box::pin(async move {
            if request.method != "POST" || request.path != "/fetch" {
                return Response::new(404, "{}");
            }
            if !fetches {
                return Response::new(400, r#"{"error":"url not allowed"}"#);
            }
            let url = serde_json::from_str::<Value>(&request.body).ok().and_then(|body| body["url"].as_str().map(str::to_string)).unwrap_or_default();
            match reqwest::get(&url).await {
                Ok(fetched) => Response::new(200, &fetched.text().await.unwrap_or_default()),
                Err(_) => Response::new(502, "{}"),
            }
        })
    })
}

#[tokio::test]
async fn the_ssrf_canary_template_catches_an_api_that_fetches_what_it_is_told() {
    let service = service();
    let text = include_str!("../../experiments/templates/ssrf-canary.json");
    for fetches in [true, false] {
        let api = serve(fetcher(fetches)).await;
        let canary = format!("127.0.0.1:{}", tcp_port());
        let result = run(&service, template(text, &[("http://127.0.0.1:8080", &api), ("127.0.0.1:18199", &canary)])).await;
        if fetches {
            assert_eq!(result.outcome, Outcome::Failed, "an API that fetched the canary fails the run");
            let error = result.error.as_ref().unwrap();
            assert_eq!((error.code.as_str(), error.params["path"].as_str()), ("wait.unexpected", "/latest/meta-data/"));
            assert_eq!(result.emulators[0].counts.total, 1, "the emulated metadata answered it");
        } else {
            assert_eq!(result.outcome, Outcome::Passed, "{}", failure(&result));
        }
    }
}

/// Each role's status from the API: as expected passes, a guest let in fails.
#[tokio::test]
async fn the_access_matrix_template_tells_each_role_its_status() {
    let service = service();
    let text = include_str!("../../experiments/templates/access-matrix.json");
    for guest_let_in in [false, true] {
        let api = serve(handler(move |request: Request| {
            let token = request.headers.get("authorization").and_then(|value| value.strip_prefix("Bearer ")).unwrap_or_default().to_string();
            match token.as_str() {
                ADMIN_TOKEN | USER_TOKEN => Response::new(200, "[]"),
                _ if guest_let_in => Response::new(200, "[]"),
                _ => Response::new(401, "{}"),
            }
        }))
        .await;
        let result = run(&service, template(text, &[("http://127.0.0.1:8080", &api)])).await;
        if guest_let_in {
            assert_eq!(result.outcome, Outcome::Failed);
            let error = result.error.as_ref().unwrap();
            assert_eq!((error.code.as_str(), error.node.as_deref()), ("check.value_failed", Some("guest_expected")));
        } else {
            assert_eq!(result.outcome, Outcome::Passed, "{}", failure(&result));
        }
        let report = std::fs::read_to_string(result.report_path.as_ref().unwrap()).unwrap();
        assert!(!report.contains(ADMIN_TOKEN) && !report.contains(USER_TOKEN), "the roles' tokens never reach the report");
    }
}

#[tokio::test]
async fn the_rate_limit_template_sees_429_with_retry_after() {
    let service = service();
    let port = tcp_port();
    let text = include_str!("../../experiments/templates/rate-limit.json");
    let result = run(&service, template(text, &[("127.0.0.1:18120", &format!("127.0.0.1:{port}"))])).await;
    assert_eq!(result.outcome, Outcome::Passed, "{}", failure(&result));
    let load = step(&result, "burst").load.as_ref().unwrap();
    assert_eq!(load.statuses.get("200").copied(), Some(5), "five allowed: {:?}", load.statuses);
    assert!(load.statuses.get("429").copied().unwrap_or(0) > 0, "the rest refused: {:?}", load.statuses);
    assert_eq!(step(&result, "retry_after").vars.as_ref().unwrap()["retry_after"], json!("30"));
}
