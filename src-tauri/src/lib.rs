//! MISTER PLIS on a Mac or Windows computer: this app holds Python, keeps MISTER PLIS's code up to date from GitHub
//! (stable or beta), runs it on this computer only (`role = "client"`) and shows it in its window. MISTER PLIS itself
//! syncs with the lab's server; this app only starts, stops and updates it. See README.md and docs/CLIENT_PLAN.md in
//! mister-plis.

mod code;
mod paths;
mod proc;
mod runtime;
mod server;
mod state;

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use paths::Paths;
use server::Running;
use state::{ShellState, CHANNELS};

const READY_FIRST: Duration = Duration::from_secs(180); // the first start of a version compiles its Python files
const READY: Duration = Duration::from_secs(90);

struct Shell {
    paths: Paths,
    resources: PathBuf,
    running: Mutex<Option<Running>>,
    busy: Mutex<bool>,
    /// The window's own setup page, as it opened: tauri://localhost on a built Mac app, Tauri's dev server under
    /// `tauri dev` (where tauri://localhost holds no pages)
    own_page: Option<tauri::Url>,
}

fn shell(app: &AppHandle) -> tauri::State<'_, Shell> {
    app.state::<Shell>()
}

/// A line on the setup page while MISTER PLIS is being prepared.
fn progress(app: &AppHandle, text: &str) {
    let _ = app.emit("progress", json!({ "text": text }));
}

