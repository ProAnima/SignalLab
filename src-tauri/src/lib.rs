//! The desktop shell: a window, and one command that hands everything the
//! interface asks for to the engine's command table. Events travel back as
//! Tauri events. All behaviour lives in `signal-lab-engine` — except what only
//! an installed app does: updating itself from the project's GitHub releases
//! (the updater plugin checks each update's signature against the key in
//! tauri.conf.json before it installs anything), restarting, opening a link in
//! the system's browser or mail program, showing the documentation built
//! into the app in a window of its own, and the anonymous usage statistics,
//! sent only after the person has said yes to them (`signal_lab_engine::stats`;
//! a server and the command line never send them).

use std::sync::Arc;

use serde_json::Value;
use signal_lab_engine::secrets::SystemStore;
use signal_lab_engine::error::EngineError;
use signal_lab_engine::stats::{self, Stats};
use signal_lab_engine::{hub, Capture, EventSink, Failure, Host, Mode, Service};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, State, Url, Webview, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

/// The window of the interface (tauri.conf.json); the documentation's is `DOCS`.
const MAIN: &str = "main";
const DOCS: &str = "docs";

/// Engine events become Tauri events of the same name.
struct TauriEvents(AppHandle);

impl EventSink for TauriEvents {
    fn emit(&self, event: &str, payload: Value) {
        if let Err(error) = self.0.emit(event, payload) {
            tracing::warn!(event, %error, "could not deliver an event to the window");
        }
    }
}

/// Every engine command: `invoke("engine", { command, args })` from the interface —
/// from its window only. The documentation's window shares the app's origin, so it
/// could reach the bridge; it is told the command does not exist.
#[tauri::command]
async fn engine(webview: Webview, service: State<'_, Arc<Service>>, command: String, args: Option<Value>) -> Result<Value, Failure> {
    if webview.label() != MAIN {
        return Err(EngineError::new("command.unknown").with("name", &command).into());
    }
    service.invoke(&command, args.unwrap_or(Value::Null)).await
}

/// The documentation at `page` (`docs/ru/protocols/osc.html#send`), from the pages
/// built into the app, in a window of its own: opened, or brought forward and
/// turned to that page. It may show only the app's own pages; a link out of them
/// (GitHub, a download) opens in the system's browser.
#[tauri::command]
fn open_docs(app: AppHandle, webview: Webview, page: String) -> Result<(), String> {
    if webview.label() != MAIN {
        return Err("only the interface opens the documentation".into());
    }
    // A section of the page may follow `#`: letters, digits and dashes, as the headings' ids are.
    let (path, section) = page.split_once('#').unwrap_or((page.as_str(), ""));
    if !path.starts_with("docs/") || path.contains("..") || path.contains(':') || path.contains('\\') || !section.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("{page} is not a page of the documentation"));
    }
    let app_url = webview.url().map_err(|error| error.to_string())?;
    let mut url = app_url.join(&format!("/{path}")).map_err(|error| error.to_string())?;
    if !section.is_empty() {
        url.set_fragment(Some(section));
    }
    if let Some(window) = app.get_webview_window(DOCS) {
        window.navigate(url).map_err(|error| error.to_string())?;
        let _ = window.unminimize();
        let _ = window.set_focus();
        return Ok(());
    }
    let ours = move |url: &Url| url.origin() == app_url.origin();
    let (outside, opened) = (app.clone(), app.clone());
    let window = WebviewWindowBuilder::new(&app, DOCS, WebviewUrl::App(path.into()))
        .title("Signal Lab")
        .inner_size(1180.0, 820.0)
        .min_inner_size(480.0, 360.0)
        .on_navigation(move |url| {
            let here = ours(url);
            if !here {
                in_browser(&outside, url);
            }
            here
        })
        .on_new_window(move |url, _| {
            in_browser(&opened, &url);
            NewWindowResponse::Deny
        })
        .build()
        .map_err(|error| error.to_string())?;
    // A section: the page, then turned to it (the window is opened at the page alone).
    if !section.is_empty() {
        window.navigate(url).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// A link out of the documentation, in the system's browser or mail program.
fn in_browser(app: &AppHandle, url: &Url) {
    if !matches!(url.scheme(), "http" | "https" | "mailto") {
        return;
    }
    if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
        tracing::warn!(%url, %error, "could not open a link of the documentation");
    }
}

