//! The tools `signallab mcp` offers: their schemas, which one a call runs, and
//! the experiment tools — the catalogue, templates, validate and run.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{json, Value};
use signal_lab_engine::error::EngineError;
use signal_lab_engine::experiment::Experiment;
use signal_lab_engine::experiment_files;
use signal_lab_engine::experiment_run::RunOptions;

use crate::catalog;
use crate::fail::Failure;
use crate::i18n::TEMPLATES;
use crate::mcp::{confined, fenced, Answer, State};
use crate::mcp_library::{emulator_exchanges, fire, list_emulators, list_signals, set_emulator_down, start_emulator};
use crate::mcp_send::{clip, listen, send_http, send_mqtt, send_osc, send_udp, send_ws, MAX_TEXT};
use crate::run::{failure_text, node_label, step_lines, step_text, Ended, Input};

/// Values a run's or an emulator's parameters take: text, or a number or boolean taken as text.
fn param_values() -> Value {
    json!({ "type": ["string", "number", "boolean"] })
}

fn experiment_source() -> Value {
    json!({
        "document": { "type": "object", "description": "An experiment document (see describe_nodes), as the app saves it." },
        "file": { "type": "string", "description": "Path of an experiment file on the machine signallab runs on, in the data folder or a folder given with --files." },
        "template": { "type": "string", "description": "Name of a bundled template (list_templates)." },
        "params": { "type": "object", "additionalProperties": param_values(), "description": "Parameter values for this run: {name: value}." },
        "profile": { "type": "string", "description": "Run with this profile of the document; \"\" for the defaults." },
    })
}

/// What a tool does to the world, for the annotations a client decides by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reach {
    /// Reads and describes; sends nothing, opens nothing.
    Reads,
    /// Opens a port or changes only what this server started: nothing outside changes.
    Opens,
    /// Sends to devices or stops work: what it reaches may change, and cannot be taken back.
    Changes,
}

fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str], reach: Reach) -> Value {
    let read_only = reach == Reach::Reads;
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required, "additionalProperties": false },
        "annotations": { "title": title, "readOnlyHint": read_only, "openWorldHint": !read_only, "destructiveHint": reach == Reach::Changes, "idempotentHint": read_only },
    })
}

