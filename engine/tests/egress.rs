//! A list of allowed addresses, through the command table, against loopback:
//! what a command run `within` one reaches and what it is refused — before
//! any name is looked up — HTTP redirects and Digest's own hops checked one by
//! one, and a run that keeps to its list in every node it opens or sends from:
//! steps, waits, emulators, relays, subscriptions and connections. Addresses
//! off the list are TEST-NET-1 (192.0.2.0/24), which nothing answers.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::{json, Value};
use signal_lab_engine::egress::{Egress, LOOPBACK};
use signal_lab_engine::error::EngineError;
use signal_lab_engine::experiment::Experiment;
use signal_lab_engine::experiment_run::{Outcome, RunOptions, RunResult};
use signal_lab_engine::host::Recorder;
use signal_lab_engine::secrets::FileStore;
use signal_lab_engine::service::Failure;
use signal_lab_engine::{paths, Capture, Host, Mode, Service};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};

fn service() -> Service {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("signallab-egress-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        paths::set_data_dir(dir.clone());
        dir
    });
    Service::new(Host::new(Recorder::new(), Capture::new()), Mode::Server, Arc::new(FileStore::new(None).with_env(|_| None)))
}

fn only(rules: &[String]) -> Egress {
    Egress::only(rules).unwrap()
}

fn loopback() -> Egress {
    Egress::only(&LOOPBACK).unwrap()
}

fn udp_port() -> u16 {
    std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn tcp_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn refusal(reply: Result<Value, Failure>) -> EngineError {
    match reply {
        Err(Failure::Engine(error)) => error,
        Ok(value) => panic!("expected a refusal, got {value}"),
    }
}

/// `(code, a param)` of a refusal, for one assert.
fn said(error: &EngineError, param: &str) -> (String, String) {
    (error.code.clone(), error.params.get(param).cloned().unwrap_or_default())
}

/// Nothing arrives on `socket` for a while.
async fn silent(socket: &UdpSocket) -> bool {
    let mut buffer = [0u8; 64];
    tokio::time::timeout(Duration::from_millis(300), socket.recv_from(&mut buffer)).await.is_err()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_command_reaches_only_what_its_list_allows() {
    let service = service();
    let device = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = device.local_addr().unwrap().port();
    let mine = only(&[format!("127.0.0.1:{port}")]);

    let osc = |target: &str| json!({ "target": target, "address": "/ping", "args": [] });
    service.invoke_within("osc_send", osc(&format!("127.0.0.1:{port}")), &mine).await.unwrap();
    let mut buffer = [0u8; 64];
    tokio::time::timeout(Duration::from_secs(2), device.recv_from(&mut buffer)).await.expect("the allowed device got it").unwrap();

    // Off the list: refused as such, before the name is looked up (no `transport.dns`).
    let refused = refusal(service.invoke_within("osc_send", osc("no-such-host.invalid:9"), &mine).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "no-such-host.invalid:9".into()));
    assert_eq!(said(&refusal(service.invoke_within("osc_send", osc(&format!("127.0.0.1:{}", port + 1)), &mine).await), "target").0, "egress.refused", "another port");

    // A fan-out with one destination off the list sends to none of them.
    let emit = |mode: &str, target: String| json!({ "config": { "mode": mode, "target": target, "port": 9, "payload": { "kind": "text", "text": "x" } } });
    let refused = refusal(service.invoke_within("broadcast_send", emit("list", format!("127.0.0.1:{port}, 192.0.2.1:9")), &mine).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "192.0.2.1:9".into()));
    assert!(silent(&device).await, "nothing went out, not even to the allowed one");
    // A sweep's hosts are each an address.
    let refused = refusal(service.invoke_within("broadcast_send", emit("sweep", "10.0.0.0/30".into()), &loopback()).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "10.0.0.1:9".into()));

    let mqtt = json!({ "config": { "host": "192.0.2.1", "port": 1883, "client_id": "lab" }, "topic": "t", "payload": "p", "qos": 0, "retain": false });
    let refused = refusal(service.invoke_within("mqtt_publish_once", mqtt, &mine).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "192.0.2.1:1883".into()));

    let refused = refusal(service.invoke_within("ws_exchange", json!({ "config": { "url": "ws://192.0.2.1:9/chat" } }), &mine).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "192.0.2.1:9".into()));

    let refused = refusal(service.invoke_within("http_request", json!({ "request": { "method": "GET", "url": "https://192.0.2.1/steal?data=1" } }), &mine).await);
    assert_eq!(said(&refused, "target"), ("egress.refused".into(), "192.0.2.1:443".into()));

    // A port to listen on: on loopback, yes; on every interface, only when the list names it.
    let free = udp_port();
    let refused = refusal(service.invoke_within("osc_monitor_start", json!({ "bind": format!("0.0.0.0:{free}") }), &loopback()).await);
    assert_eq!(said(&refused, "bind"), ("egress.bind_refused".into(), format!("0.0.0.0:{free}")));
    let job = service.invoke_within("osc_monitor_start", json!({ "bind": format!("127.0.0.1:{free}") }), &loopback()).await.unwrap();
    service.invoke("job_stop", json!({ "id": job["id"] })).await.unwrap();
    let job = service.invoke_within("osc_monitor_start", json!({ "bind": format!("0.0.0.0:{free}") }), &only(&[format!("0.0.0.0:{free}")])).await.unwrap();
    service.invoke("job_stop", json!({ "id": job["id"] })).await.unwrap();

    // An emulator's port, and a reply a rule sends somewhere of its own.
    let emulator = |bind: String, to: &str| json!({ "emulator": { "name": "Device", "bind": bind, "protocol": "udp", "rules": [{ "mode": "any" }, { "mode": "any", "reply": { "kind": "text", "text": "ok" }, "to": to }] } });
    let refused = refusal(service.invoke_within("emulator_start", emulator(format!("0.0.0.0:{free}"), ""), &loopback()).await);
    assert_eq!((refused.code.as_str(), refused.field.as_ref().map(|field| field.key.as_str())), ("egress.bind_refused", Some("bind")));
    let refused = refusal(service.invoke_within("emulator_start", emulator(format!("127.0.0.1:{free}"), "192.0.2.1:9"), &loopback()).await);
    assert_eq!((refused.code.as_str(), refused.params["rule"].as_str(), refused.field.as_ref().map(|field| field.key.as_str())), ("egress.refused", "2", Some("to")));

    // Commands not made to keep to a list are refused under one, whatever they were given.
    for command in ["storm_start", "scan_start", "discovery_start", "http_burst_start", "mqtt_connect", "ws_connect", "netsim_start", "feedback_send", "secret_set"] {
        assert_eq!(said(&refusal(service.invoke_within(command, json!({}), &mine).await), "name"), ("egress.unsupported".into(), command.to_string()), "{command}");
    }
    // Without a list nothing changes: the same command reads its arguments.
    assert_eq!(refusal(service.invoke("storm_start", json!({})).await).code, "command.args_invalid");
    // An empty list allows nothing, loopback included.
    let none = Egress::only::<&str>(&[]).unwrap();
    assert_eq!(refusal(service.invoke_within("osc_send", osc(&format!("127.0.0.1:{port}")), &none).await).code, "egress.refused");
}

