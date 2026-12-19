//! What *Check JSON schema* and *Check security headers* read in a response,
//! and the verdicts they give. Each verdict is a rule, a state and a reason
//! code with the values it read — the interface words it
//! (`exp.verdict.<rule>.<reason>`), never this module. `experiment_steps` runs
//! them as steps; the verdicts ride on the step's event and so in the report.

use std::collections::BTreeMap;

use jsonschema::error::ValidationErrorKind;
use jsonschema::{Draft, Retrieve, Uri, Validator};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{EngineError, EngineResult, Field};
use super::http::HttpResponse;
use super::matching::shorten;

/// The most verdicts one step reports; the error counts them all.
pub const MAX_VERDICTS: usize = 50;
/// The shortest HSTS `max-age` that passes: six months, as Mozilla's HTTP Observatory asks.
pub const HSTS_MIN_AGE: u64 = 15_768_000;

/// One rule a check judged, with the values it read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    /// `hsts`, `nosniff`, `csp`, `cors`, `cookies`, or `schema` for a schema violation.
    pub rule: String,
    pub state: VerdictState,
    /// Why, as a code: `ok`, `missing`, `short`, `echoed`, `flags`, `not_https`, `additional`, …
    pub reason: String,
    /// What it read: a header's value, a cookie's name, a JSON pointer, a keyword.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerdictState {
    Passed,
    Failed,
    /// Not applicable to this response: HSTS on plain HTTP, CORS without an Origin, no cookies.
    Skipped,
}

impl Verdict {
    fn new(rule: &str, state: VerdictState, reason: &str) -> Self {
        Verdict { rule: rule.into(), state, reason: reason.into(), params: BTreeMap::new() }
    }

    fn with(mut self, name: &str, value: impl ToString) -> Self {
        self.params.insert(name.into(), value.to_string());
        self
    }

    pub fn failed(&self) -> bool {
        self.state == VerdictState::Failed
    }
}

// ---- Check JSON schema ------------------------------------------------------------

/// Refuses every `$ref` outside the schema: a check never makes the engine
/// fetch a URL or read a file.
struct Refuse;

impl Retrieve for Refuse {
    fn retrieve(&self, uri: &Uri<String>) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(format!("{uri} is outside the schema").into())
    }
}

/// The schema compiled: draft 2020-12 unless its `$schema` names another,
/// formats checked (`email`, `uuid`, `date-time`, …), references only inside it.
pub fn compile_schema(schema: &Value) -> EngineResult<Validator> {
    jsonschema::options()
        .with_draft(Draft::Draft202012)
        .should_validate_formats(true)
        .with_retriever(Refuse)
        .build(schema)
        .map_err(|error| {
            let refused = if matches!(error.kind(), ValidationErrorKind::Referencing(_)) { EngineError::new("schema.ref_unresolved") } else { EngineError::new("schema.invalid") };
            refused.because(error).in_field(Field::new("schema"))
        })
}

/// A JSON pointer one level down: `~` and `/` escaped (RFC 6901).
fn child(pointer: &str, name: &str) -> String {
    format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"))
}

/// A pointer as the step shows it: `/` stands for the whole body.
fn shown_pointer(pointer: &str) -> String {
    if pointer.is_empty() { "/".into() } else { pointer.to_string() }
}

/// Every way `body` breaks the schema: a property the schema does not allow
/// (one verdict each — what excessive data exposure and an echoed mass
/// assignment look like), a required one missing, a wrong type, any other keyword.
pub fn schema_violations(validator: &Validator, body: &Value) -> Vec<Verdict> {
    let mut verdicts = Vec::new();
    for error in validator.iter_errors(body) {
        let at = error.instance_path().as_str().to_string();
        let failed = |reason: &str| Verdict::new("schema", VerdictState::Failed, reason).with("keyword", error.kind().keyword());
        match error.kind() {
            ValidationErrorKind::AdditionalProperties { unexpected } | ValidationErrorKind::UnevaluatedProperties { unexpected } => {
                verdicts.extend(unexpected.iter().map(|name| failed("additional").with("pointer", child(&at, name))));
            }
            ValidationErrorKind::Required { property } => {
                let name = property.as_str().map(str::to_string).unwrap_or_else(|| property.to_string());
                verdicts.push(failed("required").with("pointer", child(&at, &name)));
            }
            ValidationErrorKind::Type { kind } => {
                let expected = match kind {
                    jsonschema::error::TypeKind::Single(single) => single.to_string(),
                    jsonschema::error::TypeKind::Multiple(set) => set.iter().map(|one| one.to_string()).collect::<Vec<_>>().join(", "),
                };
                verdicts.push(failed("type").with("pointer", shown_pointer(&at)).with("expected", expected));
            }
            _ => verdicts.push(failed("keyword").with("pointer", shown_pointer(&at))),
        }
    }
    verdicts
}

