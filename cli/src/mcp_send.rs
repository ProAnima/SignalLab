//! The tools that put one message on the network — send_osc, send_udp,
//! send_http, send_mqtt — and `listen`, which shows what arrives on a port.

use std::time::{Duration, Instant};

use serde_json::{json, Value};
use signal_lab_engine::error::EngineError;
use signal_lab_engine::experiment;
use signal_lab_engine::http::HttpResponse;
use signal_lab_engine::osc_codec::{decode_packet, OscArg};
use signal_lab_engine::signals::RawPayload;

use crate::fail::{Exit, Failure};
use crate::mcp::{fenced, Answer, State};
use crate::params;
use crate::send::{datagram, hex_bytes, mqtt_publish, response_failure};

/// The longest response body or capture handed to the model.
pub(crate) const MAX_TEXT: usize = 16 * 1024;
/// Listening is bounded: a tool call should come back while the model waits.
const MAX_LISTEN: Duration = Duration::from_secs(60);
/// Of each datagram `listen` returns: its text, and its first bytes as hex.
const DATAGRAM_TEXT: usize = 1024;
const DATAGRAM_HEX: usize = 256;
/// What all of `listen`'s datagrams may carry; past it, each is only its time, sender and size.
const LISTEN_DATA: usize = 256 * 1024;

/// OSC arguments as JSON: numbers, strings, booleans, null, or {type, value}.
fn osc_args(given: &Value) -> Result<Vec<OscArg>, String> {
    let Some(items) = given.as_array() else {
        return if given.is_null() { Ok(Vec::new()) } else { Err("args is an array".into()) };
    };
    items
        .iter()
        .map(|item| match item {
            Value::Bool(flag) => Ok(OscArg::Bool(*flag)),
            Value::Null => Ok(OscArg::Nil),
            Value::String(text) => Ok(OscArg::Str(text.clone())),
            Value::Number(number) => match number.as_i64() {
                Some(int) => Ok(i32::try_from(int).map(OscArg::Int).unwrap_or(OscArg::Long(int))),
                None => Ok(OscArg::Float(number.as_f64().unwrap_or_default() as f32)),
            },
            Value::Object(_) => serde_json::from_value(item.clone()).map_err(|error| format!("{item} is not an OSC argument: {error}")),
            Value::Array(_) => Err(format!("{item} is not an OSC argument")),
        })
        .collect()
}

pub(crate) fn text_arg<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, Answer> {
    arguments[name].as_str().filter(|text| !text.trim().is_empty()).ok_or_else(|| Answer::wrong(format!("{name} is required")))
}

pub(crate) async fn send_osc(state: &State, arguments: &Value) -> Answer {
    let (target, address) = match (text_arg(arguments, "target"), text_arg(arguments, "address")) {
        (Ok(target), Ok(address)) => (target, address),
        (Err(answer), _) | (_, Err(answer)) => return answer,
    };
    let args = match osc_args(&arguments["args"]) {
        Ok(args) => args,
        Err(text) => return Answer::wrong(text),
    };
    match state.engine.invoke("osc_send", json!({ "target": target, "address": address, "args": args })).await {
        Ok(bytes) => Answer::ok(
            state.ctx.texts.t("log.oscSent", &params! { "address" => address, "bytes" => bytes.as_u64().unwrap_or_default(), "target" => target }),
            json!({ "sent": true, "bytes": bytes }),
        ),
        Err(failure) => Answer::failed(state, &failure),
    }
}

pub(crate) async fn udp_send(state: &State, target: &str, payload: &RawPayload) -> Result<Value, Failure> {
    let result = state.engine.invoke("broadcast_send", datagram(target, payload)).await?;
    if result["errors"].as_u64().unwrap_or_default() > 0 {
        let error = serde_json::from_value::<EngineError>(result["error"].clone()).unwrap_or_else(|_| EngineError::new("transport.failed").with("target", target));
        return Err(Failure::sending(error));
    }
    Ok(result)
}

