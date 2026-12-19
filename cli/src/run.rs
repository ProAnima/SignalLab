//! `signallab run`, `validate` and `templates`: experiments given as files or
//! bundled template names, run one after another in this process or on a
//! server, printed as they go, summed up at the end.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use signal_lab_engine::egress::Egress;
use signal_lab_engine::error::EngineError;
use signal_lab_engine::load::{shown, LoadMetrics, Metric};
use signal_lab_engine::experiment::Experiment;
use signal_lab_engine::experiment_files;
use signal_lab_engine::experiment_run::{Progress, RunOptions};
use signal_lab_engine::response_checks::{Verdict, VerdictState};
use signal_lab_engine::host::NoEvents;
use signal_lab_engine::secrets::{FileStore, SecretStore, SystemStore};
use signal_lab_engine::{paths, Capture, Host, Mode, Service};

use crate::fail::{Exit, Failure};
use crate::i18n::{Texts, TEMPLATES};
use crate::matrix::{self, Combination};
use crate::remote::Remote;
use crate::{junit, params, Ctx, Experiments, Place, RunArgs, SecretSource, ValidateArgs};

/// Where secrets are read from in a container (the Docker secrets layout), as on a server.
const DEFAULT_SECRETS_DIR: &str = "/run/secrets/signallab";

/// One experiment as given: its label (the argument) and its document.
pub struct Input {
    pub label: String,
    pub document: Experiment,
}

/// One step of a run, as the engine and the server report it.
#[derive(Deserialize, Clone, Debug)]
pub struct Step {
    pub ts: u64,
    pub node_id: String,
    pub state: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub message_key: Option<String>,
    #[serde(default)]
    pub message_params: Value,
    #[serde(default)]
    pub error: Option<EngineError>,
    /// What a load measured, on its last step.
    #[serde(default)]
    pub load: Option<LoadMetrics>,
    /// What a schema or security check judged, rule by rule.
    #[serde(default)]
    pub verdicts: Option<Vec<Verdict>>,
}

/// The end of a run.
#[derive(Deserialize, Clone, Debug)]
pub struct Ended {
    pub experiment: String,
    pub outcome: String,
    pub seed: u64,
    #[serde(default)]
    pub profile: Option<String>,
    pub started_ms: u64,
    pub ended_ms: u64,
    #[serde(default)]
    pub error: Option<EngineError>,
    #[serde(default)]
    pub steps: Vec<Step>,
    /// What each Emulator node received: `{node, name, protocol, local, counts}`.
    #[serde(default)]
    pub emulators: Vec<Value>,
    /// What each Impairment node's relay did: `{node, listen, target, counts, phases}`.
    #[serde(default)]
    pub impairments: Vec<Value>,
    #[serde(default)]
    pub report_path: Option<String>,
    #[serde(default)]
    pub report_error: Option<EngineError>,
}

/// What became of one experiment (one combination of the matrix).
pub struct Record {
    /// `file [name=value, …]`: the file and its combination, as people read it.
    pub label: String,
    /// The file (or template) as it was given.
    pub file: String,
    /// The values of the matrix it ran with; empty without one.
    pub matrix: Combination,
    pub document: Experiment,
    pub outcome: Result<Ended, Failure>,
    /// Where its report is now: copied by --report, or kept in --data-dir or on the server.
    pub report: Option<String>,
}

impl Record {
    pub fn exit(&self) -> Exit {
        match &self.outcome {
            Ok(ended) if ended.outcome == "passed" => Exit::Passed,
            Ok(_) => Exit::Failed,
            Err(failure) => failure.exit,
        }
    }
}

/// Where experiments run (and, for `signallab mcp`, where sends go). Here, `egress`
/// is what every command and run may reach (`keep_to`); on a server, the list
/// travels with each request and the server's engine keeps to it.
pub(crate) enum Engine {
    Here { service: Service, temporary: Option<PathBuf>, egress: Egress },
    Server(Remote),
}

impl Engine {
    /// The engine in this process: its data folder chosen first, secrets from files or the system store.
    pub(crate) fn here(place: &Place, data_dir: Option<&Path>) -> Result<Engine, Failure> {
        let (dir, temporary) = match data_dir {
            Some(dir) => (dir.to_path_buf(), None),
            None => {
                let dir = std::env::temp_dir().join(format!("signallab-{}-{:08x}", std::process::id(), rand::random::<u32>()));
                (dir.clone(), Some(dir))
            }
        };
        std::fs::create_dir_all(&dir).map_err(|error| Failure::environment(EngineError::new("file.io").with("path", dir.display()).because(error)))?;
        paths::set_data_dir(dir);
        let store: Arc<dyn SecretStore> = match place.secrets {
            SecretSource::System => Arc::new(SystemStore),
            SecretSource::Files => {
                let folder = place.secrets_dir.clone().or_else(|| Some(PathBuf::from(DEFAULT_SECRETS_DIR)).filter(|dir| dir.is_dir()));
                Arc::new(FileStore::new(folder))
            }
        };
        let host = Host::new(Arc::new(NoEvents), Capture::new());
        Ok(Engine::Here { service: Service::new(host, Mode::Server, store), temporary, egress: Egress::any() })
    }