/// *Check JSON schema* on the latest response: its body parsed as JSON and
/// held against the schema. The violations, possibly none; a body that is
/// cut off or not JSON is an error of its own.
pub fn check_schema(schema: &Value, response: &HttpResponse) -> EngineResult<Vec<Verdict>> {
    let validator = compile_schema(schema)?;
    if response.truncated {
        return Err(EngineError::new("check.body_truncated").with("bytes", response.body_bytes));
    }
    let body: Value = serde_json::from_str(&response.body).map_err(|error| EngineError::new("extract.not_json").because(error))?;
    Ok(schema_violations(&validator, &body))
}

// ---- Check security headers -------------------------------------------------------

/// One rule of *Check security headers*.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityRule {
    /// `Strict-Transport-Security` with a `max-age` of six months or more, on https.
    Hsts,
    /// `X-Content-Type-Options: nosniff`.
    Nosniff,
    /// A `Content-Security-Policy` (Report-Only alone does not count).
    Csp,
    /// The request's `Origin` not echoed together with `Access-Control-Allow-Credentials: true`.
    Cors,
    /// Every `Set-Cookie` with `Secure`, `HttpOnly` and `SameSite`.
    Cookies,
}

impl SecurityRule {
    /// Every rule, in the order a step reports them.
    pub const ALL: [SecurityRule; 5] = [SecurityRule::Hsts, SecurityRule::Nosniff, SecurityRule::Csp, SecurityRule::Cors, SecurityRule::Cookies];

    pub fn code(self) -> &'static str {
        match self {
            SecurityRule::Hsts => "hsts",
            SecurityRule::Nosniff => "nosniff",
            SecurityRule::Csp => "csp",
            SecurityRule::Cors => "cors",
            SecurityRule::Cookies => "cookies",
        }
    }
}

pub fn all_rules() -> Vec<SecurityRule> {
    SecurityRule::ALL.to_vec()
}

