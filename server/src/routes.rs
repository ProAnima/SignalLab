//! The server's HTTP surface:
//!
//! | Route | |
//! | --- | --- |
//! | `GET /api/health` | liveness and version, open to all (container health checks) |
//! | `POST /api/invoke/<command>` | one engine command, JSON arguments in, JSON result out; `allow` keeps it to those addresses |
//! | `POST /api/run` | an experiment run to its end: the result, or its steps as lines (`run.rs`) |
//! | `GET /api/openapi.json` | this API, described (`docs/api/openapi.json`) |
//! | `GET /api/events` | WebSocket of engine events |
//! | `GET /api/files?path=` | a file from the data folder (exports, reports), as a download |
//! | `GET/POST /login`, `POST /logout` | the session cookie for browsers |
//! | everything else | the interface |
//!
//! Every request passes `guard` (host, origin, authentication) and leaves with
//! the same security headers.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Form, Path as UrlPath, Query, Request, State, WebSocketUpgrade};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use signal_lab_engine::egress::Egress;
use signal_lab_engine::error::EngineError;
use signal_lab_engine::service::{Failure, JOB_COMMANDS, VERSION};
use signal_lab_engine::{paths, Service};
use tokio::sync::{broadcast, watch};
use tower_http::services::{ServeDir, ServeFile};

use crate::auth::Auth;
use crate::events;
use crate::run;

/// What every handler can reach.
pub struct Inner {
    pub service: Service,
    pub events: broadcast::Sender<Arc<str>>,
    pub auth: Auth,
    pub ui_dir: Option<PathBuf>,
    pub stopping: watch::Receiver<bool>,
}

pub type AppState = Arc<Inner>;

/// An experiment document is at most 4 MiB; the largest arguments are the
/// feedback form's (`feedback_send`): 15 MB of screenshots and logs, base64.
const BODY_LIMIT: usize = 24 * 1024 * 1024;
const DOWNLOAD_LIMIT: u64 = 256 * 1024 * 1024;
/// A wrong token costs this long, which makes guessing slow.
const WRONG_TOKEN_DELAY: Duration = Duration::from_secs(1);

/// The interface may load only what this server serves; it calls only this server.
const CSP: &str = "default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
    script-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

pub(crate) fn failure(status: StatusCode, error: EngineError) -> Response {
    (status, Json(Failure::Engine(error))).into_response()
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/invoke/{command}", post(invoke))
        .route("/run", post(run::run))
        .route("/openapi.json", get(openapi))
        .route("/events", get(events))
        .route("/files", get(download))
        .fallback(api_not_found);
    let router = Router::new()
        .nest("/api", api)
        .route("/login", get(login_page).post(login))
        .route("/login/{asset}", get(login_asset))
        .route("/logout", post(logout));
    let router = match state.ui_dir.clone() {
        Some(dir) => router.fallback_service(ServeDir::new(&dir).fallback(ServeFile::new(dir.join("index.html")))),
        None => router.fallback(no_interface),
    };
    router
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .layer(middleware::from_fn(security_headers))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(state)
}

/// Host, origin and authentication, before anything else runs.
async fn guard(State(app): State<AppState>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    if !app.auth.host_allowed(headers) {
        return failure(StatusCode::FORBIDDEN, EngineError::new("auth.host"));
    }
    let path = request.uri().path();
    let changes = !matches!(*request.method(), Method::GET | Method::HEAD);
    let upgrade = headers.contains_key(header::UPGRADE);
    if (changes || upgrade) && !app.auth.origin_allowed(headers) {
        return failure(StatusCode::FORBIDDEN, EngineError::new("auth.origin"));
    }
    let open = path == "/api/health" || path == "/login" || login_file(path).is_some();
    if !open && !app.auth.authenticated(headers) {
        if path.starts_with("/api/") {
            return failure(StatusCode::UNAUTHORIZED, EngineError::new("auth.required"));
        }
        return Redirect::to("/login").into_response();
    }
    next.run(request).await
}

async fn security_headers(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    // Not "no-referrer": under it browsers send `Origin: null` with this site's own
    // form posts (sign-in), which the origin check rightly refuses.
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
    // Built assets carry a content hash in their name and never change (the interface's and the documentation's).
    let cache = if path.starts_with("/assets/") || path.starts_with("/docs/assets/") {
        "public, max-age=31536000, immutable"
    } else if path.starts_with("/api/") || path == "/login" {
        "no-store"
    } else if login_file(&path).is_some() {
        // The brand's files change only with the server.
        "public, max-age=86400"
    } else {
        "no-cache"
    };
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    response
}