    /// Every command and run from now on reaches only what `egress` allows (`signallab mcp --allow`).
    pub(crate) fn keep_to(&mut self, egress: Egress) {
        match self {
            Engine::Here { egress: mine, .. } => *mine = egress,
            Engine::Server(remote) => remote.keep_to(&egress),
        }
    }

    pub(crate) fn new(place: &Place, data_dir: Option<&Path>) -> Result<Engine, Failure> {
        match &place.server {
            Some(url) => Ok(Engine::Server(Remote::new(url, place.token_file.as_deref())?)),
            None => Engine::here(place, data_dir),
        }
    }

    /// The editor's check: problems that stop a run are the error, the other profiles' come back.
    pub(crate) async fn validate(&self, document: &Experiment, overrides: &BTreeMap<String, String>) -> Result<Vec<Value>, Failure> {
        let args = json!({ "document": document, "overrides": overrides });
        let issues = match self {
            Engine::Here { service, egress, .. } => service.invoke_within("experiment_validate", args, egress).await.map_err(|failure| match failure {
                signal_lab_engine::Failure::Engine(error) => Failure::starting(error),
            })?,
            Engine::Server(remote) => remote.invoke("experiment_validate", &args).await?,
        };
        Ok(issues.as_array().cloned().unwrap_or_default())
    }

    /// Run `document`; `line` gets every `started`, `step` and `ended` as it happens.
    /// One command of the engine's table, here or on the server; a refusal is the command's own failure.
    pub(crate) async fn invoke(&self, command: &str, args: Value) -> Result<Value, Failure> {
        match self {
            Engine::Here { service, egress, .. } => service.invoke_within(command, args, egress).await.map_err(|failure| match failure {
                signal_lab_engine::Failure::Engine(error) => Failure::sending(error),
            }),
            Engine::Server(remote) => remote.invoke(command, &args).await,
        }
    }

    pub(crate) async fn run(&self, document: Experiment, options: RunOptions, line: &mut (dyn FnMut(&str, &Value) + Send)) -> Result<Value, Failure> {
        match self {
            Engine::Here { service, egress, .. } => {
                let mut handle = service.run_within(document, options, egress).await.map_err(Failure::starting)?;
                line("started", &serde_json::to_value(&handle.started).unwrap_or_default());
                loop {
                    match handle.next().await {
                        Some(Progress::Step(step)) => line("step", &serde_json::to_value(&step).unwrap_or_default()),
                        Some(Progress::Ended(result)) => {
                            let value = serde_json::to_value(&result).unwrap_or_default();
                            line("ended", &value);
                            return Ok(value);
                        }
                        None => unreachable!("a followed run ends before it says nothing more"),
                    }
                }
            }
            Engine::Server(remote) => {
                let document = serde_json::to_value(&document).unwrap_or_default();
                let request = Remote::run_request(&document, &options.overrides, options.seed, options.limit.map(|limit| limit.as_secs()));
                remote.run(&request, line).await
            }
        }
    }