/// Whether this build looks for updates on its own: a release build, unless
/// SIGNALLAB_NO_UPDATE_CHECK is set (the end-to-end tour sets it). Asking by
/// hand, from About, always works.
#[tauri::command]
fn update_checks() -> bool {
    hub::automatic_here(cfg!(debug_assertions))
}

/// The interface's setting for the usage statistics: this install's id (the one
/// its update check sends; none where nothing can be kept), whether the person
/// has answered the question (`statistics.asked`) and whether they let the app
/// send (`statistics.enabled`) — at start and whenever either changes. The
/// sender heeds a change at once.
#[tauri::command]
fn stats_configure(webview: Webview, stats: State<'_, Arc<Stats>>, install_id: Option<String>, enabled: bool, asked: bool, channel: Option<String>) -> Result<(), String> {
    if webview.label() != MAIN {
        return Err("only the interface sets the statistics".into());
    }
    stats.set_channel(channel.as_deref().unwrap_or(stats::CHANNEL));
    stats.configure(install_id.as_deref(), enabled, asked);
    Ok(())
}

/// Looks for a newer release on `channel` (ProAnima Brand `upd-hub`,
/// `upd-channels`): the hub's answer for that channel, GitHub's latest release
/// only when the hub cannot be reached; the install's id goes with it. The
/// plugin's `check`, with the channel in the hub's address (its endpoints in
/// tauri.conf.json know only stable). Every download is still checked against
/// the key in tauri.conf.json before anything is installed.
#[tauri::command]
async fn update_check(webview: Webview, channel: String, install_id: Option<String>) -> Result<Option<Value>, String> {
    if webview.label() != MAIN {
        return Err("only the interface looks for updates".into());
    }
    let endpoints = hub::update_endpoints(&channel).iter().map(|url| url.parse::<Url>().map_err(|error| error.to_string())).collect::<Result<Vec<_>, _>>()?;
    let mut builder = webview.updater_builder().endpoints(endpoints).map_err(|error| error.to_string())?.timeout(std::time::Duration::from_secs(30));
    if let Some(id) = install_id.filter(|id| !id.is_empty()) {
        builder = builder.header("X-Install-Id", id).map_err(|error| error.to_string())?;
    }
    let Some(update) = builder.build().map_err(|error| error.to_string())?.check().await.map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    // The manifest's own date, as written (RFC 3339 in latest.json).
    let date = update.raw_json.get("pub_date").and_then(Value::as_str).map(str::to_string);
    // The plugin's own shape (`Update` in @tauri-apps/plugin-updater reads it); the
    // update is kept as the webview's resource for its download_and_install.
    let (current, version, body, raw) = (update.current_version.clone(), update.version.clone(), update.body.clone(), update.raw_json.clone());
    let rid = webview.resources_table().add(update);
    Ok(Some(serde_json::json!({ "rid": rid, "currentVersion": current, "version": version, "date": date, "body": body, "rawJson": raw })))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let host = Host::new(Arc::new(TauriEvents(app.handle().clone())), Capture::new());
            // The service starts the Inspector's pump, which needs the runtime.
            let service = tauri::async_runtime::block_on(async move { Service::new(host, Mode::Desktop, Arc::new(SystemStore)) });
            app.manage(Arc::new(service));
            // Usage statistics: only where the app looks for updates on its own — never
            // in a development build or the tour, which would reach the real hub.
            let usage = Arc::new(Stats::default());
            app.manage(usage.clone());
            if update_checks() {
                let version = app.package_info().version.to_string();
                tauri::async_runtime::spawn(stats::run(usage, stats::endpoint(), version, stats::BEAT));
            }
            // The window of tauri.conf.json, made here (it has "create": false) so a debug
            // build can open the webview's DevTools for the end-to-end tour — only when the
            // tour asks, and never in a release build.
            let config = app.config().app.windows.first().cloned().ok_or("tauri.conf.json has no window")?;
            #[allow(unused_mut)]
            let mut window = tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?;
            #[cfg(all(windows, debug_assertions))]
            if let Ok(port) = std::env::var("SIGNALLAB_E2E_DEVTOOLS_PORT") {
                // Tauri's own defaults, which giving any arguments replaces.
                window = window.additional_browser_args(&format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}"));
            }
            window.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![engine, update_checks, update_check, stats_configure, open_docs])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