/// Open to all: whether the server answers, its version, and whether it asks
/// for a token (the interface shows *Sign out* only then).
async fn health(State(app): State<AppState>) -> Json<Value> {
    Json(json!({ "status": "ok", "version": VERSION, "auth": app.auth.required() }))
}

/// The API described for tools and people: the stable endpoints, the
/// commands, the run request and result (OpenAPI 3.1, written by hand).
pub const OPENAPI: &str = include_str!("../../docs/api/openapi.json");

async fn openapi() -> Response {
    ([(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))], OPENAPI).into_response()
}

async fn api_not_found() -> Response {
    failure(StatusCode::NOT_FOUND, EngineError::new("api.not_found"))
}

async fn no_interface() -> Response {
    (StatusCode::NOT_FOUND, "This Signal Lab server has no interface folder: start it with --ui-dir pointing at the built `dist`.").into_response()
}

pub(crate) fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json"))
}

/// The addresses a call may reach, when it says (`allow`, from `signallab mcp
/// --allow`): taken out of the arguments, so the command never sees it. A list
/// can only keep a call to less than the server would reach; a server from
/// before lists passes `allow` on, and the command refuses it as an unknown
/// argument — so a list is never dropped unnoticed.
pub(crate) fn within(command: &str, mut args: Value) -> Result<(Value, Egress), (StatusCode, EngineError)> {
    let Some(given) = args.as_object_mut().and_then(|object| object.remove("allow")) else {
        return Ok((args, Egress::any()));
    };
    let unreadable = || (StatusCode::BAD_REQUEST, EngineError::new("command.args_invalid").with("name", command).because("allow: an array of address rules"));
    let rules: Vec<String> = match given {
        Value::Array(items) => items.into_iter().map(|item| item.as_str().map(str::to_string)).collect::<Option<_>>().ok_or_else(unreadable)?,
        _ => return Err(unreadable()),
    };
    let egress = Egress::only(&rules).map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error))?;
    Ok((args, egress))
}

/// One engine command. Only JSON is accepted: a page elsewhere cannot send it
/// without the browser asking this server first, and this server never agrees.
async fn invoke(State(app): State<AppState>, UrlPath(command): UrlPath<String>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap, body: Bytes) -> Response {
    if !is_json(&headers) {
        return failure(StatusCode::UNSUPPORTED_MEDIA_TYPE, EngineError::new("command.json_required"));
    }
    let args: Value = if body.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&body) {
            Ok(args) => args,
            Err(error) => return failure(StatusCode::BAD_REQUEST, EngineError::new("command.args_invalid").with("name", &command).because(error)),
        }
    };
    let (args, egress) = match within(&command, args) {
        Ok(within) => within,
        Err((status, error)) => return failure(status, error),
    };
    let limited = egress.is_limited();
    match app.service.invoke_within(&command, args, &egress).await {
        Ok(value) => {
            if JOB_COMMANDS.contains(&command.as_str()) {
                tracing::info!(client = %peer, command, job = value["id"].as_u64().unwrap_or(0), limited, "job started");
            } else {
                tracing::debug!(client = %peer, command, "command");
            }
            Json(value).into_response()
        }
        Err(failed) => {
            tracing::debug!(client = %peer, command, "command failed");
            (StatusCode::UNPROCESSABLE_ENTITY, Json(failed)).into_response()
        }
    }
}

async fn events(State(app): State<AppState>, socket: WebSocketUpgrade) -> Response {
    // Subscribed before the upgrade completes, so nothing in between is missed.
    let receiver = app.events.subscribe();
    let stopping = app.stopping.clone();
    socket.max_message_size(64 * 1024).on_upgrade(move |socket| events::stream(socket, receiver, stopping))
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
}

/// Whether `path` is inside `root` by its words alone: under it, with no `..`
/// anywhere. Decided before anything on disk is touched — resolving a path
/// opens it, and a share on another machine (`\\host\share`), a device or a
/// named pipe must never be opened just because a request named it.
pub(crate) fn named_inside(path: &std::path::Path, root: &std::path::Path) -> bool {
    !path.components().any(|part| matches!(part, std::path::Component::ParentDir)) && path.starts_with(root)
}