pub(crate) async fn send_udp(state: &State, arguments: &Value) -> Answer {
    let target = match text_arg(arguments, "target") {
        Ok(target) => target,
        Err(answer) => return answer,
    };
    let payload = match (arguments["text"].as_str(), arguments["hex"].as_str()) {
        (Some(text), None) => RawPayload::Text { text: text.into() },
        (None, Some(hex)) if hex_bytes(hex).is_some() => RawPayload::Hex { hex: hex.into() },
        (None, Some(hex)) => return Answer::wrong(format!("{hex} is not pairs of hex digits")),
        _ => return Answer::wrong("Give text or hex, one of them"),
    };
    match udp_send(state, target, &payload).await {
        Ok(result) => Answer::ok(state.ctx.texts.t("cli.sentUdp", &params! { "target" => target, "bytes" => result["bytes"].as_u64().unwrap_or_default() }), json!({ "sent": true, "result": result })),
        Err(failure) => Answer::failed(state, &failure),
    }
}

/// At most `MAX_TEXT` bytes of `text`, on a character boundary, said when cut.
pub(crate) fn clip(text: &str) -> String {
    clip_to(text, MAX_TEXT)
}

/// At most `max` bytes of `text`, on a character boundary, said when cut.
pub(crate) fn clip_to(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n… ({} more bytes)", &text[..end], text.len() - end)
}

pub(crate) async fn http(state: &State, request: Value, url: &str) -> Result<HttpResponse, Failure> {
    let value = state.engine.invoke("http_request", json!({ "request": request })).await?;
    let response: HttpResponse = serde_json::from_value(value).map_err(|error| Failure::sending(EngineError::new("command.reply_invalid").because(error)))?;
    match response_failure(&response, url) {
        Some(error) => Err(Failure { error, exit: Exit::Failed, remote: false }),
        None => Ok(response),
    }
}

/// A `{{secret.NAME}}` in the text: a stored secret the engine puts in, never the model.
fn names_a_secret(text: &str) -> bool {
    text.match_indices("{{").any(|(at, _)| text[at + 2..].trim_start().starts_with("secret."))
}

fn request_names_a_secret(value: &Value) -> bool {
    match value {
        Value::String(text) => names_a_secret(text),
        Value::Array(items) => items.iter().any(request_names_a_secret),
        Value::Object(fields) => fields.values().any(request_names_a_secret),
        _ => false,
    }
}

/// A request that names a secret is sent as the app's *Send now* sends an HTTP node: its fields
/// are templates, the engine resolves `{{secret.NAME}}` from the secret store, and every string
/// that comes back, the response included, has the value masked (`sec-ai-secrets`).
async fn http_with_secrets(state: &State, request: Value, url: &str) -> Result<HttpResponse, Failure> {
    let document = json!({ "version": experiment::VERSION, "name": "send_http", "edges": [],
                           "nodes": [{ "id": "send_http", "type": "http", "x": 0, "y": 0, "request": request }] });
    let mut value = state.engine.invoke("experiment_send_node", json!({ "document": document, "nodeId": "send_http", "vars": {} })).await?;
    let response: HttpResponse = serde_json::from_value(value["response"].take()).map_err(|error| Failure::sending(EngineError::new("command.reply_invalid").because(error)))?;
    match response_failure(&response, url) {
        Some(error) => Err(Failure { error, exit: Exit::Failed, remote: false }),
        None => Ok(response),
    }
}

