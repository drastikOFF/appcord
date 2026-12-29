mod config;
mod discord;
mod engine;
mod logos;
mod processes;

use config::{Config, Entry};
use engine::Statuses;
use logos::{Finder, Logo};
use processes::{RunningApp, Scanner};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{mpsc, Arc, Mutex},
    thread,
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WindowEvent, Wry,
};
use tauri_plugin_autostart::MacosLauncher;

/// Passed by the login item, so that AppCord starts without opening its window.
const HIDDEN_FLAG: &str = "--hidden";

struct AppState {
    config: Arc<Mutex<Config>>,
    path: PathBuf,
    wake: mpsc::Sender<()>,
    statuses: Mutex<Statuses>,
    pause_item: Mutex<Option<CheckMenuItem<Wry>>>,
}

impl AppState {
    /// Applies a change, and keeps it only if it could be saved.
    fn update(&self, change: impl FnOnce(&mut Config)) -> Result<Config, String> {
        let mut config = self.config.lock().unwrap();
        let mut next = config.clone();
        change(&mut next);
        next.save(&self.path).map_err(|e| format!("Could not save the settings: {e}"))?;
        *config = next.clone();
        let _ = self.wake.send(());
        Ok(next)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    config: Config,
    statuses: Statuses,
    /// How many apps Discord can display at once.
    slots: usize,
    version: String,
}

#[tauri::command]
fn snapshot(app: AppHandle, state: State<AppState>) -> Snapshot {
    Snapshot {
        config: state.config.lock().unwrap().clone(),
        statuses: state.statuses.lock().unwrap().clone(),
        slots: config::client_ids().len(),
        version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
fn save_entry(state: State<AppState>, mut entry: Entry) -> Result<Config, String> {
    entry.normalize();
    entry.validate()?;
    state.update(|c| match c.entries.iter_mut().find(|e| e.id == entry.id) {
        Some(existing) => *existing = entry,
        None => c.entries.push(entry),
    })
}

#[tauri::command]
fn delete_entry(state: State<AppState>, id: String) -> Result<Config, String> {
    state.update(|c| c.entries.retain(|e| e.id != id))
}

#[tauri::command]
fn set_single(state: State<AppState>, single: bool) -> Result<Config, String> {
    state.update(|c| c.single = single)
}

#[tauri::command]
fn set_paused(app: AppHandle, paused: bool) -> Result<Config, String> {
    let state = app.state::<AppState>();
    let result = state.update(|c| c.paused = paused);
    let actual = state.config.lock().unwrap().paused;
    if let Some(item) = &*state.pause_item.lock().unwrap() {
        let _ = item.set_checked(actual);
    }
    let _ = app.emit("paused", actual);
    result
}

#[tauri::command(async)]
fn running_apps() -> Result<Vec<RunningApp>, String> {
    Ok(processes::list(&Scanner::new()?.scan()))
}

#[tauri::command]
async fn find_logos(finder: State<'_, Finder>, name: String) -> Result<Vec<Logo>, String> {
    finder.find(&name).await
}

#[tauri::command]
async fn load_image(finder: State<'_, Finder>, url: String) -> Result<tauri::ipc::Response, String> {
    finder.image(&url).await.map(tauri::ipc::Response::new)
}

/// Turns a file chosen on disk into a target.
#[tauri::command]
fn describe_file(path: String) -> RunningApp {
    // Running processes report real paths, so symbolic links must be resolved. Windows is left
    // alone: there, canonicalize returns `\\?\` paths that never match.
    let target = if cfg!(unix) {
        Path::new(&path).canonicalize().unwrap_or_else(|_| path.clone().into())
    } else {
        path.into()
    };
    RunningApp { name: processes::display_name(&target), target: target.to_string_lossy().into_owned() }
}

fn show_window(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let paused = state.config.lock().unwrap().paused;
    let open = MenuItem::with_id(app, "open", "Open AppCord", true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", "Pause", true, paused, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &pause, &quit])?;
    // macOS recolors a monochrome icon to suit the menu bar; other systems need the color one.
    let icon = if cfg!(target_os = "macos") {
        tauri::include_image!("icons/tray.png")
    } else {
        tauri::include_image!("icons/32x32.png")
    };
    TrayIconBuilder::with_id("main")
        .icon_templated(icon)
        .tooltip("AppCord")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "pause" => {
                let paused = app.state::<AppState>().config.lock().unwrap().paused;
                let _ = set_paused(app.clone(), !paused);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    *state.pause_item.lock().unwrap() = Some(pause);
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        // Must stay first: a second launch only brings back the existing window.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            save_entry,
            delete_entry,
            set_single,
            set_paused,
            running_apps,
            find_logos,
            load_image,
            describe_file
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("config.json");
            let config = Config::load(&path).unwrap_or_else(|e| {
                // Keep the unreadable file aside rather than overwrite it.
                eprintln!("Unreadable settings ({e}), starting fresh.");
                let _ = std::fs::rename(&path, path.with_extension("broken.json"));
                Config::default()
            });
            app.manage(Finder::new()?);
            let config = Arc::new(Mutex::new(config));
            let (wake, woken) = mpsc::channel();
            app.manage(AppState {
                config: config.clone(),
                path,
                wake,
                statuses: Mutex::default(),
                pause_item: Mutex::default(),
            });

            let handle = app.handle().clone();
            thread::spawn(move || {
                engine::run(config, woken, |statuses| {
                    *handle.state::<AppState>().statuses.lock().unwrap() = statuses.clone();
                    let _ = handle.emit("statuses", statuses);
                })
            });

            let tray = build_tray(app.handle());
            if let Err(e) = &tray {
                eprintln!("No tray icon: {e}");
            }
            // Without a tray icon, a hidden window would be hard to get back.
            if tray.is_err() || !std::env::args().any(|a| a == HIDDEN_FLAG) {
                show_window(app.handle());
            } else {
                #[cfg(target_os = "macos")]
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.app_handle().tray_by_id("main").is_some() {
                    api.prevent_close();
                    let _ = window.hide();
                    #[cfg(target_os = "macos")]
                    let _ = window.app_handle().set_activation_policy(tauri::ActivationPolicy::Accessory);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to start AppCord")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_window(_app);
            }
        });
}