pub(crate) fn tools() -> Vec<Value> {
    use Reach::{Changes, Opens, Reads};
    let mut run = experiment_source();
    run["seed"] = json!({ "type": "integer", "minimum": 0, "description": "Seed of the random values; a failed run reports the one it used." });
    run["timeout"] = json!({ "type": "integer", "minimum": 1, "maximum": 300, "description": "Seconds the run may take (default 300)." });
    let library = |what: &str| json!({ "type": "string", "description": format!("Path of {what} file, in the data folder or a folder given with --files") });
    vec![
        tool("describe_nodes", "Describe experiment nodes", "How an experiment document is put together, every kind of node with its fields, outputs and an example, and the {{template}} language. Read this before writing an experiment.", json!({}), &[], Reads),
        tool("list_templates", "List templates", "The bundled experiments, by name, with their parameters.", json!({}), &[], Reads),
        tool("get_template", "Get a template", "One bundled experiment as a document, to run or adapt.", json!({ "name": { "type": "string" } }), &["name"], Reads),
        tool("validate_experiment", "Validate an experiment", "Check an experiment as the editor does before a run — graph, fields, templates, parameters, secrets — without sending anything. Give one of document, file or template.", experiment_source(), &[], Reads),
        tool("run_experiment", "Run an experiment", "Run an experiment to its end and report every step: what was sent, what came back, and why it failed. Sends real traffic. Give one of document, file or template.", run, &[], Changes),
        tool("send_osc", "Send OSC", "Send one OSC message. args: numbers (whole → int, else float), strings, booleans, null, or {type: int|float|str|long|double|bool|blob|nil, value}.",
            json!({ "target": { "type": "string", "description": "host:port" }, "address": { "type": "string", "description": "/osc/address" }, "args": { "type": "array" } }), &["target", "address"], Changes),
        tool("send_udp", "Send UDP", "Send one UDP datagram: text, or hex bytes.",
            json!({ "target": { "type": "string", "description": "host:port" }, "text": { "type": "string" }, "hex": { "type": "string", "description": "e.g. \"de ad be ef\"" } }), &["target"], Changes),
        tool("send_http", "Send HTTP", "Send one HTTP request; returns the status, the time, the headers and the body (the first 16 KB). auth: Basic, Bearer, or Digest (the server's 401 challenge answered, MD5 or SHA-256). For a stored credential write {{secret.NAME}} in auth or a header: Signal Lab puts the value in and masks it in the answer, so you never see it; with one, every field is a template, as in an experiment.",
            json!({ "method": { "type": "string", "description": "GET, POST, …" }, "url": { "type": "string" }, "headers": { "type": "object", "additionalProperties": { "type": "string" } },
                    "body": { "type": "string" }, "timeout_ms": { "type": "integer", "minimum": 1 },
                    "auth": { "type": "object", "description": "{scheme: basic|digest, username, password} or {scheme: bearer, token}",
                              "properties": { "scheme": { "type": "string", "enum": ["none", "basic", "bearer", "digest"] }, "username": { "type": "string" }, "password": { "type": "string" }, "token": { "type": "string" } },
                              "required": ["scheme"], "additionalProperties": false } }), &["method", "url"], Changes),
        tool("send_mqtt", "Publish MQTT", "Publish one MQTT 3.1.1 message. An empty payload with retain clears a retained value.",
            json!({ "broker": { "type": "string", "description": "host:port (1883 when no port)" }, "topic": { "type": "string" }, "payload": { "type": "string" },
                    "qos": { "type": "integer", "enum": [0, 1, 2] }, "retain": { "type": "boolean" } }), &["broker", "topic"], Changes),
        tool("send_ws", "WebSocket exchange", "Connect to a WebSocket (ws:// or wss://), send one message, optionally wait for the answer, then close. Returns the handshake (subprotocol, time), what was sent and the answer, its JSON parsed when it is JSON.",
            json!({ "url": { "type": "string", "description": "ws://host:port/path or wss://…" }, "text": { "type": "string" }, "hex": { "type": "string", "description": "a binary message, e.g. \"de ad be ef\"" },
                    "headers": { "type": "object", "additionalProperties": { "type": "string" } }, "protocols": { "type": "array", "items": { "type": "string" }, "description": "subprotocols to offer" },
                    "expect": { "type": "string", "description": "wait for a message containing this" }, "expect_regex": { "type": "string", "description": "wait for a message matching this" },
                    "wait": { "type": "boolean", "description": "wait for any message" }, "timeout_ms": { "type": "integer", "minimum": 1, "maximum": 120000, "description": "for the answer (default 2000)" } }), &["url"], Changes),
        tool("listen", "Listen on a port", "Listen on a UDP port of the machine signallab runs on for a while and return what arrived: OSC messages decoded, other datagrams as text and hex. Not with --server.",
            json!({ "protocol": { "type": "string", "enum": ["osc", "udp"] }, "bind": { "type": "string", "description": "IP:port, e.g. 0.0.0.0:9000" },
                    "seconds": { "type": "number", "minimum": 0.1, "maximum": 60 }, "max": { "type": "integer", "minimum": 1, "maximum": 1000 } }), &["bind"], Opens),
        tool("list_signals", "List signals", "The signals of the user's library (the app's signals.json, or the file given), with what each one sends.",
            json!({ "library": library("a signal library") }), &[], Reads),
        tool("fire_signal", "Fire a signal", "Send a library signal, by its id or name, exactly as the app fires it.",
            json!({ "signal": { "type": "string" }, "library": library("a signal library") }), &["signal"], Changes),
        tool("list_emulators", "List emulators", "The emulators of the user's library (the app's emulators.json, or the file given): what each one plays, where it listens, how many rules. describe_nodes (\"emulators\") explains the document.",
            json!({ "library": library("an emulator library") }), &[], Reads),
        tool("start_emulator", "Start an emulator", "Play the other side — an HTTP API, an OSC, UDP or TCP device, an MQTT broker — until stop_job: open its port and answer by its rules. Give an emulator document (describe_nodes, \"emulators\") or the id or name of one in the library. Returns the job id; emulator_exchanges says what arrived.",
            json!({ "emulator": { "type": "object", "description": "An emulator document: {name, bind, protocol, …}" }, "name": { "type": "string", "description": "Id or name of one in the library" },
                    "library": library("an emulator library"), "bind": { "type": "string", "description": "Listen here instead, IP:port" },
                    "params": { "type": "object", "additionalProperties": param_values(), "description": "Values its templates read as parameters" }, "seed": { "type": "integer", "minimum": 0 } }), &[], Opens),
        tool("emulator_exchanges", "What an emulator received", "The requests a running emulator received and what it answered, rule by rule, each with what it carried (method, path, headers, body, JSON; address and arguments; text) — at most 50 at a time. after: only those after this sequence number.",
            json!({ "job_id": { "type": "integer", "minimum": 0 }, "after": { "type": "integer", "minimum": 0 } }), &["job_id"], Reads),
        tool("set_emulator_down", "Take an emulator down or up", "Pull the plug on a running emulator, or put it back: down until brought up, whatever its outage says; brought up, it follows its outage schedule again. HTTP meets fault meanwhile (unavailable: 503, reset, timeout); a TCP device and an MQTT broker drop connections; OSC and UDP answer nothing. For a dependency that goes away in the middle of a test.",
            json!({ "job_id": { "type": "integer", "minimum": 0 }, "down": { "type": "boolean" }, "fault": { "type": "string", "enum": ["unavailable", "reset", "timeout"] } }), &["job_id", "down"], Opens),
        tool("list_runs", "List runs", "The reports of earlier runs, newest first — of one experiment when it is named: when each ran, how it ended, its seed, and each load step's numbers (sent, rate, p95, errors, whether its thresholds held). compare_runs takes two of their names.",
            json!({ "experiment": { "type": "string", "description": "An experiment's name" }, "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "How many (default 50)" } }), &[], Reads),
        tool("compare_runs", "Compare two runs", "Two runs by their report names (list_runs), a before and b after: each load step's latencies (p50…p99, mean, max), error rate, rate achieved and missed requests side by side, the change, whether it is a regression (5 % or more the wrong way), and how each threshold went in either run.",
            json!({ "a": { "type": "string", "description": "The run before" }, "b": { "type": "string", "description": "The run after" } }), &["a", "b"], Reads),
        tool("list_jobs", "List jobs", "What is running: monitors, generators, emulators, runs.", json!({}), &[], Reads),
        tool("stop_job", "Stop a job", "Stop a running job by its id.", json!({ "id": { "type": "integer", "minimum": 0 } }), &["id"], Changes),
    ]
}

pub(crate) async fn call(state: &State, name: &str, arguments: &Value, request: &str, progress: Value) -> Answer {
    match name {
        "describe_nodes" => {
            let catalogue = catalog::describe(&state.ctx.texts);
            Answer::ok(serde_json::to_string_pretty(&catalogue).unwrap_or_default(), catalogue)
        }
        "list_templates" => list_templates(),
        "get_template" => match TEMPLATES.iter().find(|(name, _)| Some(*name) == arguments["name"].as_str().map(|name| name.trim_end_matches(".json"))) {
            Some((_, text)) => {
                let document: Value = serde_json::from_str(text).unwrap_or_default();
                Answer::ok(text.to_string(), json!({ "document": document }))
            }
            None => Answer::wrong(format!("No template {} — list_templates names them", arguments["name"])),
        },
        "validate_experiment" => validate(state, arguments).await,
        "run_experiment" => run(state, arguments, request, progress).await,
        "send_osc" => send_osc(state, arguments).await,
        "send_udp" => send_udp(state, arguments).await,
        "send_http" => send_http(state, arguments).await,
        "send_mqtt" => send_mqtt(state, arguments).await,
        "send_ws" => send_ws(state, arguments).await,
        "listen" => listen(state, arguments).await,
        "list_signals" => list_signals(state, arguments),
        "fire_signal" => fire(state, arguments).await,
        "list_emulators" => list_emulators(state, arguments),
        "start_emulator" => start_emulator(state, arguments).await,
        "emulator_exchanges" => emulator_exchanges(state, arguments).await,
        "set_emulator_down" => set_emulator_down(state, arguments).await,
        // Reports hold what the runs met: names from documents, values from devices.
        "list_runs" => match state.engine.invoke("experiment_runs", json!({ "name": arguments["experiment"].as_str(), "limit": arguments["limit"].as_u64() })).await {
            Ok(runs) => {
                let count = runs.as_array().map(Vec::len).unwrap_or_default();
                let text = if count == 0 { "No runs.".to_string() } else { format!("{count} runs, newest first:\n{}", fenced("run reports", &clip(&runs_text(&runs)))) };
                Answer::ok(text, json!({ "runs": runs })).untrusted(&["runs"])
            }
            Err(failure) => Answer::failed(state, &failure),
        },
        "compare_runs" => match (arguments["a"].as_str(), arguments["b"].as_str()) {
            (Some(a), Some(b)) => match state.engine.invoke("experiment_compare", json!({ "a": a, "b": b })).await {
                Ok(comparison) => Answer::ok(fenced("run reports", &clip(&comparison_text(&comparison))), comparison).untrusted(&["a", "b", "steps"]),
                Err(failure) => Answer::failed(state, &failure),
            },
            _ => Answer::wrong("a and b are the run names list_runs shows"),
        },
        "list_jobs" => match state.engine.invoke("jobs_list", json!({})).await {
            Ok(jobs) => {
                let lines: Vec<String> = jobs.as_array().into_iter().flatten().map(|job| format!("#{} {} — {}", job["id"], job["kind"].as_str().unwrap_or_default(), job["label"].as_str().unwrap_or_default())).collect();
                // A job's label names what it reaches: addresses, documents' and emulators' names.
                let text = if lines.is_empty() { "Nothing is running.".to_string() } else { fenced("jobs", &clip(&lines.join("\n"))) };
                Answer::ok(text, json!({ "jobs": jobs })).untrusted(&["jobs"])
            }
            Err(failure) => Answer::failed(state, &failure),
        },
        "stop_job" => match arguments["id"].as_u64() {
            Some(id) => match state.engine.invoke("job_stop", json!({ "id": id })).await {
                Ok(stopped) => Answer::ok(if stopped == Value::Bool(true) { format!("Stopped job #{id}.") } else { format!("No job #{id} is running.") }, json!({ "stopped": stopped })),
                Err(failure) => Answer::failed(state, &failure),
            },
            None => Answer::wrong("id is the number list_jobs shows"),
        },
        _ => Answer::wrong(format!("Unknown tool {name}")),
    }
}

fn list_templates() -> Answer {
    let mut lines = Vec::new();
    let mut list = Vec::new();
    for (name, text) in TEMPLATES {
        let Ok(document) = experiment_files::parse(text) else { continue };
        let params: Vec<String> = document.params.iter().map(|param| format!("{}={}", param.name, param.value)).collect();
        lines.push(format!("{name} — {}{}", document.name, if params.is_empty() { String::new() } else { format!(" (params: {})", params.join(", ")) }));
        list.push(json!({ "name": name, "experiment": document.name, "params": document.params, "nodes": document.nodes.len() }));
    }
    Answer::ok(lines.join("\n"), json!({ "templates": list }))
}

/// The experiment a call names, its profile applied, its parameter values, and
/// whether it came from a file — a person's document, which the answer fences as data.
fn source(state: &State, arguments: &Value) -> Result<(Input, BTreeMap<String, String>, bool), Answer> {
    let given = ["document", "file", "template"].iter().filter(|name| arguments.get(**name).is_some_and(|value| !value.is_null())).count();
    if given != 1 {
        return Err(Answer::wrong("Give exactly one of document, file or template"));
    }
    let failed = |failure: Failure| Answer::failed(state, &failure);
    let parsed = |text: &str| experiment_files::parse(text).map_err(|error| failed(Failure::invalid(error)));
    let from_file = arguments["file"].is_string();
    let mut input = if let Some(document) = arguments.get("document").filter(|value| !value.is_null()) {
        let document = parsed(&document.to_string())?;
        Input { label: document.name.clone(), document }
    } else if let Some(name) = arguments["template"].as_str() {
        // A bundled template by its name, never a file of that name.
        let wanted = name.strip_suffix(".json").unwrap_or(name);
        let Some((_, text)) = TEMPLATES.iter().find(|(known, _)| *known == wanted) else {
            return Err(Answer::wrong(format!("No template {name} — list_templates names them")));
        };
        Input { label: name.to_string(), document: parsed(text)? }
    } else {
        let given = arguments["file"].as_str().unwrap_or_default();
        let path = confined(state, given).map_err(failed)?;
        let text = std::fs::read_to_string(&path).map_err(|error| failed(Failure::invalid(EngineError::new("file.io").with("path", path.display()).because(error))))?;
        Input { label: given.to_string(), document: parsed(&text)? }
    };
    if let Some(profile) = arguments["profile"].as_str() {
        input.document.profile = (!profile.is_empty()).then(|| profile.to_string());
    }
    let mut overrides = BTreeMap::new();
    if let Some(given) = arguments["params"].as_object() {
        for (name, value) in given {
            let value = match value {
                Value::String(text) => text.clone(),
                Value::Number(_) | Value::Bool(_) => value.to_string(),
                _ => return Err(Answer::wrong(format!("params.{name} is a string, number or boolean"))),
            };
            overrides.insert(name.clone(), value);
        }
    }
    Ok((input, overrides, from_file))
}

/// A failure that stopped a call, worded where the document names its node; a
/// person's file is fenced as data, and so is the system's or parser's own text.
fn refused(state: &State, document: &Experiment, failure: &Failure, from_file: bool) -> Answer {
    let (text, detail) = failure_text(&state.ctx.texts, document, &failure.error, failure.remote);
    let text = if from_file { fenced("experiment file", &text) } else { text };
    let text = match &detail {
        Some(detail) => format!("{text}\n{}", fenced("error detail", &format!("{}: {detail}", state.ctx.texts.plain("err.details")))),
        None => text,
    };
    let answer = Answer { text, data: json!({ "error": failure.error, "exit_code": failure.exit.code() }), error: true };
    if from_file || detail.is_some() {
        answer.untrusted(&["error"])
    } else {
        answer
    }
}

async fn validate(state: &State, arguments: &Value) -> Answer {
    let (input, overrides, from_file) = match source(state, arguments) {
        Ok(source) => source,
        Err(answer) => return answer,
    };
    match state.engine.validate(&input.document, &overrides).await {
        Ok(issues) => {
            let mut text = format!("{} would run.", input.document.name);
            for issue in &issues {
                let Ok(error) = serde_json::from_value::<EngineError>(issue["error"].clone()) else { continue };
                let profile = issue["profile"].as_str().unwrap_or("defaults");
                text.push_str(&format!("\nWith profile {profile} it would not: {}", failure_text(&state.ctx.texts, &input.document, &error, state.engine.remote()).0));
            }
            let answer = Answer::ok(if from_file { fenced("experiment file", &text) } else { text }, json!({ "valid": true, "experiment": input.document.name, "profile_issues": issues }));
            if from_file {
                answer.untrusted(&["experiment", "profile_issues"])
            } else {
                answer
            }
        }
        Err(failure) => refused(state, &input.document, &failure, from_file),
    }
}

/// The most steps a run's answer carries, the last ones: where a run ends is where it failed.
const MAX_STEPS: usize = 500;

/// The last lines of `lines` that fit in `MAX_TEXT`, said when some are left out.
fn tail(lines: &[String]) -> String {
    let mut kept = Vec::new();
    let mut size = 0;
    for line in lines.iter().rev() {
        if size + line.len() + 1 > MAX_TEXT && !kept.is_empty() {
            break;
        }
        size += line.len() + 1;
        kept.push(clip(line));
    }
    kept.reverse();
    let left = lines.len() - kept.len();
    let mut text = if left > 0 { format!("… {left} earlier lines not shown\n") } else { String::new() };
    text.push_str(&kept.join("\n"));
    text
}

async fn run(state: &State, arguments: &Value, request: &str, progress: Value) -> Answer {
    let (input, overrides, from_file) = match source(state, arguments) {
        Ok(source) => source,
        Err(answer) => return answer,
    };
    let options = RunOptions { overrides, seed: arguments["seed"].as_u64(), limit: arguments["timeout"].as_u64().map(Duration::from_secs) };
    let texts = &state.ctx.texts;
    let document = input.document.clone();
    let mut count = 0u64;
    let outcome = state
        .engine
        .run(input.document, options, &mut |kind, value| match kind {
            "started" => {
                if let Some(job) = value["job_id"].as_u64() {
                    state.runs.lock().unwrap().insert(request.to_string(), job);
                }
            }
            // The model's client shows these while the run goes on, when it asked for them.
            "step" if !progress.is_null() => {
                count += 1;
                if let Ok(step) = serde_json::from_value::<crate::run::Step>(value.clone()) {
                    let message = format!("{} · {}", node_label(texts, &document, &step.node_id), texts.plain(&format!("exp.{}", step.state)));
                    let _ = state.out.send(json!({ "jsonrpc": "2.0", "method": "notifications/progress", "params": { "progressToken": progress, "progress": count, "message": message } }));
                }
            }
            _ => {}
        })
        .await;
    let value = match outcome {
        Ok(value) => value,
        Err(failure) => return refused(state, &document, &failure, from_file),
    };
    let Ok(ended) = serde_json::from_value::<Ended>(value.clone()) else {
        return Answer::wrong("the run ended with an answer this signallab cannot read");
    };
    let duration = crate::run::duration(texts, ended.ended_ms.saturating_sub(ended.started_ms));
    // Signal Lab's own words first; what the run met — the document's names, what devices
    // answered, why it failed — follows as data.
    let mut text = match ended.outcome.as_str() {
        "passed" => format!("PASSED · {duration} · seed {}", ended.seed),
        "stopped" => format!("STOPPED · after {duration}"),
        _ => format!("FAILED · after {duration} · seed {}", ended.seed),
    };
    let mut body = format!("Experiment: {}", ended.experiment);
    if ended.outcome != "passed" && ended.outcome != "stopped" {
        let why = ended.error.as_ref().map(|error| failure_text(texts, &document, error, state.engine.remote())).map(|(text, detail)| match detail {
            Some(detail) => format!("{text}\n{}: {detail}", texts.plain("err.details")),
            None => text,
        });
        body.push_str(&format!("\nFailed: {}", clip(&why.unwrap_or_default())));
    }
    let first = ended.steps.first().map(|step| step.ts).unwrap_or_default();
    let mut steps = Vec::new();
    let mut lines = Vec::new();
    for step in &ended.steps {
        let label = node_label(texts, &document, &step.node_id);
        let said = step_text(texts, step);
        let mut data = json!({ "node_id": step.node_id, "node": label, "state": step.state, "text": clip(&said), "ms": step.ts.saturating_sub(first) });
        if let Some(load) = &step.load {
            data["load"] = serde_json::to_value(load).unwrap_or_default();
        }
        if let Some(verdicts) = &step.verdicts {
            data["verdicts"] = serde_json::to_value(verdicts).unwrap_or_default();
        }
        steps.push(data);
        // The words keep what each step came to; "running" is in the data.
        if step.state == "running" {
            continue;
        }
        lines.push(format!("{:>7.3}s  {label} ({})  {}{}", step.ts.saturating_sub(first) as f64 / 1000.0, step.node_id, step.state, if said.is_empty() { String::new() } else { format!(" · {said}") }));
        // A load's thresholds and a check's verdicts, as `signallab run` prints them.
        for verdict in step_lines(texts, step) {
            lines.push(format!("           {verdict}"));
        }
    }
    body.push_str(&format!("\n\nSteps:\n{}", tail(&lines)));
    // What the emulators of the run were asked: the proof the system under test called them.
    if !ended.emulators.is_empty() {
        body.push_str("\n\nEmulators:");
        for emulator in &ended.emulators {
            body.push_str(&format!("\n  {}", crate::emulate::counts_line(texts, emulator["name"].as_str().unwrap_or_default(), &emulator["counts"])));
        }
    }
    // What the network was put through, phase by phase: the proof of a fault schedule.
    if !ended.impairments.is_empty() {
        body.push_str("\n\nImpairments:");
        for impairment in &ended.impairments {
            body.push_str(&format!("\n  {}", crate::run::impairment_line(texts, impairment)));
        }
    }
    text.push('\n');
    text.push_str(&fenced("run", &body));
    if let Some(path) = &ended.report_path {
        text.push_str(&format!("\n\nReport: {path}"));
    }
    let omitted = steps.len().saturating_sub(MAX_STEPS);
    let steps: Vec<Value> = steps.into_iter().skip(omitted).collect();
    let mut data = json!({
        "outcome": ended.outcome, "experiment": ended.experiment, "seed": ended.seed, "duration_ms": ended.ended_ms.saturating_sub(ended.started_ms),
        "error": ended.error, "steps": steps, "emulators": ended.emulators, "impairments": ended.impairments, "report_path": ended.report_path,
    });
    if omitted > 0 {
        data["steps_omitted"] = omitted.into();
    }
    // A run that failed is an answer, not a failed call: the steps say why.
    Answer::ok(text, data).untrusted(&["experiment", "error", "steps", "emulators", "impairments"])
}

/// The runs, one a line: name, experiment, outcome, when, seed, and each load step's headline.
fn runs_text(runs: &Value) -> String {
    let lines: Vec<String> = runs
        .as_array()
        .into_iter()
        .flatten()
        .map(|run| {
            let loads: Vec<String> = run["loads"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|load| format!("{}: {} sent, {:.1}/s, p95 {:.1} ms, {:.2} % errors, thresholds {}", load["node"].as_str().unwrap_or_default(), load["sent"], load["rps"].as_f64().unwrap_or(0.0), load["p95_ms"].as_f64().unwrap_or(0.0), load["error_rate"].as_f64().unwrap_or(0.0), if load["held"] == true { "held" } else { "NOT met" }))
                .collect();
            let head = format!("{} · {} · {} · started {} ms · seed {}", run["name"].as_str().unwrap_or_default(), run["experiment"].as_str().unwrap_or_default(), run["outcome"].as_str().unwrap_or_default(), run["started_ms"], run["seed"]);
            if loads.is_empty() { head } else { format!("{head}\n  {}", loads.join("\n  ")) }
        })
        .collect();
    if lines.is_empty() { "No runs.".to_string() } else { lines.join("\n") }
}

/// Two runs side by side, a load step at a time: each metric before → after, a regression marked.
fn comparison_text(comparison: &Value) -> String {
    let mut text = format!("{} → {}", comparison["a"]["name"].as_str().unwrap_or_default(), comparison["b"]["name"].as_str().unwrap_or_default());
    let steps = comparison["steps"].as_array().cloned().unwrap_or_default();
    if steps.is_empty() {
        text.push_str("\nNo load steps in these runs.");
    }
    for step in steps {
        text.push_str(&format!("\n\n{}", step["node"].as_str().unwrap_or_default()));
        if let Some(missing) = step["missing_in"].as_str() {
            text.push_str(&format!(" (not in run {missing})"));
        }
        for row in step["metrics"].as_array().into_iter().flatten() {
            let percent = row["percent"].as_f64().map(|percent| format!(" ({percent:+.1} %)")).unwrap_or_default();
            let worse = if row["worse"] == true { "  REGRESSION" } else { "" };
            text.push_str(&format!("\n  {:<10} {:>10.2} → {:>10.2}{percent}{worse}", row["metric"].as_str().unwrap_or_default(), row["a"].as_f64().unwrap_or(0.0), row["b"].as_f64().unwrap_or(0.0)));
        }
        let (before, after) = (step["thresholds_a"].as_array().cloned().unwrap_or_default(), step["thresholds_b"].as_array().cloned().unwrap_or_default());
        for (index, verdict) in after.iter().chain(before.iter().skip(after.len())).enumerate() {
            let held = |list: &[Value]| list.get(index).map(|verdict| if verdict["held"] == true { "held" } else { "not met" }).unwrap_or("—");
            text.push_str(&format!("\n  threshold {} {} {}: {} → {}", verdict["metric"].as_str().unwrap_or_default(), verdict["op"].as_str().unwrap_or_default(), verdict["value"], held(&before), held(&after)));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_has_a_schema_a_client_can_read() {
        for tool in tools() {
            assert!(tool["name"].as_str().unwrap().chars().all(|char| char.is_ascii_lowercase() || char == '_'), "{tool}");
            assert_eq!(tool["inputSchema"]["type"], "object");
            assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{tool}");
            assert!(tool["description"].as_str().unwrap().len() > 20);
            for required in tool["inputSchema"]["required"].as_array().unwrap() {
                assert!(tool["inputSchema"]["properties"].get(required.as_str().unwrap()).is_some(), "{tool}");
            }
            // The arguments are checked against it: a keyword the checker does not know would go unchecked.
            assert_eq!(crate::mcp_schema::unknown_keywords(&tool["inputSchema"]), Vec::<String>::new(), "{tool}");
        }
    }

    /// What a client decides by — run it unasked, or ask the person first — is
    /// pinned tool by tool: a tool that sends must never pass for one that reads.
    #[test]
    fn every_tool_says_what_it_does_to_the_world() {
        use Reach::{Changes, Opens, Reads};
        let expected = [
            ("describe_nodes", Reads),
            ("list_templates", Reads),
            ("get_template", Reads),
            ("validate_experiment", Reads),
            ("run_experiment", Changes),
            ("send_osc", Changes),
            ("send_udp", Changes),
            ("send_http", Changes),
            ("send_mqtt", Changes),
            ("send_ws", Changes),
            ("listen", Opens),
            ("list_signals", Reads),
            ("fire_signal", Changes),
            ("list_emulators", Reads),
            ("start_emulator", Opens),
            ("emulator_exchanges", Reads),
            ("set_emulator_down", Opens),
            ("list_runs", Reads),
            ("compare_runs", Reads),
            ("list_jobs", Reads),
            ("stop_job", Changes),
        ];
        let tools = tools();
        assert_eq!(tools.len(), expected.len(), "a new tool is added to this list with what it does");
        for (tool, (name, reach)) in tools.iter().zip(expected) {
            assert_eq!(tool["name"], name, "in this order");
            let hints = &tool["annotations"];
            let read_only = reach == Reads;
            assert_eq!(hints["readOnlyHint"], read_only, "{name}");
            assert_eq!(hints["openWorldHint"], !read_only, "{name}");
            assert_eq!(hints["destructiveHint"], reach == Changes, "{name}");
            assert_eq!(hints["idempotentHint"], read_only, "{name}");
            assert_eq!(hints["title"], tool["title"], "{name}");
        }
        assert_eq!(tools.iter().filter(|tool| tool["annotations"]["readOnlyHint"] == true).count(), 10);
    }
}
