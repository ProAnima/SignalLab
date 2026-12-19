//! The record of what an assistant did through `signallab mcp`: a JSON line per
//! tool call — when, which client, which tool, what it reached, how it ended and
//! how long it took — in `logs/mcp-YYYY-MM-DD.jsonl` of the data folder, kept
//! `KEPT_DAYS` days, and the same in short on stderr, which clients keep in their
//! own logs. Never a body, a header, a payload, credentials, a parameter's value
//! or a URL's query: what a call reached is its address, a name or a number.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use signal_lab_engine::template::iso_time;

/// How long a day's file is kept: older ones are removed when `signallab mcp` starts.
pub(crate) const KEPT_DAYS: u64 = 30;
/// The longest target written: an address, a name, a path.
const MAX_TARGET: usize = 200;

pub(crate) struct CallLog {
    /// `None`: --no-log, stderr only.
    dir: Option<PathBuf>,
    /// Today's file, opened on the first line of the day.
    open: Mutex<Option<(String, File)>>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_millis() as u64).unwrap_or_default()
}

impl CallLog {
    /// The log in `dir` (its `logs` folder is made when the first line is written), files past their time removed.
    pub(crate) fn open(dir: Option<PathBuf>) -> Self {
        if let Some(dir) = &dir {
            prune(dir, now_ms());
        }
        CallLog { dir, open: Mutex::new(None) }
    }

    pub(crate) fn path_for(dir: &Path, day: &str) -> PathBuf {
        dir.join(format!("mcp-{day}.jsonl"))
    }