    /// Put the report of a run at `to`.
    async fn copy_report(&self, report: &str, to: &Path) -> Result<(), Failure> {
        if let Some(parent) = to.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|error| Failure::invalid(EngineError::new("file.io").with("path", parent.display()).because(error)))?;
        }
        match self {
            Engine::Here { .. } => std::fs::copy(report, to)
                .map(|_| ())
                .map_err(|error| Failure::invalid(EngineError::new("file.io").with("path", to.display()).because(error))),
            Engine::Server(remote) => remote.download(report, to).await,
        }
    }

    /// Reports stay where a person can find them: in --data-dir, on the server; a temporary folder goes.
    fn keeps_reports(&self) -> bool {
        !matches!(self, Engine::Here { temporary: Some(_), .. })
    }

    pub(crate) fn remote(&self) -> bool {
        matches!(self, Engine::Server(_))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        if let Engine::Here { temporary: Some(dir), .. } = self {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// A file, else a bundled template by name.
pub(crate) fn read_input(label: &str) -> Result<Input, Failure> {
    let path = Path::new(label);
    let text = if path.is_file() {
        std::fs::read_to_string(path).map_err(|error| Failure::invalid(EngineError::new("file.io").with("path", path.display()).because(error)))?
    } else if let Some((_, text)) = TEMPLATES.iter().find(|(name, _)| *name == label.strip_suffix(".json").unwrap_or(label)) {
        text.to_string()
    } else if path.exists() {
        return Err(Failure::invalid(EngineError::new("file.io").with("path", path.display())));
    } else {
        return Err(Failure::invalid(EngineError::new("cli.file_unknown").with("name", label)));
    };
    // Read as the app imports a file: older versions are migrated, a broken one refused.
    let document = experiment_files::parse(&text).map_err(Failure::invalid)?;
    Ok(Input { label: label.to_string(), document })
}

/// `NAME=VALUE` pairs.
pub(crate) fn parse_params(given: &[String]) -> Result<Vec<(String, String)>, Failure> {
    given
        .iter()
        .map(|pair| match pair.split_once('=') {
            Some((name, value)) if !name.trim().is_empty() => Ok((name.trim().to_string(), value.to_string())),
            _ => Err(Failure::invalid(EngineError::new("cli.param_invalid").with("value", pair))),
        })
        .collect()
}

/// An experiment ready to run: once per combination of the matrix it has.
struct Prepared {
    /// Labelled with its combination: `file [name=value, …]`.
    input: Input,
    /// The argument it came from, for the report's file name.
    file: String,
    overrides: BTreeMap<String, String>,
    combination: Combination,
}

/// Every input, its profile applied, once per combination of the matrix, and
/// the values each run takes: a value — of --param or of the matrix — applies
/// to the experiments that have that parameter and must name a parameter of
/// at least one of them. An experiment without a matrix parameter runs once,
/// not once per value it would ignore. A failure names the input it is about.
fn prepare(experiments: &Experiments) -> Result<Vec<Prepared>, (String, Failure)> {
    let params = parse_params(&experiments.params).map_err(|failure| (String::new(), failure))?;
    let combinations = matrix::combinations(&experiments.matrix, experiments.matrix_file.as_deref()).map_err(|failure| (String::new(), failure))?;
    let matrixed = matrix::names(&combinations);
    if let Some((name, _)) = params.iter().find(|(name, _)| matrixed.contains(name)) {
        return Err((String::new(), Failure::invalid(EngineError::new("cli.matrix_conflict").with("name", name))));
    }
    let mut inputs = Vec::new();
    for label in &experiments.files {
        let mut input = read_input(label).map_err(|failure| (label.clone(), failure))?;
        if let Some(profile) = &experiments.profile {
            input.document.profile = (!profile.is_empty()).then(|| profile.clone());
        }
        inputs.push(input);
    }
    let unknown = |name: &String| !inputs.iter().any(|input| input.document.params.iter().any(|param| &param.name == name));
    let label = || if inputs.len() == 1 { inputs[0].label.clone() } else { String::new() };
    if let Some((name, _)) = params.iter().find(|(name, _)| unknown(name)) {
        return Err((label(), Failure::invalid(EngineError::new("run.override_unknown").with("name", name))));
    }
    if let Some(name) = matrixed.iter().find(|name| unknown(name)) {
        return Err((label(), Failure::invalid(EngineError::new("cli.matrix_unknown").with("name", name))));
    }
    let mut prepared = Vec::new();
    for input in inputs {
        let known: BTreeSet<&str> = input.document.params.iter().map(|param| param.name.as_str()).collect();
        let mut seen: Vec<Combination> = Vec::new();
        for combination in &combinations {
            let own: Combination = combination.iter().filter(|(name, _)| known.contains(name.as_str())).cloned().collect();
            if seen.contains(&own) {
                continue;
            }
            seen.push(own.clone());
            let mut overrides: BTreeMap<String, String> = params.iter().filter(|(name, _)| known.contains(name.as_str())).cloned().collect();
            overrides.extend(own.iter().cloned());
            let label = matrix::label(&input.label, &own);
            prepared.push(Prepared { input: Input { label, document: input.document.clone() }, file: input.label.clone(), overrides, combination: own });
        }
    }
    Ok(prepared)
}

/// `label: ` before a message about one experiment.
fn about(label: &str) -> String {
    if label.is_empty() {
        String::new()
    } else {
        format!("{label}: ")
    }
}

/// Prints a run as it goes: steps on stderr like the app's timeline, or JSON lines on stdout.
struct Printer<'a> {
    ctx: &'a Ctx,
    label: &'a str,
    file: &'a str,
    combination: &'a Combination,
    document: &'a Experiment,
    first_ts: Option<u64>,
    width: usize,
}

impl<'a> Printer<'a> {
    fn new(ctx: &'a Ctx, prepared: &'a Prepared) -> Self {
        let document = &prepared.input.document;
        let width = document.nodes.iter().map(|node| node_label(&ctx.texts, document, &node.id).chars().count()).max().unwrap_or(0);
        Printer { ctx, label: &prepared.input.label, file: &prepared.file, combination: &prepared.combination, document, first_ts: None, width }
    }

    fn line(&mut self, kind: &str, value: &Value) {
        if self.ctx.json {
            let mut value = value.clone();
            if let Value::Object(map) = &mut value {
                map.insert("type".into(), kind.into());
                if kind != "step" {
                    about_json(map, self.file, self.combination);
                }
            }
            println!("{value}");
            return;
        }
        let texts = &self.ctx.texts;
        match kind {
            "started" => {
                let mut values = params! {
                    "name" => value["experiment"].as_str().unwrap_or_default(),
                    "file" => self.label,
                    "seed" => value["seed"].as_u64().unwrap_or_default(),
                };
                let key = match value["profile"].as_str() {
                    Some(profile) => {
                        values.insert("profile".into(), profile.into());
                        "cli.startedProfile"
                    }
                    None => "cli.started",
                };
                eprintln!("▶ {}", texts.t(key, &values));
            }
            "step" => {
                let Ok(step) = serde_json::from_value::<Step>(value.clone()) else { return };
                let first = *self.first_ts.get_or_insert(step.ts);
                let at = step.ts.saturating_sub(first) as f64 / 1000.0;
                let label = node_label(texts, self.document, &step.node_id);
                let said = step_text(texts, &step);
                let state = texts.plain(&format!("exp.{}", step.state));
                let text = if said.is_empty() { state } else { format!("{state} · {said}") };
                eprintln!("  {at:>8.3}  {label:<width$}  {text}", width = self.width);
                for verdict in step_lines(texts, &step) {
                    eprintln!("  {:>8}  {:<width$}    {verdict}", "", "", width = self.width);
                }
            }
            _ => {}
        }
    }
}

/// A combination as JSON: `{"name": "value", …}`.
fn matrix_value(combination: &Combination) -> Value {
    Value::Object(combination.iter().map(|(name, value)| (name.clone(), Value::String(value.clone()))).collect())
}

/// What a JSON line is about: `file` as it was given, and `matrix`, its combination, when there is one.
fn about_json(map: &mut serde_json::Map<String, Value>, file: &str, combination: &Combination) {
    map.insert("file".into(), file.into());
    if !combination.is_empty() {
        map.insert("matrix".into(), matrix_value(combination));
    }
}

/// A run --fail-fast never started: a skipped suite of the JUnit report.
pub struct NotStarted {
    pub file: String,
    pub matrix: Combination,
    pub document: Experiment,
}

/// How a run is named in its summary: the experiment, and its combination.
pub fn run_name(experiment: &str, combination: &Combination) -> String {
    matrix::label(experiment, combination)
}

/// A node as the app names it: the name of its type.
pub fn node_label(texts: &Texts, document: &Experiment, id: &str) -> String {
    match document.nodes.iter().find(|node| node.id == id) {
        Some(node) => {
            let kind = serde_json::to_value(&node.kind).ok().and_then(|value| value["type"].as_str().map(str::to_string)).unwrap_or_default();
            texts.node_label(&kind)
        }
        None => id.to_string(),
    }
}

/// Each threshold of a load, held or not, as the app's result shows it: `✓ p95 < 300 ms · 212 ms`.
pub fn verdict_lines(texts: &Texts, load: &LoadMetrics) -> Vec<String> {
    load.thresholds
        .iter()
        .map(|verdict| {
            let value = |number: f64| match verdict.metric {
                Metric::ErrorRate => format!("{} %", shown(number)),
                Metric::Rps => format!("{}{}", shown(number), texts.plain("unit.perSecond")),
                Metric::Missed => shown(number),
                _ => format!("{} {}", shown(number), texts.plain("unit.ms")),
            };
            let metric = texts.plain(&format!("exp.metric.{}", verdict.metric.code()));
            format!("{} {metric} {} {} · {}", if verdict.held { "✓" } else { "✕" }, verdict.op.symbol(), value(verdict.value), value(verdict.actual))
        })
        .collect()
}

/// Each verdict of a schema or security check, as the app's result lists it:
/// `✕ CORS · Origin https://x.example echoed back with …`; a rule that did not
/// apply is marked `–`.
pub fn check_lines(texts: &Texts, verdicts: &[Verdict]) -> Vec<String> {
    verdicts
        .iter()
        .map(|verdict| {
            let mark = match verdict.state {
                VerdictState::Passed => "✓",
                VerdictState::Failed => "✕",
                VerdictState::Skipped => "–",
            };
            let params = texts.message_params(&serde_json::to_value(&verdict.params).unwrap_or_default());
            let said = texts.t(&format!("exp.verdict.{}.{}", verdict.rule, verdict.reason), &params);
            let rule = format!("exp.rule.{}", verdict.rule);
            if texts.has(&rule) { format!("{mark} {} · {said}", texts.plain(&rule)) } else { format!("{mark} {said}") }
        })
        .collect()
}

/// The lines under a step: a load's thresholds, a check's verdicts.
pub fn step_lines(texts: &Texts, step: &Step) -> Vec<String> {
    let mut lines = step.load.as_ref().map(|load| verdict_lines(texts, load)).unwrap_or_default();
    lines.extend(step.verdicts.as_deref().map(|verdicts| check_lines(texts, verdicts)).unwrap_or_default());
    lines
}

/// What a step did or why it failed, in words — the app's timeline row.
pub fn step_text(texts: &Texts, step: &Step) -> String {
    let said = match &step.message_key {
        Some(key) => texts.t(key, &texts.message_params(&step.message_params)),
        None => step.detail.clone(),
    };
    let described = step.error.as_ref().map(|error| texts.describe(error, &["cli.err."], &|_| None).text);
    match (step.state.as_str(), described) {
        ("retry", Some(error)) => format!("{said} — {error}"),
        (_, Some(error)) => error,
        _ => said,
    }
}

/// The run's failure in words, located by node.
pub(crate) fn failure_text(texts: &Texts, document: &Experiment, error: &EngineError, remote: bool) -> (String, Option<String>) {
    let wording: &[&str] = if remote { &["cli.serverErr.", "cli.err."] } else { &["cli.err."] };
    let described = texts.describe(error, wording, &|id| document.nodes.iter().any(|node| node.id == id).then(|| node_label(texts, document, id)));
    (described.text, described.detail)
}

/// Where the report of experiment `index` of `count` goes under --report.
fn report_target(report: &Path, index: usize, count: usize, label: &str) -> PathBuf {
    if count == 1 {
        return report.to_path_buf();
    }
    let stem: String = Path::new(label)
        .file_stem()
        .map(|stem| stem.to_string_lossy().chars().map(|char| if char.is_alphanumeric() || "-_.".contains(char) { char } else { '_' }).collect())
        .unwrap_or_else(|| "run".into());
    report.join(format!("{:02}-{stem}.json", index + 1))
}

pub async fn run(ctx: &Ctx, args: RunArgs) -> Exit {
    let prepared = match prepare(&args.experiments) {
        Ok(prepared) => prepared,
        Err((label, failure)) => return failure.report(ctx, &about(&label)),
    };
    let engine = match Engine::new(&args.place, args.data_dir.as_deref()) {
        Ok(engine) => engine,
        Err(failure) => return failure.report(ctx, ""),
    };
    // Every experiment, every combination, would start before any runs: a broken third one stops the first too.
    for prepared in &prepared {
        if let Err(failure) = engine.validate(&prepared.input.document, &prepared.overrides).await {
            return failure.report(ctx, &about(&prepared.input.label));
        }
    }

    let count = prepared.len();
    let mut records = Vec::new();
    let mut worst = Exit::Passed;
    let mut queue = prepared.into_iter().enumerate();
    for (index, prepared) in queue.by_ref() {
        let options = RunOptions { overrides: prepared.overrides.clone(), seed: args.seed, limit: args.timeout.map(Duration::from_secs) };
        let outcome = {
            let mut printer = Printer::new(ctx, &prepared);
            engine.run(prepared.input.document.clone(), options, &mut |kind, value| printer.line(kind, value)).await
        };
        let outcome = outcome.and_then(|value| {
            serde_json::from_value::<Ended>(value).map_err(|error| Failure::environment(EngineError::new("cli.server_reply").with("url", "").with("status", 200).because(error)))
        });
        let Prepared { input, file, combination, .. } = prepared;
        let mut record = Record { label: input.label, file, matrix: combination, document: input.document, outcome, report: None };
        if let Ok(ended) = &record.outcome {
            summarize(ctx, &record, ended, engine.remote());
            if let Some(report) = &ended.report_path {
                record.report = engine.keeps_reports().then(|| report.clone());
                if let Some(target) = &args.report {
                    let target = report_target(target, index, count, &record.file);
                    match engine.copy_report(report, &target).await {
                        Ok(()) => record.report = Some(target.display().to_string()),
                        Err(failure) => worst = worst.max(failure.report(ctx, "")),
                    }
                }
            }
            if let Some(path) = &record.report {
                ctx.say(&format!("  {}", ctx.texts.t("cli.report", &params! { "path" => path.as_str() })));
            }
        } else if let Err(failure) = &record.outcome {
            if ctx.json {
                let mut line = json!({ "type": "error", "error": failure.error, "exit_code": failure.exit.code() });
                if let Value::Object(map) = &mut line {
                    about_json(map, &record.file, &record.matrix);
                }
                println!("{line}");
            } else {
                for line in failure.lines(ctx, &format!("✖ {}", about(&record.label))) {
                    eprintln!("{line}");
                }
            }
        }
        worst = worst.max(record.exit());
        let stop = args.fail_fast && record.exit() != Exit::Passed;
        records.push(record);
        if stop {
            break;
        }
    }
    let skipped: Vec<NotStarted> = queue.map(|(_, prepared)| NotStarted { file: prepared.file, matrix: prepared.combination, document: prepared.input.document }).collect();
    let not_started = count - records.len();
    if not_started > 0 {
        ctx.say(&ctx.texts.t("cli.notStarted", &params! { "n" => not_started }));
    }

    if let Some(path) = &args.junit {
        let xml = junit::write(&ctx.texts, &records, &skipped, engine.remote());
        let written = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(path, xml));
        match written {
            Ok(()) => ctx.say(&ctx.texts.t("cli.junit", &params! { "path" => path.display().to_string() })),
            Err(error) => worst = worst.max(Failure::invalid(EngineError::new("file.io").with("path", path.display()).because(error)).report(ctx, "")),
        }
    }
    let passed = records.iter().filter(|record| record.exit() == Exit::Passed).count();
    if ctx.json {
        println!("{}", json!({ "type": "summary", "total": records.len(), "passed": passed, "failed": records.len() - passed, "not_started": not_started, "exit_code": worst.code() }));
    } else if records.len() > 1 {
        // Each run's verdict on one line, then the count: what a pipeline log is read for.
        for record in &records {
            let mark = match record.exit() { Exit::Passed => "✔", _ => "✖" };
            let time = record.outcome.as_ref().map(|ended| format!(" · {}", duration(&ctx.texts, ended.ended_ms.saturating_sub(ended.started_ms)))).unwrap_or_default();
            println!("  {mark} {}{time}", record.label);
        }
        println!("{}", ctx.texts.t("cli.summary", &params! { "n" => records.len(), "passed" => passed, "failed" => records.len() - passed }));
    }
    worst
}