fn fail(app: &AppHandle, text: &str) {
    let _ = app.emit("failed", json!({ "text": text }));
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// ---- what the setup page asks -------------------------------------------------------------------------------------

#[tauri::command]
fn shell_info(app: AppHandle) -> serde_json::Value {
    let s = shell(&app);
    let st = ShellState::load(&s.paths);
    json!({
        "channel": st.channel, "current": st.current, "version": env!("CARGO_PKG_VERSION"),
        "repo": code::repo(), "folder": s.paths.root.display().to_string(),
    })
}

#[tauri::command]
fn choose_channel(app: AppHandle, channel: String) -> Result<(), String> {
    if !CHANNELS.contains(&channel.as_str()) {
        return Err("Choose stable or beta.".into());
    }
    let s = shell(&app);
    let mut st = ShellState::load(&s.paths);
    st.channel = Some(channel);
    st.save(&s.paths)?;
    boot(app);
    Ok(())
}

#[tauri::command]
fn boot(app: AppHandle) {
    std::thread::spawn(move || {
        if let Err(e) = start_flow(&app) {
            fail(&app, &e);
        }
    });
}

#[tauri::command]
fn open_folder(app: AppHandle) {
    let folder = shell(&app).paths.logs();
    let _ = app.opener().open_path(folder.display().to_string(), None::<&str>);
}

// ---- starting ------------------------------------------------------------------------------------------------------

/// Python ready, the newest code of the channel installed (when GitHub can be reached), MISTER PLIS started and shown.
fn start_flow(app: &AppHandle) -> Result<(), String> {
    let s = shell(app);
    {
        let mut busy = s.busy.lock().unwrap();
        if *busy {
            return Ok(());
        }
        *busy = true;
    }
    let result = (|| {
        if s.running.lock().unwrap().is_some() {
            return Ok(());
        }
        runtime::ensure(&s.paths, &s.resources, &|t| progress(app, t))?;
        let mut st = ShellState::load(&s.paths);
        let Some(channel) = st.channel.clone() else {
            let _ = app.emit("need-channel", json!({}));
            return Ok(());
        };
        progress(app, "Looking for the newest version…");
        let switched = match code::latest_commit(&channel) {
            Ok(latest) => install_and_switch(app, &mut st, &latest)?,
            Err(e) if st.current.is_some() => {
                progress(app, &format!("{e} Starting the version this computer has."));
                false
            }
            Err(e) => return Err(format!("{e}\n\nThe first start needs the internet, to download MISTER PLIS.")),
        };
        start_current(app, &mut st, switched)
    })();
    *s.busy.lock().unwrap() = false;
    result
}

/// Install `latest` if it isn't the current version; returns whether the current version changed.
fn install_and_switch(app: &AppHandle, st: &mut ShellState, latest: &str) -> Result<bool, String> {
    let s = shell(app);
    st.latest = Some(latest.to_string());
    if st.current.as_deref() == Some(latest) && code::is_installed(&s.paths, latest) {
        st.save(&s.paths)?;
        return Ok(false);
    }
    match code::install(&s.paths, latest, &|t| progress(app, t)) {
        Ok(()) => {
            if st.current.as_deref() != Some(latest) {
                st.previous = st.current.take();
                st.current = Some(latest.to_string());
            }
            st.save(&s.paths)?;
            Ok(true)
        }
        Err(e) if st.current.is_some() => {
            progress(app, &format!("The new version couldn't be installed ({e}); starting the one this computer has."));
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

/// Start the current version; a version that was just installed and doesn't start gives way to the one before.
fn start_current(app: &AppHandle, st: &mut ShellState, just_switched: bool) -> Result<(), String> {
    let s = shell(app);
    let commit = st.current.clone().ok_or("No version of MISTER PLIS is installed yet.")?;
    progress(app, "Starting MISTER PLIS…");
    match launch(app, &commit, if just_switched { READY_FIRST } else { READY }) {
        Ok(()) => {
            let keep: Vec<&str> = [st.current.as_deref(), st.previous.as_deref()].into_iter().flatten().collect();
            code::prune(&s.paths, &keep);
            Ok(())
        }
        Err(e) if just_switched && st.previous.is_some() => {
            progress(app, "The new version didn't start; going back to the one before.");
            std::mem::swap(&mut st.current, &mut st.previous);
            st.save(&s.paths)?;
            let back = st.current.clone().unwrap();
            launch(app, &back, READY).map_err(|e2| format!("{e}\n\n{e2}"))
        }
        Err(e) => Err(e),
    }
}

fn launch(app: &AppHandle, commit: &str, timeout: Duration) -> Result<(), String> {
    let s = shell(app);
    let mut r = server::start(&s.paths, commit)?;
    if let Err(e) = server::wait_ready(&mut r, &s.paths, timeout) {
        let _ = r.child.kill();
        let _ = r.child.wait();
        return Err(e);
    }
    let url = r.window_url();
    *s.running.lock().unwrap() = Some(r);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.navigate(url.parse().map_err(|e| format!("{e}"))?);
    }
    Ok(())
}

/// Stop MISTER PLIS (asking first when a job still runs); false when the person chose to wait.
fn stop_app(app: &AppHandle, why: &str) -> bool {
    let s = shell(app);
    let Some(r) = s.running.lock().unwrap().take() else { return true };
    match server::stop(r, false) {
        Ok(()) => true,
        Err((r, _)) => {
            let go = app
                .dialog()
                .message(format!("A job is still running in MISTER PLIS. {why} anyway? The job is stopped."))
                .title("MISTER PLIS")
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCancelCustom("Stop it".into(), "Wait".into()))
                .blocking_show();
            if go {
                let _ = server::stop(r, true);
                true
            } else {
                *s.running.lock().unwrap() = Some(r);
                false
            }
        }
    }
}

// ---- updates and channels (the menu) -------------------------------------------------------------------------------

fn check_updates(app: &AppHandle, quiet_if_none: bool) {
    let s = shell(app);
    let mut st = ShellState::load(&s.paths);
    let Some(channel) = st.channel.clone() else { return };
    let latest = match code::latest_commit(&channel) {
        Ok(l) => l,
        Err(e) => {
            if !quiet_if_none {
                app.dialog().message(e).title("MISTER PLIS").blocking_show();
            }
            return;
        }
    };
    if st.current.as_deref() == Some(latest.as_str()) {
        if !quiet_if_none {
            app.dialog().message(format!("You have the newest {channel} version.")).title("MISTER PLIS").blocking_show();
        }
        return;
    }
    let ok = app
        .dialog()
        .message(format!("A new {channel} version of MISTER PLIS is ready ({}). Install it now? MISTER PLIS restarts.", &latest[..7]))
        .title("MISTER PLIS")
        .buttons(MessageDialogButtons::OkCancelCustom("Install".into(), "Later".into()))
        .blocking_show();
    if !ok || !stop_app(app, "Update") {
        return;
    }
    show_main(app);
    if let Some(w) = app.get_webview_window("main") {
        // back to the setup page while the new version is installed (the app's own pages: tauri://localhost, on
        // Windows http://tauri.localhost; Tauri's dev server under `tauri dev`)
        let own = if cfg!(windows) { "http://tauri.localhost/index.html" } else { "tauri://localhost/index.html" };
        let page = shell(app).own_page.clone().unwrap_or_else(|| own.parse().unwrap());
        let _ = w.navigate(page);
    }
    let app2 = app.clone();
    std::thread::spawn(move || {
        let r = install_and_switch(&app2, &mut st, &latest).and_then(|switched| start_current(&app2, &mut st, switched));
        if let Err(e) = r {
            fail(&app2, &e);
        }
    });
}

fn set_channel(app: &AppHandle, channel: &str) {
    let s = shell(app);
    let mut st = ShellState::load(&s.paths);
    st.channel = Some(channel.to_string());
    let _ = st.save(&s.paths);
    refresh_menu(app);
    let app2 = app.clone();
    std::thread::spawn(move || check_updates(&app2, false));
}

// ---- the menu bar / tray icon --------------------------------------------------------------------------------------

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let st = ShellState::load(&shell(app).paths);
    let channel = st.channel.unwrap_or_default();
    let login = app.autolaunch().is_enabled().unwrap_or(false);
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", "Open MISTER PLIS", true, None::<&str>)?,
            &MenuItem::with_id(app, "sync", "Sync now", true, None::<&str>)?,
            &MenuItem::with_id(app, "server", "Open the lab's server in the browser", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "updates", "Check for updates…", true, None::<&str>)?,
            &CheckMenuItem::with_id(app, "ch-stable", "Stable versions", true, channel == "stable", None::<&str>)?,
            &CheckMenuItem::with_id(app, "ch-beta", "Beta versions (testing)", true, channel == "beta", None::<&str>)?,
            &CheckMenuItem::with_id(app, "login", "Start at login", true, login, None::<&str>)?,
            &MenuItem::with_id(app, "logs", "Show the log files", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit MISTER PLIS", true, None::<&str>)?,
        ],
    )
}