/// A file the engine wrote — only from the data folder, never anything else on the machine.
async fn download(Query(query): Query<FileQuery>) -> Response {
    let outside = || failure(StatusCode::NOT_FOUND, EngineError::new("file.not_found").with("path", &query.path));
    let data = paths::data_dir();
    let Ok(root) = std::fs::canonicalize(&data) else { return outside() };
    // The engine hands out paths under the data folder as it was given, or as resolved.
    let requested = std::path::Path::new(&query.path);
    if !named_inside(requested, &data) && !named_inside(requested, &root) {
        return outside();
    }
    // Resolved too, so a link inside the folder cannot lead out of it.
    let Ok(file) = std::fs::canonicalize(requested) else {
        return outside();
    };
    let Ok(meta) = std::fs::metadata(&file) else { return outside() };
    if !file.starts_with(&root) || !meta.is_file() {
        return outside();
    }
    if meta.len() > DOWNLOAD_LIMIT {
        return failure(StatusCode::PAYLOAD_TOO_LARGE, EngineError::new("file.too_large").with("max", DOWNLOAD_LIMIT / (1024 * 1024)));
    }
    let bytes = match tokio::fs::read(&file).await {
        Ok(bytes) => bytes,
        Err(error) => return failure(StatusCode::INTERNAL_SERVER_ERROR, EngineError::new("file.io").with("path", file.display()).because(error)),
    };
    let name: String = file
        .file_name()
        .map(|name| name.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '_' }).collect())
        .unwrap_or_else(|| "download".into());
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")).unwrap_or(HeaderValue::from_static("attachment"));
    ([(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream")), (header::CONTENT_DISPOSITION, disposition)], bytes).into_response()
}

// ---- signing in --------------------------------------------------------------

struct LoginText {
    lang: &'static str,
    /// The language named in itself, as the brand's list names it (src/brand/l10n/languages.json).
    name: &'static str,
    /// `rtl` for a language read right to left.
    dir: &'static str,
    title: &'static str,
    label: &'static str,
    button: &'static str,
    note: &'static str,
    wrong: &'static str,
}

const ENGLISH: LoginText = LoginText {
    lang: "en",
    name: "English",
    dir: "ltr",
    title: "Sign in",
    label: "Access token",
    button: "Sign in",
    note: "The token is set where the server runs (SIGNALLAB_TOKEN or --token-file). This browser stays signed in for 7 days.",
    wrong: "That token is not right.",
};

const RUSSIAN: LoginText = LoginText {
    lang: "ru",
    name: "Русский",
    dir: "ltr",
    title: "Вход",
    label: "Токен доступа",
    button: "Войти",
    note: "Токен задаётся там, где запущен сервер (SIGNALLAB_TOKEN или --token-file). Этот браузер будет помнить вход 7 дней.",
    wrong: "Токен не подходит.",
};

const SPANISH: LoginText = LoginText {
    lang: "es",
    name: "Español",
    dir: "ltr",
    title: "Iniciar sesión",
    label: "Token de acceso",
    button: "Iniciar sesión",
    note: "El token se configura donde se ejecuta el servidor (SIGNALLAB_TOKEN o --token-file). Este navegador mantiene la sesión iniciada durante 7 días.",
    wrong: "Ese token no es correcto.",
};

const FRENCH: LoginText = LoginText {
    lang: "fr",
    name: "Français",
    dir: "ltr",
    title: "Connexion",
    label: "Jeton d’accès",
    button: "Se connecter",
    note: "Le jeton est défini là où le serveur s’exécute (SIGNALLAB_TOKEN ou --token-file). Ce navigateur reste connecté pendant 7 jours.",
    wrong: "Ce jeton n’est pas valide.",
};

const GERMAN: LoginText = LoginText {
    lang: "de",
    name: "Deutsch",
    dir: "ltr",
    title: "Anmelden",
    label: "Zugriffstoken",
    button: "Anmelden",
    note: "Das Token wird dort festgelegt, wo der Server läuft (SIGNALLAB_TOKEN oder --token-file). Dieser Browser bleibt 7 Tage lang angemeldet.",
    wrong: "Dieses Token ist nicht richtig.",
};

const PORTUGUESE: LoginText = LoginText {
    lang: "pt-BR",
    name: "Português (Brasil)",
    dir: "ltr",
    title: "Entrar",
    label: "Token de acesso",
    button: "Entrar",
    note: "O token é definido onde o servidor é executado (SIGNALLAB_TOKEN ou --token-file). Este navegador permanece conectado por 7 dias.",
    wrong: "Esse token não está correto.",
};

const CHINESE: LoginText = LoginText {
    lang: "zh-Hans",
    name: "简体中文",
    dir: "ltr",
    title: "登录",
    label: "访问令牌",
    button: "登录",
    note: "令牌在运行服务器的地方设置（SIGNALLAB_TOKEN 或 --token-file）。此浏览器将保持登录 7 天。",
    wrong: "该令牌不正确。",
};

const JAPANESE: LoginText = LoginText {
    lang: "ja",
    name: "日本語",
    dir: "ltr",
    title: "サインイン",
    label: "アクセストークン",
    button: "サインイン",
    note: "トークンはサーバーを実行している環境で設定します（SIGNALLAB_TOKEN または --token-file）。このブラウザーは 7 日間サインインしたままになります。",
    wrong: "トークンが正しくありません。",
};

const KOREAN: LoginText = LoginText {
    lang: "ko",
    name: "한국어",
    dir: "ltr",
    title: "로그인",
    label: "액세스 토큰",
    button: "로그인",
    note: "토큰은 서버가 실행되는 곳에서 설정합니다(SIGNALLAB_TOKEN 또는 --token-file). 이 브라우저는 7일 동안 로그인 상태로 유지됩니다.",
    wrong: "토큰이 올바르지 않습니다.",
};

const HINDI: LoginText = LoginText {
    lang: "hi",
    name: "हिन्दी",
    dir: "ltr",
    title: "साइन इन",
    label: "एक्सेस टोकन",
    button: "साइन इन करें",
    note: "टोकन वहीं सेट किया जाता है जहाँ सर्वर चलता है (SIGNALLAB_TOKEN या --token-file)। यह ब्राउज़र 7 दिनों तक साइन इन रहेगा।",
    wrong: "यह टोकन सही नहीं है।",
};

const ARABIC: LoginText = LoginText {
    lang: "ar",
    name: "العربية",
    dir: "rtl",
    title: "تسجيل الدخول",
    label: "رمز الوصول",
    button: "تسجيل الدخول",
    note: "يُضبط الرمز حيث يعمل الخادم (SIGNALLAB_TOKEN أو --token-file). يبقى هذا المتصفح مسجَّل الدخول لمدة 7 أيام.",
    wrong: "هذا الرمز غير صحيح.",
};

/// The sign-in page in every language the interface has (src/lib/locales/index.ts, in its order).
const LOGIN_TEXTS: [&LoginText; 11] = [&RUSSIAN, &ENGLISH, &GERMAN, &FRENCH, &SPANISH, &PORTUGUESE, &CHINESE, &JAPANESE, &KOREAN, &HINDI, &ARABIC];

/// The page in the language a tag names, matched as the brand's `matchLanguage`
/// does (`src/brand/pa-lang.js`): the code itself, then the base language
/// (`ru-RU` is `ru`, any Portuguese `pt-BR`, any Chinese `zh-Hans`).
fn text_for(tag: &str) -> Option<&'static LoginText> {
    let base = tag.split('-').next().unwrap_or("");
    LOGIN_TEXTS
        .into_iter()
        .find(|text| text.lang.eq_ignore_ascii_case(tag))
        .or_else(|| LOGIN_TEXTS.into_iter().find(|text| text.lang.split('-').next().is_some_and(|code| code.eq_ignore_ascii_case(base))))
}

/// The language of the sign-in page (ProAnima Brand `l10n-web`): the one the
/// person chose in the page's list (`?lang=`), else the most preferred one of
/// `Accept-Language` (by its `q` weights, then order) that the page has;
/// English when none matches. The second value is the choice, to carry on.
fn login_text(headers: &HeaderMap, chosen: Option<&str>) -> (&'static LoginText, Option<&'static str>) {
    if let Some(text) = chosen.and_then(text_for) {
        return (text, Some(text.lang));
    }
    let accept = headers.get(header::ACCEPT_LANGUAGE).and_then(|value| value.to_str().ok()).unwrap_or("");
    (preferred_languages(accept).iter().find_map(|tag| text_for(tag)).unwrap_or(&ENGLISH), None)
}

/// The tags of an `Accept-Language` header, most preferred first, without `q=0`.
fn preferred_languages(accept: &str) -> Vec<String> {
    let mut tags: Vec<(f32, usize, String)> = accept
        .split(',')
        .enumerate()
        .filter_map(|(order, part)| {
            let mut pieces = part.split(';');
            let tag = pieces.next()?.trim().to_ascii_lowercase();
            let weight = pieces
                .find_map(|piece| piece.trim().strip_prefix("q=").map(|q| q.trim().parse::<f32>().unwrap_or(0.0)))
                .unwrap_or(1.0);
            (!tag.is_empty() && tag != "*" && weight > 0.0).then_some((weight, order, tag))
        })
        .collect();
    tags.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    tags.into_iter().map(|(_, _, tag)| tag).collect()
}

/// ProAnima Brand's stylesheet, the one the interface is drawn with (scripts/brand-assets.py copies it).
const BRAND_CSS: &str = include_str!("../../src/brand/proanima.css");

/// What the sign-in page is drawn with, served before anyone has signed in: the
/// brand's stylesheet, Signal Lab's tile and the three fonts, as the brand ships
/// them. Exactly these names; nothing here depends on the request.
const LOGIN_FILES: [(&str, &str, &[u8]); 6] = [
    ("/login/brand.css", "text/css; charset=utf-8", BRAND_CSS.as_bytes()),
    ("/login/tile.svg", "image/svg+xml", include_bytes!("../../src/brand/signal-lab.svg")),
    ("/login/favicon.svg", "image/svg+xml", include_bytes!("../../src/brand/signal-lab-small.svg")),
    ("/login/inter.ttf", "font/ttf", include_bytes!("../../src/brand/fonts/Inter.ttf")),
    ("/login/sora.ttf", "font/ttf", include_bytes!("../../src/brand/fonts/Sora.ttf")),
    ("/login/mono.ttf", "font/ttf", include_bytes!("../../src/brand/fonts/JetBrainsMono.ttf")),
];

fn login_file(path: &str) -> Option<(&'static str, &'static [u8])> {
    LOGIN_FILES.into_iter().find(|(name, ..)| *name == path).map(|(_, kind, bytes)| (kind, bytes))
}

async fn login_asset(UrlPath(asset): UrlPath<String>) -> Response {
    match login_file(&format!("/login/{asset}")) {
        Some((kind, bytes)) => ([(header::CONTENT_TYPE, HeaderValue::from_static(kind))], bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The brand's canvas (the dark theme's, the stylesheet's first), for the page's `theme-color`.
fn canvas() -> &'static str {
    BRAND_CSS.split_once("--pa-canvas:").and_then(|(_, rest)| rest.split(';').next()).map(str::trim).unwrap_or_default()
}

fn login_html(text: &LoginText, chosen: Option<&str>, wrong: bool) -> String {
    let error = if wrong { format!(r#"<p class="error" role="alert">{}</p>"#, text.wrong) } else { String::new() };
    // The brand's set in its order, each language named in itself; the page's own is marked.
    let languages: String = LOGIN_TEXTS
        .into_iter()
        .map(|other| {
            let current = if other.lang == text.lang { r#" aria-current="true""# } else { "" };
            format!(r#"<a href="/login?lang={code}" lang="{code}" hreflang="{code}"{current}>{name}</a>"#, code = other.lang, name = other.name)
        })
        .collect();
    include_str!("login.html")
        .replace("{{lang}}", text.lang)
        .replace("{{dir}}", text.dir)
        .replace("{{canvas}}", canvas())
        .replace("{{title}}", text.title)
        .replace("{{label}}", text.label)
        .replace("{{button}}", text.button)
        .replace("{{note}}", text.note)
        .replace("{{name}}", text.name)
        .replace("{{languages}}", &languages)
        .replace("{{query}}", &chosen.map(|code| format!("?lang={code}")).unwrap_or_default())
        .replace("{{error}}", &error)
}

/// `?lang=`: the language chosen in the sign-in page's list.
#[derive(Deserialize)]
struct LoginQuery {
    lang: Option<String>,
}

async fn login_page(State(app): State<AppState>, Query(query): Query<LoginQuery>, headers: HeaderMap) -> Response {
    if app.auth.authenticated(&headers) {
        return Redirect::to("/").into_response();
    }
    let (text, chosen) = login_text(&headers, query.lang.as_deref());
    Html(login_html(text, chosen, false)).into_response()
}

#[derive(Deserialize)]
struct LoginForm {
    token: String,
}

async fn login(
    State(app): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Query(query): Query<LoginQuery>,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Response {
    if !app.auth.required() {
        return Redirect::to("/").into_response();
    }
    if !app.auth.token_matches(&form.token) {
        tracing::warn!(client = %peer, "sign-in with a wrong token");
        tokio::time::sleep(WRONG_TOKEN_DELAY).await;
        let (text, chosen) = login_text(&headers, query.lang.as_deref());
        return (StatusCode::UNAUTHORIZED, Html(login_html(text, chosen, true))).into_response();
    }
    tracing::info!(client = %peer, "signed in");
    let session = app.auth.new_session();
    ([(header::SET_COOKIE, app.auth.session_cookie(&session))], Redirect::to("/")).into_response()
}

async fn logout(State(app): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(session) = app.auth.session_from(&headers) {
        app.auth.end_session(&session);
    }
    ([(header::SET_COOKIE, app.auth.cleared_cookie())], Redirect::to("/login")).into_response()
}