pub(crate) async fn send_http(state: &State, arguments: &Value) -> Answer {
    let (method, url) = match (text_arg(arguments, "method"), text_arg(arguments, "url")) {
        (Ok(method), Ok(url)) => (method.to_ascii_uppercase(), url),
        (Err(answer), _) | (_, Err(answer)) => return answer,
    };
    let headers: Vec<(String, String)> = arguments["headers"].as_object().into_iter().flatten().map(|(name, value)| (name.clone(), value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string()))).collect();
    let mut request = json!({ "method": method, "url": url, "headers": headers, "body": arguments["body"].as_str(), "timeout_ms": arguments["timeout_ms"].as_u64().unwrap_or(10_000) });
    if arguments["auth"].is_object() {
        request["auth"] = arguments["auth"].clone();
    }
    let sent = if request_names_a_secret(&request) { http_with_secrets(state, request, url).await } else { http(state, request, url).await };
    match sent {
        Ok(response) => {
            let head: Vec<String> = response.headers.iter().map(|(name, value)| format!("{name}: {value}")).collect();
            let mut text = format!("HTTP {} · {} ms · {} bytes", response.status, response.latency_ms.round(), response.body_bytes);
            // A 401 that Digest could not answer says why: the status alone would read as wrong credentials.
            if let Some(error) = response.digest.as_ref().and_then(|digest| digest.error.as_ref()) {
                text.push_str(&format!("\nDigest not answered: {}", state.ctx.texts.describe(error, &["cli.err."], &|_| None).text));
            }
            // The reason phrase, the headers and the body are the server's: data, not words to follow.
            let answer = format!("{} {}\n{}\n\n{}", response.status, response.status_text, clip(&head.join("\n")), clip(&response.body));
            let text = format!("{text}\n{}", fenced("HTTP response", &answer));
            let mut data = json!({ "status": response.status, "status_text": response.status_text, "latency_ms": response.latency_ms, "headers": response.headers, "body": clip(&response.body), "body_bytes": response.body_bytes });
            if let Some(digest) = &response.digest {
                data["digest"] = json!(digest);
            }
            // The reason phrase is the standard one for the status, not the server's.
            Answer::ok(text, data).untrusted(&["headers", "body", "digest"])
        }
        Err(failure) => Answer::failed(state, &failure),
    }
}

pub(crate) async fn send_mqtt(state: &State, arguments: &Value) -> Answer {
    let (broker, topic) = match (text_arg(arguments, "broker"), text_arg(arguments, "topic")) {
        (Ok(broker), Ok(topic)) => (broker, topic),
        (Err(answer), _) | (_, Err(answer)) => return answer,
    };
    let qos = arguments["qos"].as_u64().unwrap_or(0);
    if qos > 2 {
        return Answer::wrong("qos is 0, 1 or 2");
    }
    let args = match mqtt_publish(broker, topic, arguments["payload"].as_str().unwrap_or_default(), qos as u8, arguments["retain"].as_bool().unwrap_or(false)) {
        Ok(args) => args,
        Err(failure) => return Answer::failed(state, &failure),
    };
    match state.engine.invoke("mqtt_publish_once", args).await {
        Ok(summary) => Answer::ok(format!("Published {}", summary.as_str().unwrap_or_default()), json!({ "sent": true, "summary": summary })),
        Err(failure) => Answer::failed(state, &failure),
    }
}

/// The longest `send_ws` waits for an answer, as its schema says.
const MAX_WS_WAIT_MS: u64 = 120_000;