/// How long a run took, as a person reads it: milliseconds under a second, else seconds.
pub fn duration(texts: &Texts, ms: u64) -> String {
    if ms < 1000 {
        format!("{} {}", crate::i18n::format_number(ms as f64, texts.lang), texts.plain("unit.ms"))
    } else {
        let seconds = (ms as f64 / 10.0).round() / 100.0;
        format!("{} {}", crate::i18n::format_number(seconds, texts.lang), texts.plain("unit.s"))
    }
}

/// One line per experiment on stdout; why it failed and its seed on stderr.
/// `127.0.0.1:9010 → 127.0.0.1:9000: 120 received, 30 dropped, 0 throttled ·
/// lan 0.0–2.0 s 40/40, offline 2.0–4.0 s 0/40, lan 4.0–6.0 s 40/40` — the
/// phases as forwarded / received, in the notation of the timeline.
pub(crate) fn impairment_line(texts: &Texts, impairment: &Value) -> String {
    let counts = &impairment["counts"];
    let line = if impairment["protocol"] == "tcp" {
        // A TCP relay moves chunks of streams: connections, resets and half-open ones are its news, and nothing is dropped.
        texts.t(
            "cli.impairmentSummaryTcp",
            &params! {
                "listen" => impairment["listen"].as_str().unwrap_or_default(),
                "target" => impairment["target"].as_str().unwrap_or_default(),
                "received" => &counts["received"],
                "connections" => counts["connections"].as_u64().unwrap_or_default(),
                "reset" => counts["reset"].as_u64().unwrap_or_default(),
                "stalled" => counts["stalled"].as_u64().unwrap_or_default(),
                "throttled" => &counts["throttled"],
            },
        )
    } else {
        texts.t(
            "cli.impairmentSummary",
            &params! {
                "listen" => impairment["listen"].as_str().unwrap_or_default(),
                "target" => impairment["target"].as_str().unwrap_or_default(),
                "received" => &counts["received"],
                "dropped" => &counts["dropped"],
                "throttled" => &counts["throttled"],
            },
        )
    };
    let seconds = |ms: &Value| format!("{:.1}", ms.as_u64().unwrap_or_default() as f64 / 1000.0);
    let phases: Vec<String> = impairment["phases"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|phase| format!("{} {}–{} s {}/{}", phase["profile"].as_str().unwrap_or_default(), seconds(&phase["from_ms"]), seconds(&phase["to_ms"]), phase["counts"]["forwarded"], phase["counts"]["received"]))
        .collect();
    if phases.is_empty() { line } else { format!("{line} · {}", phases.join(", ")) }
}