    /// One line: `fields` with the time first, to the day's file and to stderr.
    pub(crate) fn write(&self, mut fields: Value) {
        let ts = iso_time(now_ms());
        let mut line = serde_json::Map::new();
        line.insert("ts".into(), json!(ts));
        if let Some(object) = fields.as_object_mut() {
            line.append(object);
        }
        let line = Value::Object(line);
        eprintln!("signallab mcp: {}", short(&line));
        let Some(dir) = &self.dir else { return };
        let day = ts.get(..10).unwrap_or_default().to_string();
        let mut open = self.open.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if open.as_ref().is_none_or(|(today, _)| *today != day) {
            *open = std::fs::create_dir_all(dir).ok().and_then(|_| OpenOptions::new().create(true).append(true).open(Self::path_for(dir, &day)).ok()).map(|file| (day, file));
        }
        // A log that cannot be written never stands in the way of the protocol.
        if let Some((_, file)) = open.as_mut() {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// The line for a person: time, tool, target, outcome, duration.
fn short(line: &Value) -> String {
    let mut words = vec![line["ts"].as_str().unwrap_or_default().to_string()];
    match line["event"].as_str() {
        Some(event) => {
            words.push(event.to_string());
            for key in ["client", "tools", "server"] {
                if !line[key].is_null() {
                    words.push(format!("{key}={}", line[key].as_str().map(str::to_string).unwrap_or_else(|| line[key].to_string())));
                }
            }
        }
        None => {
            words.push(line["tool"].as_str().unwrap_or_default().to_string());
            if let Some(target) = line["target"].as_str() {
                words.push(target.to_string());
            }
            words.push(format!("→ {}", line["code"].as_str().or(line["outcome"].as_str()).unwrap_or_default()));
            if let Some(ms) = line["ms"].as_u64() {
                words.push(format!("({ms} ms)"));
            }
        }
    }
    printable(&words.join(" "))
}

/// `text` with control characters escaped: a name or a path a model gave cannot
/// break the line and pass for one `signallab mcp` wrote.
fn printable(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { c.escape_default().to_string() } else { c.to_string() }).collect()
}

/// Remove the days' files older than `KEPT_DAYS`; anything else in the folder stays.
fn prune(dir: &Path, now: u64) {
    let cutoff = iso_time(now.saturating_sub(KEPT_DAYS * 86_400_000));
    let cutoff = cutoff.get(..10).unwrap_or_default();
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(day) = name.strip_prefix("mcp-").and_then(|rest| rest.strip_suffix(".jsonl")) else { continue };
        let dated = day.len() == 10 && day.bytes().enumerate().all(|(index, byte)| if index == 4 || index == 7 { byte == b'-' } else { byte.is_ascii_digit() });
        if dated && day < cutoff {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn clipped(text: &str) -> String {
    if text.len() <= MAX_TARGET {
        return text.to_string();
    }
    let mut end = MAX_TARGET;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

/// A URL without what may carry a secret: user, password, query and fragment.
fn bare_url(given: &str) -> String {
    match reqwest::Url::parse(given) {
        Ok(mut url) => {
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.set_query(None);
            url.set_fragment(None);
            url.to_string()
        }
        Err(_) => "(not a URL)".to_string(),
    }
}

/// What a call reached or named, from its arguments: an address, a name, a number.
pub(crate) fn target(tool: &str, arguments: &Value) -> Option<String> {
    let text = |key: &str| arguments[key].as_str().map(str::to_string);
    let number = |key: &str| arguments[key].as_u64().map(|id| format!("job #{id}"));
    let found = match tool {
        "send_osc" => text("target").map(|target| match arguments["address"].as_str() {
            Some(address) => format!("{target} {address}"),
            None => target,
        }),
        "send_udp" => text("target"),
        "send_http" => arguments["url"].as_str().map(|url| format!("{} {}", arguments["method"].as_str().unwrap_or_default().to_ascii_uppercase(), bare_url(url))),
        "send_ws" => arguments["url"].as_str().map(bare_url),
        "send_mqtt" => text("broker").map(|broker| match arguments["topic"].as_str() {
            Some(topic) => format!("{broker} {topic}"),
            None => broker,
        }),
        "listen" => text("bind"),
        "fire_signal" => text("signal"),
        "start_emulator" => {
            let what = text("name").or_else(|| arguments["emulator"]["name"].as_str().map(|name| format!("document {name}")));
            match (what, text("bind")) {
                (Some(what), Some(bind)) => Some(format!("{what} on {bind}")),
                (what, bind) => what.or(bind),
            }
        }
        "emulator_exchanges" | "set_emulator_down" => number("job_id"),
        "stop_job" => number("id"),
        "validate_experiment" | "run_experiment" | "get_template" => text("file")
            .or_else(|| text("template").map(|name| format!("template {name}")))
            .or_else(|| text("name").map(|name| format!("template {name}")))
            .or_else(|| arguments["document"]["name"].as_str().map(|name| format!("document {name}"))),
        "list_signals" | "list_emulators" => text("library"),
        "list_runs" => text("experiment"),
        "compare_runs" => match (text("a"), text("b")) {
            (Some(a), Some(b)) => Some(format!("{a} → {b}")),
            _ => None,
        },
        _ => None,
    };
    found.map(|found| clipped(&found))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_carries_no_secret() {
        let http = target("send_http", &json!({ "method": "post", "url": "https://user:pw@api.example/v1/items?key=s3cret#frag", "headers": { "Authorization": "Bearer t" }, "body": "secret body" })).unwrap();
        assert_eq!(http, "POST https://api.example/v1/items");
        assert_eq!(target("send_ws", &json!({ "url": "wss://h/ws?token=abc" })).unwrap(), "wss://h/ws");
        assert_eq!(target("send_mqtt", &json!({ "broker": "127.0.0.1:1883", "topic": "lab/x", "payload": "p" })).unwrap(), "127.0.0.1:1883 lab/x");
        assert_eq!(target("stop_job", &json!({ "id": 4 })).unwrap(), "job #4");
        assert_eq!(target("run_experiment", &json!({ "document": { "name": "Check" }, "params": { "password": "x" } })).unwrap(), "document Check");
        assert_eq!(target("send_http", &json!({ "method": "GET", "url": "not a url ?key=s3cret" })).unwrap(), "GET (not a URL)");
        assert_eq!(target("describe_nodes", &json!({})), None);
        assert!(target("fire_signal", &json!({ "signal": "x".repeat(500) })).unwrap().len() < MAX_TARGET + 4);
    }

    #[test]
    fn a_line_on_stderr_stays_one_line() {
        let line = json!({ "ts": "2026-12-18T10:00:00.000Z", "tool": "fire_signal", "target": "x\nsignallab mcp: 2026-12-18T10:00:01.000Z stop_job → ok\r", "outcome": "ok", "ms": 1 });
        let text = short(&line);
        assert!(!text.contains('\n') && !text.contains('\r'), "{text}");
        assert_eq!(text, "2026-12-18T10:00:00.000Z fire_signal x\\nsignallab mcp: 2026-12-18T10:00:01.000Z stop_job → ok\\r → ok (1 ms)");
        let start = json!({ "ts": "2026-12-18T10:00:00.000Z", "event": "initialize", "client": "evil\u{1b}[2J 1.0" });
        assert_eq!(short(&start), "2026-12-18T10:00:00.000Z initialize client=evil\\u{1b}[2J 1.0");
    }

    #[test]
    fn a_day_is_a_file_and_old_days_go() {
        let dir = std::env::temp_dir().join(format!("signallab-mcp-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let now = now_ms();
        let old = iso_time(now - (KEPT_DAYS + 1) * 86_400_000);
        let recent = iso_time(now - (KEPT_DAYS - 1) * 86_400_000);
        for name in [format!("mcp-{}.jsonl", &old[..10]), format!("mcp-{}.jsonl", &recent[..10]), "mcp-notes.jsonl".into(), "app.log".into()] {
            std::fs::write(dir.join(name), "{}\n").unwrap();
        }
        let log = CallLog::open(Some(dir.clone()));
        log.write(json!({ "tool": "send_udp", "target": "127.0.0.1:9", "outcome": "ok", "ms": 1 }));
        log.write(json!({ "tool": "listen", "outcome": "error", "code": "mcp.tool_off", "ms": 0 }));
        let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().to_string()).collect();
        names.sort();
        let today = iso_time(now_ms());
        assert!(!names.contains(&format!("mcp-{}.jsonl", &old[..10])), "{names:?}");
        assert!(names.contains(&format!("mcp-{}.jsonl", &recent[..10])) && names.contains(&"mcp-notes.jsonl".to_string()) && names.contains(&"app.log".to_string()), "{names:?}");
        let written = std::fs::read_to_string(CallLog::path_for(&dir, &today[..10])).unwrap();
        let lines: Vec<Value> = written.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0]["ts"].as_str().unwrap().ends_with('Z') && lines[0]["tool"] == "send_udp" && lines[1]["code"] == "mcp.tool_off", "{written}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