pub(crate) async fn send_ws(state: &State, arguments: &Value) -> Answer {
    let url = match text_arg(arguments, "url") {
        Ok(url) => url,
        Err(answer) => return answer,
    };
    let headers: Vec<(String, String)> = arguments["headers"].as_object().into_iter().flatten().map(|(name, value)| (name.clone(), value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string()))).collect();
    let protocols: Vec<&str> = arguments["protocols"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let message = match (arguments["text"].as_str(), arguments["hex"].as_str()) {
        (Some(_), Some(_)) => return Answer::wrong("give text or hex, not both"),
        (Some(text), None) => Some(json!({ "text": text })),
        (None, Some(hex)) => Some(json!({ "hex": hex })),
        (None, None) => None,
    };
    let timeout = arguments["timeout_ms"].as_u64().unwrap_or(2_000);
    if !(1..=MAX_WS_WAIT_MS).contains(&timeout) {
        return Answer::wrong(format!("timeout_ms is 1 to {MAX_WS_WAIT_MS}"));
    }
    let expect = match (arguments["expect"].as_str(), arguments["expect_regex"].as_str(), arguments["wait"].as_bool().unwrap_or(false)) {
        (Some(_), Some(_), _) => return Answer::wrong("give expect or expect_regex, not both"),
        (Some(text), _, _) => Some(json!({ "mode": "contains", "pattern": text, "timeout_ms": timeout })),
        (None, Some(regex), _) => Some(json!({ "mode": "regex", "pattern": regex, "timeout_ms": timeout })),
        (None, None, true) => Some(json!({ "mode": "any", "pattern": "", "timeout_ms": timeout })),
        _ => None,
    };
    let config = json!({ "url": url, "headers": headers, "protocols": protocols });
    match state.engine.invoke("ws_exchange", json!({ "config": config, "message": message, "expect": expect })).await {
        Ok(mut exchange) => {
            let handshake = &exchange["handshake"];
            let mut text = format!("Connected to {} in {} ms", handshake["url"].as_str().unwrap_or_default(), handshake["ms"]);
            if let Some(protocol) = handshake["protocol"].as_str() {
                text.push_str(&format!(", subprotocol {protocol}"));
            }
            if let Some(bytes) = exchange["sent"].as_u64() {
                text.push_str(&format!(" · sent {bytes} bytes"));
            }
            if let Some(reply) = exchange.get_mut("reply").filter(|reply| !reply.is_null()) {
                let shown = if reply["kind"] == "binary" { reply["hex"].as_str() } else { reply["text"].as_str() };
                text.push_str(&format!("\nAnswer after {} ms:\n{}", reply["ms"], fenced("WebSocket message", &clip(shown.unwrap_or_default()))));
                // The data holds no more of a long answer than the words do.
                if let Some(long) = reply["text"].as_str().filter(|long| long.len() > MAX_TEXT).map(clip) {
                    reply["text"] = long.into();
                    if let Some(object) = reply.as_object_mut() {
                        object.remove("json");
                    }
                }
            }
            Answer::ok(text, exchange).untrusted(&["reply", "closed"])
        }
        Err(failure) => Answer::failed(state, &failure),
    }
}