/// The values of a header, any case.
fn values<'a>(response: &'a HttpResponse, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    response.headers.iter().filter(move |(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
}

fn first<'a>(response: &'a HttpResponse, name: &'a str) -> Option<&'a str> {
    values(response, name).next()
}

fn hsts(response: &HttpResponse) -> Verdict {
    let https = response.url.as_deref().and_then(|url| reqwest::Url::parse(url).ok()).is_some_and(|url| url.scheme() == "https");
    if !https {
        return Verdict::new("hsts", VerdictState::Skipped, "not_https");
    }
    // A browser reads the first header (RFC 6797 §8.1).
    let Some(value) = first(response, "strict-transport-security") else {
        return Verdict::new("hsts", VerdictState::Failed, "missing");
    };
    let max_age = value.split(';').find_map(|directive| {
        let (name, age) = directive.split_once('=')?;
        name.trim().eq_ignore_ascii_case("max-age").then(|| age.trim().trim_matches('"').parse::<u64>().ok())
    });
    match max_age {
        Some(Some(age)) if age >= HSTS_MIN_AGE => Verdict::new("hsts", VerdictState::Passed, "ok").with("max_age", age),
        Some(Some(age)) => Verdict::new("hsts", VerdictState::Failed, "short").with("max_age", age).with("min", HSTS_MIN_AGE),
        _ => Verdict::new("hsts", VerdictState::Failed, "invalid").with("value", shorten(value)),
    }
}

fn nosniff(response: &HttpResponse) -> Verdict {
    match first(response, "x-content-type-options") {
        Some(value) if value.trim().eq_ignore_ascii_case("nosniff") => Verdict::new("nosniff", VerdictState::Passed, "ok"),
        Some(value) => Verdict::new("nosniff", VerdictState::Failed, "wrong").with("value", shorten(value)),
        None => Verdict::new("nosniff", VerdictState::Failed, "missing"),
    }
}

fn csp(response: &HttpResponse) -> Verdict {
    match first(response, "content-security-policy").filter(|policy| !policy.trim().is_empty()) {
        Some(policy) => Verdict::new("csp", VerdictState::Passed, "ok").with("policy", shorten(policy.trim())),
        None if first(response, "content-security-policy-report-only").is_some() => Verdict::new("csp", VerdictState::Failed, "report_only"),
        None => Verdict::new("csp", VerdictState::Failed, "missing"),
    }
}

/// The response to a request that sent `origin`: echoing it — or `null`, which
/// a sandboxed page sends — with credentials allowed lets any site read it as
/// the signed-in user. Judged only when the request sent an Origin.
fn cors(response: &HttpResponse, origin: Option<&str>) -> Verdict {
    let Some(origin) = origin.map(str::trim).filter(|origin| !origin.is_empty()) else {
        return Verdict::new("cors", VerdictState::Skipped, "no_origin");
    };
    let allowed = first(response, "access-control-allow-origin").map(str::trim).unwrap_or_default();
    let credentials = first(response, "access-control-allow-credentials").is_some_and(|value| value.trim().eq_ignore_ascii_case("true"));
    let verdict = if credentials && allowed.eq_ignore_ascii_case(origin) {
        Verdict::new("cors", VerdictState::Failed, "echoed")
    } else if credentials && allowed.eq_ignore_ascii_case("null") {
        Verdict::new("cors", VerdictState::Failed, "null")
    } else {
        Verdict::new("cors", VerdictState::Passed, "ok")
    };
    verdict.with("origin", shorten(origin)).with("allowed", shorten(allowed)).with("credentials", credentials)
}

/// Each cookie the response sets, by name: which of `Secure`, `HttpOnly` and
/// `SameSite` it lacks. Values are never read.
fn cookies(response: &HttpResponse) -> Vec<Verdict> {
    let set: Vec<&str> = values(response, "set-cookie").collect();
    if set.is_empty() {
        return vec![Verdict::new("cookies", VerdictState::Skipped, "none")];
    }
    set.iter()
        .map(|cookie| {
            let mut parts = cookie.split(';');
            let name = parts.next().unwrap_or_default().split('=').next().unwrap_or_default().trim();
            let attributes: Vec<String> = parts.map(|part| part.split('=').next().unwrap_or_default().trim().to_ascii_lowercase()).collect();
            let missing: Vec<&str> = [("secure", "Secure"), ("httponly", "HttpOnly"), ("samesite", "SameSite")]
                .into_iter()
                .filter(|(key, _)| !attributes.iter().any(|attribute| attribute == key))
                .map(|(_, shown)| shown)
                .collect();
            let verdict = if missing.is_empty() {
                Verdict::new("cookies", VerdictState::Passed, "ok")
            } else {
                Verdict::new("cookies", VerdictState::Failed, "flags").with("missing", missing.join(", "))
            };
            verdict.with("name", shorten(name))
        })
        .collect()
}

/// *Check security headers* on the latest response: each chosen rule, in a
/// fixed order, judged on its own. `origin` is what the request sent as
/// `Origin`, for the CORS rule.
pub fn check_security(rules: &[SecurityRule], response: &HttpResponse, origin: Option<&str>) -> Vec<Verdict> {
    let mut verdicts = Vec::new();
    for rule in SecurityRule::ALL.into_iter().filter(|rule| rules.contains(rule)) {
        match rule {
            SecurityRule::Hsts => verdicts.push(hsts(response)),
            SecurityRule::Nosniff => verdicts.push(nosniff(response)),
            SecurityRule::Csp => verdicts.push(csp(response)),
            SecurityRule::Cors => verdicts.push(cors(response, origin)),
            SecurityRule::Cookies => verdicts.extend(cookies(response)),
        }
    }
    verdicts
}

/// The rules that failed, each once, in order: `cors, cookies`.
pub fn failed_rules(verdicts: &[Verdict]) -> String {
    let mut rules: Vec<&str> = Vec::new();
    for verdict in verdicts.iter().filter(|verdict| verdict.failed()) {
        if !rules.contains(&verdict.rule.as_str()) {
            rules.push(&verdict.rule);
        }
    }
    rules.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn response(url: &str, headers: &[(&str, &str)], body: &str) -> HttpResponse {
        HttpResponse {
            ok: true,
            status: 200,
            status_text: "OK".into(),
            latency_ms: 1.0,
            headers: headers.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect(),
            body: body.into(),
            body_bytes: body.len(),
            truncated: false,
            error: None,
            cause: None,
            digest: None,
            url: Some(url.into()),
            refused: None,
        }
    }

    fn reasons(verdicts: &[Verdict]) -> Vec<(String, VerdictState, String)> {
        verdicts.iter().map(|verdict| (verdict.rule.clone(), verdict.state, verdict.reason.clone())).collect()
    }

    #[test]
    fn a_schema_that_forbids_more_names_each_extra_property_by_its_pointer() {
        let schema = json!({
            "type": "object",
            "required": ["id", "name"],
            "properties": {
                "id": { "type": "integer" },
                "name": { "type": "string" },
                "owner": { "type": "object", "properties": { "id": { "type": "integer" } }, "additionalProperties": false }
            },
            "additionalProperties": false
        });
        let body = r#"{"id":"7","owner":{"id":1,"password_hash":"x","a/b":1},"is_admin":true}"#;
        let verdicts = check_schema(&schema, &response("http://127.0.0.1/", &[], body)).unwrap();
        let mut found: Vec<(String, String)> = verdicts.iter().map(|verdict| (verdict.reason.clone(), verdict.params["pointer"].clone())).collect();
        found.sort();
        assert_eq!(found, [
            ("additional".to_string(), "/is_admin".to_string()),
            ("additional".into(), "/owner/a~1b".into()),
            ("additional".into(), "/owner/password_hash".into()),
            ("required".into(), "/name".into()),
            ("type".into(), "/id".into()),
        ]);
        let typed = verdicts.iter().find(|verdict| verdict.reason == "type").unwrap();
        assert_eq!((typed.params["expected"].as_str(), typed.params["keyword"].as_str()), ("integer", "type"));
        assert!(check_schema(&schema, &response("http://127.0.0.1/", &[], r#"{"id":7,"name":"x"}"#)).unwrap().is_empty());
        // The whole body is "/"; any other keyword is named.
        let root = check_schema(&json!({ "type": "array" }), &response("http://127.0.0.1/", &[], "{}")).unwrap();
        assert_eq!(root[0].params["pointer"], "/");
        let other = check_schema(&json!({ "maxLength": 2 }), &response("http://127.0.0.1/", &[], "\"abc\"")).unwrap();
        assert_eq!((other[0].reason.as_str(), other[0].params["keyword"].as_str()), ("keyword", "maxLength"));
        // Formats are checked.
        let email = check_schema(&json!({ "format": "email" }), &response("http://127.0.0.1/", &[], "\"not an address\"")).unwrap();
        assert_eq!(email[0].params["keyword"], "format");
    }

    #[test]
    fn a_schema_never_fetches_and_a_body_must_be_whole_json() {
        let remote = compile_schema(&json!({ "$ref": "https://example.com/schema.json" })).err().unwrap();
        assert_eq!((remote.code.as_str(), remote.field.as_ref().unwrap().key.as_str()), ("schema.ref_unresolved", "schema"));
        let file = compile_schema(&json!({ "$ref": "file:///etc/passwd" })).err().unwrap();
        assert_eq!(file.code, "schema.ref_unresolved");
        assert_eq!(compile_schema(&json!({ "type": 12 })).err().unwrap().code, "schema.invalid");
        // References inside the schema are read.
        let local = json!({ "$defs": { "id": { "type": "integer" } }, "properties": { "id": { "$ref": "#/$defs/id" } } });
        assert_eq!(check_schema(&local, &response("http://127.0.0.1/", &[], r#"{"id":"x"}"#)).unwrap()[0].params["pointer"], "/id");
        assert_eq!(check_schema(&json!(true), &response("http://127.0.0.1/", &[], "not json")).err().unwrap().code, "extract.not_json");
        let mut cut = response("http://127.0.0.1/", &[], "{");
        cut.truncated = true;
        assert_eq!(check_schema(&json!(true), &cut).err().unwrap().code, "check.body_truncated");
    }

    #[test]
    fn security_headers_are_judged_rule_by_rule() {
        let good = response("https://api.example/", &[
            ("Strict-Transport-Security", "max-age=31536000; includeSubDomains"),
            ("X-Content-Type-Options", "nosniff"),
            ("Content-Security-Policy", "default-src 'none'; frame-ancestors 'none'"),
            ("Access-Control-Allow-Origin", "https://app.example"),
            ("Access-Control-Allow-Credentials", "true"),
            ("Set-Cookie", "sid=abc; Path=/; Secure; HttpOnly; SameSite=Lax"),
        ], "");
        let verdicts = check_security(&all_rules(), &good, Some("https://attacker.example"));
        assert!(verdicts.iter().all(|verdict| verdict.state == VerdictState::Passed), "{verdicts:?}");
        assert_eq!(verdicts.iter().map(|verdict| verdict.rule.as_str()).collect::<Vec<_>>(), ["hsts", "nosniff", "csp", "cors", "cookies"]);
        assert!(!serde_json::to_string(&verdicts).unwrap().contains("abc"), "a cookie's value is never read");

        let bad = response("https://api.example/", &[
            ("strict-transport-security", "max-age=600"),
            ("x-content-type-options", "sniff"),
            ("content-security-policy-report-only", "default-src 'self'"),
            ("access-control-allow-origin", "https://attacker.example"),
            ("access-control-allow-credentials", "TRUE"),
            ("set-cookie", "sid=abc; Path=/"),
            ("set-cookie", "theme=dark; Secure; SameSite=None"),
        ], "");
        let verdicts = check_security(&all_rules(), &bad, Some("https://attacker.example"));
        assert_eq!(reasons(&verdicts), [
            ("hsts".to_string(), VerdictState::Failed, "short".to_string()),
            ("nosniff".into(), VerdictState::Failed, "wrong".into()),
            ("csp".into(), VerdictState::Failed, "report_only".into()),
            ("cors".into(), VerdictState::Failed, "echoed".into()),
            ("cookies".into(), VerdictState::Failed, "flags".into()),
            ("cookies".into(), VerdictState::Failed, "flags".into()),
        ]);
        assert_eq!(verdicts[0].params["min"], HSTS_MIN_AGE.to_string());
        assert_eq!((verdicts[4].params["name"].as_str(), verdicts[4].params["missing"].as_str()), ("sid", "Secure, HttpOnly, SameSite"));
        assert_eq!(verdicts[5].params["missing"], "HttpOnly");
        assert_eq!(failed_rules(&verdicts), "hsts, nosniff, csp, cors, cookies");
    }

    #[test]
    fn rules_that_do_not_apply_are_skipped_and_only_chosen_ones_run() {
        let plain = response("http://127.0.0.1:8080/", &[("Access-Control-Allow-Origin", "null"), ("Access-Control-Allow-Credentials", "true")], "");
        let verdicts = check_security(&all_rules(), &plain, None);
        assert_eq!(reasons(&verdicts), [
            ("hsts".to_string(), VerdictState::Skipped, "not_https".to_string()),
            ("nosniff".into(), VerdictState::Failed, "missing".into()),
            ("csp".into(), VerdictState::Failed, "missing".into()),
            ("cors".into(), VerdictState::Skipped, "no_origin".into()),
            ("cookies".into(), VerdictState::Skipped, "none".into()),
        ]);
        // A null origin allowed with credentials is the sandboxed page's way in.
        let null = check_security(&[SecurityRule::Cors], &plain, Some("https://attacker.example"));
        assert_eq!(reasons(&null), [("cors".to_string(), VerdictState::Failed, "null".to_string())]);
        // An echo without credentials is a public resource: passed, with what it said.
        let public = response("http://127.0.0.1/", &[("Access-Control-Allow-Origin", "https://attacker.example")], "");
        let open = check_security(&[SecurityRule::Cors], &public, Some("https://attacker.example"));
        assert_eq!((open[0].state, open[0].params["credentials"].as_str()), (VerdictState::Passed, "false"));
        let missing = response("https://api.example/", &[("Strict-Transport-Security", "includeSubDomains")], "");
        assert_eq!(check_security(&[SecurityRule::Hsts], &missing, None)[0].reason, "invalid");
        let none = response("https://api.example/", &[], "");
        assert_eq!(check_security(&[SecurityRule::Hsts, SecurityRule::Cookies], &none, None).len(), 2);
    }
}