fn summarize(ctx: &Ctx, record: &Record, ended: &Ended, remote: bool) {
    if ctx.json {
        return;
    }
    let texts = &ctx.texts;
    let name = run_name(&ended.experiment, &record.matrix);
    let values = params! { "name" => name.as_str(), "time" => duration(texts, ended.ended_ms.saturating_sub(ended.started_ms)), "seed" => ended.seed };
    match ended.outcome.as_str() {
        "passed" => println!("✔ {}", texts.t("cli.passed", &values)),
        "stopped" => println!("■ {}", texts.t("cli.stopped", &values)),
        _ => {
            let (text, detail) = match &ended.error {
                Some(error) => failure_text(texts, &record.document, error, remote),
                None => (texts.plain("exp.failed"), None),
            };
            let mut values = values;
            values.insert("error".into(), text.into());
            println!("✖ {}", texts.t("cli.failed", &values));
            if let Some(detail) = detail {
                eprintln!("  {}: {detail}", texts.plain("err.details"));
            }
            eprintln!("  {}", texts.t("cli.rerun", &params! { "seed" => ended.seed }));
        }
    }
    // What the dependencies the run played were asked: the proof a mock was called.
    for emulator in &ended.emulators {
        eprintln!("  {}", crate::emulate::counts_line(texts, emulator["name"].as_str().unwrap_or_default(), &emulator["counts"]));
    }
    // And what the network was put through, phase by phase.
    for impairment in &ended.impairments {
        eprintln!("  {}", impairment_line(texts, impairment));
    }
    if let Some(error) = &ended.report_error {
        eprintln!("  {}", texts.describe(error, &["cli.err."], &|_| None).text);
    }
    // GitHub Actions shows this on the run's page, next to the failing step.
    if ended.outcome != "passed" && std::env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true") {
        let error = ended.error.as_ref().map(|error| failure_text(texts, &record.document, error, remote).0).unwrap_or_else(|| texts.plain(&format!("exp.{}", ended.outcome)));
        let escape = |text: &str| text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
        println!("::error title={}::{}", escape(&format!("Signal Lab · {}", ended.experiment)).replace(',', "%2C").replace(':', "%3A"), escape(&format!("{}: {error}", record.label)));
    }
}