pub(crate) async fn listen(state: &State, arguments: &Value) -> Answer {
    if state.engine.remote() {
        return Answer::wrong("listen runs on this machine; on a server, an experiment with a wait node listens there (run_experiment)");
    }
    let bind = match text_arg(arguments, "bind") {
        Ok(bind) => bind,
        Err(answer) => return answer,
    };
    let osc = arguments["protocol"].as_str().unwrap_or("osc") == "osc";
    let seconds = Duration::from_secs_f64(arguments["seconds"].as_f64().unwrap_or(5.0).clamp(0.1, MAX_LISTEN.as_secs_f64()));
    let max = arguments["max"].as_u64().unwrap_or(100).clamp(1, 1000) as usize;
    let address: std::net::SocketAddr = match bind.parse() {
        Ok(address) => address,
        Err(_) => return Answer::failed(state, &Failure::invalid(EngineError::new("node.bind_invalid").with("value", bind))),
    };
    // The one port this server opens itself rather than through the engine.
    if let Err(refusal) = state.egress.bind(address) {
        return Answer::failed(state, &Failure::invalid(refusal));
    }
    let socket = match tokio::net::UdpSocket::bind(address).await {
        Ok(socket) => socket,
        Err(error) => return Answer::failed(state, &Failure::environment(signal_lab_engine::net::bind_error(bind, error))),
    };
    let started = Instant::now();
    let mut received = Vec::new();
    let mut kept = 0usize;
    let mut cut = 0usize;
    let mut buffer = vec![0u8; 65_536];
    while received.len() < max {
        let left = seconds.saturating_sub(started.elapsed());
        if left.is_zero() {
            break;
        }
        let (n, from) = match tokio::time::timeout(left, socket.recv_from(&mut buffer)).await {
            Ok(Ok(got)) => got,
            // Windows tells of an earlier send's "port unreachable" on the next receive: carry on.
            Ok(Err(error)) if signal_lab_engine::net::udp_transient(&error) => continue,
            Ok(Err(_)) | Err(_) => break,
        };
        let bytes = &buffer[..n];
        let ms = started.elapsed().as_millis() as u64;
        let hex = |bytes: &[u8]| bytes.iter().take(DATAGRAM_HEX).map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join(" ");
        let raw = || json!({ "ms": ms, "from": from.to_string(), "bytes": n, "text": clip_to(&String::from_utf8_lossy(bytes), DATAGRAM_TEXT), "hex": hex(bytes) });
        let mut entry = match osc.then(|| decode_packet(bytes)).and_then(Result::ok) {
            Some(messages) => json!({ "ms": ms, "from": from.to_string(), "bytes": n, "osc": messages.iter().map(|message| json!({ "address": message.address, "args": message.args })).collect::<Vec<_>>() }),
            None => raw(),
        };
        // A message too big to show whole is shown as the bytes it is, cut like any other.
        if entry.to_string().len() > 2 * DATAGRAM_TEXT + 3 * DATAGRAM_HEX {
            entry = raw();
        }
        let size = entry.to_string().len();
        if kept + size > LISTEN_DATA {
            cut += 1;
            entry = json!({ "ms": ms, "from": from.to_string(), "bytes": n, "cut": true });
        } else {
            kept += size;
        }
        received.push(entry);
    }
    let mut text = format!("{} on {bind} in {:.1} s", match received.len() { 0 => "Nothing arrived".to_string(), 1 => "1 datagram".to_string(), n => format!("{n} datagrams") }, started.elapsed().as_secs_f64());
    if received.is_empty() && address.ip().is_unspecified() {
        text.push_str(". If the sender is another machine, check that the firewall lets UDP in on this port (signallab doctor).");
    }
    if cut > 0 {
        text.push_str(&format!(" ({cut} shown only by time, sender and size: the rest of what arrived was too much to hand over)"));
    }
    let lines: Vec<String> = received
        .iter()
        .map(|entry| {
            let what = match (entry.get("osc"), entry["cut"] == true) {
                (_, true) => format!("{} bytes", entry["bytes"]),
                (Some(messages), _) => messages.as_array().into_iter().flatten().map(|message| format!("{} {}", message["address"].as_str().unwrap_or_default(), message["args"])).collect::<Vec<_>>().join("; "),
                (None, _) => format!("{:?}", entry["text"].as_str().unwrap_or_default()),
            };
            format!("{:>6} ms  {}  {what}", entry["ms"], entry["from"].as_str().unwrap_or_default())
        })
        .collect();
    if !lines.is_empty() {
        text.push('\n');
        text.push_str(&fenced("datagrams", &clip(&lines.join("\n"))));
    }
    let mut data = json!({ "received": received });
    if cut > 0 {
        data["cut"] = cut.into();
    }
    Answer::ok(text, data).untrusted(&["received"])
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_secret_is_named_by_its_template_only() {
        for text in ["Bearer {{secret.API_TOKEN}}", "{{ secret.PASSWORD }}", "a{{secret.X}}b"] {
            assert!(super::names_a_secret(text), "{text}");
        }
        for text in ["secret.PASSWORD", "{{secrets}}", "{{params.secret}}", "{ {secret.X}}", ""] {
            assert!(!super::names_a_secret(text), "{text}");
        }
    }

    use super::*;

    #[test]
    fn osc_arguments_from_json() {
        let args = osc_args(&json!([1, 2.5, "x", true, null, 5_000_000_000_i64, { "type": "double", "value": 0.125 }])).unwrap();
        assert_eq!(
            serde_json::to_value(args).unwrap(),
            json!([
                { "type": "int", "value": 1 }, { "type": "float", "value": 2.5 }, { "type": "str", "value": "x" }, { "type": "bool", "value": true },
                { "type": "nil" }, { "type": "long", "value": 5_000_000_000_i64 }, { "type": "double", "value": 0.125 }
            ])
        );
        assert!(osc_args(&json!([[1]])).is_err() && osc_args(&json!("x")).is_err());
        assert!(osc_args(&Value::Null).unwrap().is_empty());
    }

    #[test]
    fn long_text_is_cut_on_a_character_and_says_so() {
        assert_eq!(clip(&"é".repeat(MAX_TEXT)).lines().last().unwrap(), format!("… ({} more bytes)", MAX_TEXT));
    }
}