fn refresh_menu(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), build_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn on_menu(app: &AppHandle, id: &str) {
    let app = app.clone();
    match id {
        "open" => show_main(&app),
        "sync" => {
            std::thread::spawn(move || {
                let s = shell(&app);
                let guard = s.running.lock().unwrap();
                if let Some(r) = guard.as_ref() {
                    let _ = server::api(r, "POST", "/api/client/sync", None);
                }
            });
        }
        "server" => {
            let address = {
                let s = shell(&app);
                let guard = s.running.lock().unwrap();
                guard.as_ref().and_then(|r| server::api(r, "GET", "/api/client/status", None).ok())
                    .and_then(|v| v.get("server").and_then(|a| a.as_str()).map(String::from))
                    .filter(|a| !a.is_empty())
            };
            match address {
                Some(a) => {
                    let _ = app.opener().open_url(a, None::<&str>);
                }
                None => {
                    app.dialog().message("This computer isn't connected to a lab server yet: MISTER PLIS → Lab server.")
                        .title("MISTER PLIS").show(|_| {});
                }
            }
        }
        "updates" => {
            std::thread::spawn(move || check_updates(&app, false));
        }
        "ch-stable" => set_channel(&app, "stable"),
        "ch-beta" => set_channel(&app, "beta"),
        "login" => {
            let al = app.autolaunch();
            let _ = if al.is_enabled().unwrap_or(false) { al.disable() } else { al.enable() };
            refresh_menu(&app);
        }
        "logs" => open_folder(app.clone()),
        "quit" => {
            std::thread::spawn(move || {
                if stop_app(&app, "Quit") {
                    app.exit(0);
                }
            });
        }
        _ => {}
    }
}