pub async fn validate(ctx: &Ctx, args: ValidateArgs) -> Exit {
    let prepared = match prepare(&args.experiments) {
        Ok(prepared) => prepared,
        Err((label, failure)) => return failure.report(ctx, &about(&label)),
    };
    let engine = match Engine::new(&args.place, None) {
        Ok(engine) => engine,
        Err(failure) => return failure.report(ctx, ""),
    };
    let texts = &ctx.texts;
    let mut worst = Exit::Passed;
    for Prepared { input, overrides, file, combination } in &prepared {
        let result = engine.validate(&input.document, overrides).await;
        if ctx.json {
            let mut line = match &result {
                Ok(issues) => json!({ "experiment": input.document.name, "valid": true, "profile_issues": issues }),
                Err(failure) => json!({ "experiment": input.document.name, "valid": false, "error": failure.error, "exit_code": failure.exit.code() }),
            };
            if let Value::Object(map) = &mut line {
                about_json(map, file, combination);
            }
            println!("{line}");
        }
        match result {
            Ok(issues) => {
                if !ctx.json {
                    println!("✔ {}", texts.t("cli.valid", &params! { "file" => input.label.as_str(), "name" => input.document.name.as_str() }));
                }
                for issue in issues {
                    let Ok(error) = serde_json::from_value::<EngineError>(issue["error"].clone()) else { continue };
                    let profile = issue["profile"].as_str().map(str::to_string).unwrap_or_else(|| texts.plain("exp.noProfile"));
                    let (text, _) = failure_text(texts, &input.document, &error, engine.remote());
                    ctx.say(&format!("  {profile}: {}", texts.t("exp.profileIssue", &params! { "error" => text })));
                }
            }
            Err(failure) => {
                if !ctx.json {
                    let (text, detail) = failure_text(texts, &input.document, &failure.error, failure.remote);
                    println!("✖ {}{text}", about(&input.label));
                    if let Some(detail) = detail {
                        eprintln!("  {}: {detail}", texts.plain("err.details"));
                    }
                }
                worst = worst.max(failure.exit);
            }
        }
    }
    worst
}