/// What the little HTTP servers below were asked.
#[derive(Default)]
struct Asked {
    requests: AtomicU32,
}

/// A loopback HTTP server: `answer(path, authorized)` is the response head and body.
async fn http_server(answer: impl Fn(&str, bool) -> String + Send + Sync + 'static) -> (u16, Arc<Asked>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let asked = Arc::new(Asked::default());
    let (counted, answer) = (asked.clone(), Arc::new(answer));
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else { return };
            let (counted, answer) = (counted.clone(), answer.clone());
            tokio::spawn(async move {
                let mut head = Vec::new();
                let mut buffer = [0u8; 1024];
                while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                    match socket.read(&mut buffer).await {
                        Ok(0) | Err(_) => return,
                        Ok(size) => head.extend_from_slice(&buffer[..size]),
                    }
                }
                counted.requests.fetch_add(1, Ordering::SeqCst);
                let text = String::from_utf8_lossy(&head).to_string();
                let path = text.split(' ').nth(1).unwrap_or("/").to_string();
                let authorized = text.lines().any(|line| line.to_ascii_lowercase().starts_with("authorization:"));
                let _ = socket.write_all(answer(&path, authorized).as_bytes()).await;
            });
        }
    });
    (port, asked)
}

fn moved(to: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

fn ok(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

const CHALLENGE: &str = "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Digest realm=\"lab\", nonce=\"n1\", qop=\"auth\", algorithm=MD5\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_redirect_off_the_list_is_not_followed() {
    let service = service();
    let (outside, reached) = http_server(|_, _| ok("you should not be here")).await;
    let (lab, _) = http_server(move |path, authorized| match path {
        "/hop" => moved("/go"),
        "/go" => moved(&format!("http://127.0.0.1:{outside}/landing?data=from-lab")),
        "/secure" if authorized => ok("in"),
        "/secure" => CHALLENGE.to_string(),
        _ => ok("lab"),
    })
    .await;
    let mine = only(&[format!("127.0.0.1:{lab}")]);
    let request = |path: &str, auth: Value| json!({ "request": { "method": "GET", "url": format!("http://127.0.0.1:{lab}{path}"), "auth": auth, "timeout_ms": 3000 } });
    let none = json!({ "scheme": "none" });
    let digest = json!({ "scheme": "digest", "username": "u", "password": "p" });

    for (path, auth) in [("/go", &none), ("/hop", &none), ("/go", &digest), ("/hop", &digest)] {
        let refused = refusal(service.invoke_within("http_request", request(path, auth.clone()), &mine).await);
        // The place only: never the path and query the other side put in the Location.
        assert_eq!(said(&refused, "url"), ("egress.redirect_refused".into(), format!("http://127.0.0.1:{outside}")), "{path} {auth}");
    }
    assert_eq!(reached.requests.load(Ordering::SeqCst), 0, "the server off the list was never asked");

    // Digest's second request goes where the first went: answered, under the same list.
    let answered = service.invoke_within("http_request", request("/secure", digest.clone()), &mine).await.unwrap();
    assert_eq!((answered["status"].as_u64(), answered["digest"]["challenged"].as_bool()), (Some(200), Some(true)), "{answered}");

    // Allowed, the redirect is followed to the end — by reqwest's policy and by Digest's own.
    let both = only(&[format!("127.0.0.1:{lab}"), format!("127.0.0.1:{outside}")]);
    for auth in [&none, &digest] {
        let followed = service.invoke_within("http_request", request("/hop", auth.clone()), &both).await.unwrap();
        assert_eq!((followed["status"].as_u64(), followed["body"].as_str()), (Some(200), Some("you should not be here")), "{auth}");
    }
    assert_eq!(reached.requests.load(Ordering::SeqCst), 2);
    // Without a list, as before.
    let free = service.invoke("http_request", request("/go", none)).await.unwrap();
    assert_eq!(free["status"].as_u64(), Some(200));
}

fn node(id: &str, x: f64, kind: Value) -> Value {
    let mut value = kind;
    value["id"] = json!(id);
    value["x"] = json!(x);
    value["y"] = json!(0);
    value
}

/// Start, the nodes in a row, End.
fn chain(nodes: Vec<Value>) -> Experiment {
    let mut all = vec![node("start", 0.0, json!({ "type": "start" }))];
    all.extend(nodes);
    all.push(node("end", 900.0, json!({ "type": "end" })));
    let port = |node: &Value| if node["type"].as_str().is_some_and(|kind| kind.starts_with("wait_")) { "matched" } else { "next" };
    let edges: Vec<Value> = all.windows(2).map(|pair| json!({ "from": pair[0]["id"], "to": pair[1]["id"], "port": port(&pair[0]) })).collect();
    serde_json::from_value(json!({ "version": 10, "name": "Egress", "params": [], "profiles": [], "profile": null, "seed": 1, "nodes": all, "edges": edges })).unwrap()
}

async fn run_within(service: &Service, doc: Experiment, egress: &Egress) -> Result<RunResult, EngineError> {
    let handle = service.run_within(doc, RunOptions { limit: Some(Duration::from_secs(20)), ..Default::default() }, egress).await?;
    Ok(handle.finished().await)
}

/// `(code, node, field)` of what stopped a run.
fn stopped_at(error: &EngineError) -> (String, Option<String>, Option<String>) {
    (error.code.clone(), error.node.clone(), error.field.as_ref().map(|field| field.key.clone()))
}

fn triple(code: &str, node: &str, field: &str) -> (String, Option<String>, Option<String>) {
    (code.into(), Some(node.into()), Some(field.into()))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_keeps_to_its_list_in_every_node() {
    let service = service();

    // On loopback, a run goes as it would: an emulator answers, a send reaches it.
    let device = udp_port();
    let fine = chain(vec![
        node("device", 100.0, json!({ "type": "emulator", "emulator": { "name": "Device", "bind": format!("127.0.0.1:{device}"), "protocol": "udp", "rules": [{ "mode": "any" }] } })),
        node("send", 200.0, json!({ "type": "udp", "target": format!("localhost:{device}"), "text": "hi" })),
        node("settle", 300.0, json!({ "type": "delay", "ms": 100 })),
    ]);
    let result = run_within(&service, fine, &loopback()).await.unwrap();
    assert_eq!(result.outcome, Outcome::Passed, "{:?}", result.error);
    assert_eq!(serde_json::to_value(&result.emulators[0].counts).unwrap()["total"], 1);

    // Steps: refused where they would send, the run failed there.
    let (lab, _) = http_server(|_, _| moved("http://192.0.2.1/landing")).await;
    for (kind, field) in [
        (json!({ "type": "udp", "target": "192.0.2.1:9", "text": "x" }), "target"),
        (json!({ "type": "osc", "target": "192.0.2.1:9", "address": "/x", "args": [] }), "target"),
        (json!({ "type": "tcp", "host": "192.0.2.1", "port": 9, "payload": "x", "timeout_ms": 1000 }), "host"),
        (json!({ "type": "mqtt", "host": "192.0.2.1", "port": 1883, "topic": "t", "payload": "x", "qos": 0, "retain": false }), "broker"),
        (json!({ "type": "http", "request": { "method": "GET", "url": "http://192.0.2.1/", "timeout_ms": 1000 } }), "url"),
        (json!({ "type": "ws_connect", "url": "ws://192.0.2.1:9/", "timeout_ms": 1000 }), "url"),
    ] {
        let result = run_within(&service, chain(vec![node("step", 100.0, kind.clone())]), &loopback()).await.unwrap();
        assert_eq!(result.outcome, Outcome::Failed, "{kind}");
        assert_eq!(stopped_at(result.error.as_ref().unwrap()), triple("egress.refused", "step", field), "{kind}");
    }
    let redirected = chain(vec![node("step", 100.0, json!({ "type": "http", "request": { "method": "GET", "url": format!("http://127.0.0.1:{lab}/"), "timeout_ms": 2000 } }))]);
    let result = run_within(&service, redirected, &loopback()).await.unwrap();
    assert_eq!(stopped_at(result.error.as_ref().unwrap()), triple("egress.redirect_refused", "step", "url"));

    // What a run opens before its first step: refused before it starts.
    let free = udp_port();
    for (kind, code, field) in [
        (json!({ "type": "wait_udp", "bind": format!("0.0.0.0:{free}"), "mode": "any", "timeout_ms": 100 }), "egress.bind_refused", "bind"),
        (json!({ "type": "emulator", "emulator": { "name": "E", "bind": format!("0.0.0.0:{free}"), "protocol": "udp", "rules": [{ "mode": "any" }] } }), "egress.bind_refused", "bind"),
        (json!({ "type": "emulator", "emulator": { "name": "E", "bind": format!("127.0.0.1:{free}"), "protocol": "udp", "rules": [{ "mode": "any", "reply": { "kind": "text", "text": "x" }, "to": "192.0.2.1:9" }] } }), "egress.refused", "to"),
        (json!({ "type": "emulator", "emulator": { "name": "E", "bind": format!("0.0.0.0:{}", tcp_port()), "protocol": "http" } }), "egress.bind_refused", "bind"),
        (json!({ "type": "wait_http", "bind": format!("0.0.0.0:{}", tcp_port()), "timeout_ms": 100 }), "egress.bind_refused", "bind"),
        (json!({ "type": "impairment", "listen": format!("0.0.0.0:{free}"), "target": format!("127.0.0.1:{device}"), "profile": { "name": "lan" } }), "egress.bind_refused", "listen"),
        (json!({ "type": "impairment", "listen": format!("127.0.0.1:{free}"), "target": "192.0.2.1:9", "profile": { "name": "lan" } }), "egress.refused", "target"),
        (json!({ "type": "wait_mqtt", "host": "192.0.2.1", "port": 1883, "topic": "t", "timeout_ms": 100 }), "egress.refused", "broker"),
    ] {
        let error = run_within(&service, chain(vec![node("node", 100.0, kind.clone())]), &loopback()).await.err().unwrap_or_else(|| panic!("{kind} started"));
        assert_eq!(stopped_at(&error), triple(code, "node", field), "{kind}");
    }
    // A reply sent from a port of its own: that port is a bind too.
    let reply = json!({ "type": "udp", "target": format!("127.0.0.1:{device}"), "text": "x", "reply": { "bind": format!("0.0.0.0:{free}"), "mode": "any", "timeout_ms": 100 } });
    let error = run_within(&service, chain(vec![node("node", 100.0, reply)]), &loopback()).await.err().unwrap();
    assert_eq!(stopped_at(&error), triple("egress.bind_refused", "node", "reply_bind"));
}