/// Every 15 seconds: the status line under the icon ("2 jobs to send", "can't reach the lab's server"), and a
/// notification when jobs that ran on the lab's server have come back.
fn watch_status(app: AppHandle) {
    let mut was_waiting: Option<u64> = None;
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        let text = {
            let s = shell(&app);
            let guard = s.running.lock().unwrap();
            guard.as_ref().and_then(|r| server::api(r, "GET", "/api/client/status", None).ok())
        };
        let Some(st) = text else { continue };
        let waiting_now = st.get("waiting").and_then(|v| v.as_u64()).unwrap_or(0);
        if let Some(before) = was_waiting {
            if waiting_now < before {
                let n = before - waiting_now;
                let body = if n == 1 {
                    "A job that ran on the lab's server is back: Jobs & results.".to_string()
                } else {
                    format!("{n} jobs that ran on the lab's server are back: Jobs & results.")
                };
                let _ = app.notification().builder().title("MISTER PLIS").body(body).show();
            }
        }
        was_waiting = Some(waiting_now);
        let mut line = String::from("MISTER PLIS");
        if !st.get("paired").and_then(|v| v.as_bool()).unwrap_or(false) {
            line.push_str(" — not connected to a lab server");
        } else {
            let to_send = st.get("to_send").and_then(|v| v.as_u64()).unwrap_or(0);
            let waiting = st.get("waiting").and_then(|v| v.as_u64()).unwrap_or(0);
            if to_send + waiting > 0 {
                line.push_str(&format!(" — {} to send", to_send + waiting));
            } else if st.get("last_error").and_then(|v| v.as_str()).map(|e| !e.is_empty()).unwrap_or(false) {
                line.push_str(" — the lab's server can't be reached");
            } else {
                line.push_str(" — everything synced");
            }
        }
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_tooltip(Some(line));
        }
    });
}

// ---- the app -------------------------------------------------------------------------------------------------------

pub fn run() {
    let paths = Paths::new().expect("a folder for MISTER PLIS");
    let hidden = std::env::args().any(|a| a == "--hidden"); // started at login: only the icon
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![shell_info, choose_channel, boot, open_folder])
        .setup(move |app| {
            let resources = app.path().resource_dir().unwrap_or_default();
            let own_page = app.get_webview_window("main").and_then(|w| w.url().ok());
            app.manage(Shell { paths: paths.clone(), resources, running: Mutex::new(None), busy: Mutex::new(false), own_page });
            let handle = app.handle().clone();
            let menu = build_menu(&handle)?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("an icon"))
                .tooltip("MISTER PLIS")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| on_menu(app, event.id.as_ref()))
                .build(app)?;
            if hidden {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
                boot(handle.clone()); // the page isn't open: start from here
            }
            watch_status(handle.clone());
            let h2 = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(6 * 3600));
                loop {
                    check_updates(&h2, true);
                    std::thread::sleep(Duration::from_secs(24 * 3600));
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // closing the window keeps MISTER PLIS (and its sync) running; Quit is in the menu
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .build(tauri::generate_context!())
        .expect("MISTER PLIS couldn't start");
    app.run(|app, event| match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_main(app),
        // Quit from the Dock / the system (no exit code: not our own app.exit): stop MISTER PLIS first
        RunEvent::ExitRequested { api, code: None, .. } => {
            let s = shell(app);
            let running = s.running.lock().unwrap().take();
            if let Some(r) = running {
                api.prevent_exit();
                let app2 = app.clone();
                std::thread::spawn(move || {
                    let _ = server::stop(r, true);
                    app2.exit(0);
                });
            }
        }
        _ => {}
    });
}