pub fn templates(ctx: &Ctx) -> Exit {
    let listed: Vec<(&str, String)> = TEMPLATES
        .iter()
        .map(|(name, text)| (*name, experiment_files::parse(text).map(|document| document.name).unwrap_or_default()))
        .collect();
    if ctx.json {
        let list: Vec<Value> = listed.iter().map(|(name, experiment)| json!({ "name": name, "experiment": experiment })).collect();
        println!("{}", Value::Array(list));
    } else {
        let width = listed.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
        for (name, experiment) in listed {
            println!("{name:<width$}  {experiment}");
        }
    }
    Exit::Passed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_reads_in_milliseconds_or_seconds() {
        let (en, ru) = (Texts::new(crate::i18n::Lang::En), Texts::new(crate::i18n::Lang::Ru));
        assert_eq!(duration(&en, 2), "2 ms");
        assert_eq!(duration(&en, 1250), "1.25 s");
        assert_eq!(duration(&ru, 1250), "1,25 с");
        assert_eq!(duration(&en, 61_005), "61.01 s");
    }

    #[test]
    fn values_are_name_equals_value() {
        assert_eq!(parse_params(&["a=1".into(), "url=http://x/?q=1".into(), "empty=".into()]).unwrap(), [("a".into(), "1".into()), ("url".into(), "http://x/?q=1".into()), ("empty".into(), String::new())]);
        for bad in ["novalue", "=x"] {
            assert_eq!(parse_params(&[bad.into()]).unwrap_err().error.code, "cli.param_invalid", "{bad}");
        }
    }

    #[test]
    fn a_value_applies_where_its_parameter_is_and_must_be_somewhere() {
        let experiments = |params: &[&str]| Experiments {
            files: vec!["osc-ping-reply".into(), "empty".into()],
            params: params.iter().map(|param| param.to_string()).collect(),
            profile: None,
            matrix: Vec::new(),
            matrix_file: None,
        };
        let prepared = prepare(&experiments(&["device=10.0.0.5:9000"])).unwrap();
        assert_eq!(prepared[0].overrides["device"], "10.0.0.5:9000");
        assert!(prepared[1].overrides.is_empty(), "the empty template has no such parameter and takes nothing");
        let (_, failure) = prepare(&experiments(&["devise=x"])).err().unwrap();
        assert_eq!((failure.error.code.as_str(), failure.exit), ("run.override_unknown", Exit::Invalid));
        let (label, failure) = prepare(&Experiments { files: vec!["no-such-thing".into()], params: vec![], profile: None, matrix: Vec::new(), matrix_file: None }).err().unwrap();
        assert_eq!((label.as_str(), failure.error.code.as_str()), ("no-such-thing", "cli.file_unknown"));
    }

    #[test]
    fn a_matrix_runs_an_experiment_once_per_combination_it_has() {
        let given = |matrix: &[&str], params: &[&str]| Experiments {
            files: vec!["osc-ping-reply".into(), "empty".into()],
            params: params.iter().map(|param| param.to_string()).collect(),
            profile: None,
            matrix: matrix.iter().map(|axis| axis.to_string()).collect(),
            matrix_file: None,
        };
        let prepared = prepare(&given(&["device=10.0.0.5:9000,10.0.0.6:9000"], &[])).unwrap();
        let labels: Vec<&str> = prepared.iter().map(|prepared| prepared.input.label.as_str()).collect();
        assert_eq!(labels, ["osc-ping-reply [device=10.0.0.5:9000]", "osc-ping-reply [device=10.0.0.6:9000]", "empty"], "the empty template ignores device: it runs once");
        assert_eq!((prepared[1].overrides["device"].as_str(), prepared[1].file.as_str()), ("10.0.0.6:9000", "osc-ping-reply"));
        let (_, failure) = prepare(&given(&["device=a"], &["device=b"])).err().unwrap();
        assert_eq!(failure.error.code, "cli.matrix_conflict", "a name set twice is refused");
        let (_, failure) = prepare(&given(&["nobody=a,b"], &[])).err().unwrap();
        assert_eq!((failure.error.code.as_str(), failure.error.params["name"].as_str()), ("cli.matrix_unknown", "nobody"), "said as the matrix's, not --param's");
    }

    /// A UDP relay moves datagrams; a TCP relay moves chunks of streams, so its line says so.
    #[test]
    fn a_relays_summary_names_what_its_protocol_moves() {
        let en = Texts::new(crate::i18n::Lang::En);
        let udp = json!({ "listen": "127.0.0.1:9010", "target": "127.0.0.1:9000", "counts": { "received": 120, "forwarded": 90, "dropped": 30, "throttled": 0 },
            "phases": [{ "profile": "lan", "from_ms": 0, "to_ms": 2000, "counts": { "received": 40, "forwarded": 40 } }] });
        assert_eq!(impairment_line(&en, &udp), "127.0.0.1:9010 → 127.0.0.1:9000: 120 datagrams, 30 dropped, 0 throttled · lan 0.0–2.0 s 40/40");
        let tcp = json!({ "protocol": "tcp", "listen": "127.0.0.1:9010", "target": "127.0.0.1:9000", "counts": { "received": 7, "forwarded": 7, "dropped": 0, "throttled": 2, "connections": 1, "reset": 0, "stalled": 1 }, "phases": [] });
        let said = impairment_line(&en, &tcp);
        assert_eq!(said, "127.0.0.1:9010 → 127.0.0.1:9000: 7 chunks, 1 connection, 0 reset, 1 half-open, 2 held back");
        assert!(!said.contains("datagram"), "{said}");
        let one = json!({ "protocol": "tcp", "listen": "a", "target": "b", "counts": { "received": 1, "forwarded": 1, "dropped": 0, "throttled": 0 } });
        assert_eq!(impairment_line(&en, &one), "a → b: 1 chunk, 0 connections, 0 reset, 0 half-open, 0 held back", "counts that are absent read as none");
        let ru = Texts::new(crate::i18n::Lang::Ru);
        assert!(impairment_line(&ru, &tcp).contains("7 кусков") && !impairment_line(&ru, &tcp).contains("датаграмм"));
    }

    #[test]
    fn several_reports_go_into_a_folder_one_goes_where_it_is_told() {
        let folder = Path::new("out");
        assert_eq!(report_target(Path::new("report.json"), 0, 1, "a.json"), PathBuf::from("report.json"));
        assert_eq!(report_target(folder, 1, 3, "tests/smoke check.json"), folder.join("02-smoke_check.json"));
        assert_eq!(report_target(folder, 0, 2, "empty"), folder.join("01-empty.json"));
    }
}
