use crate::{
    commands::{apps, settings, updates},
    config::Config,
    dock::start_hidden,
    engine,
    logos::Finder,
    state::AppState,
    tray,
    updates::{watch, Updates},
    window::{self, SharedState},
};
use std::{
    error::Error,
    path::Path,
    sync::{
        mpsc::{self, Receiver},
        Arc, Mutex,
    },
    thread,
};
use tauri::{App, AppHandle, Builder, Emitter, Manager, Wry};
use tauri_plugin_autostart::MacosLauncher;

const CONFIG_FILE: &str = "config.json";
const BROKEN_EXTENSION: &str = "broken.json";
const HIDDEN_FLAG: &str = "--hidden";

/// Keeps an unreadable file aside rather than overwrite it.
fn load_config(path: &Path) -> Config
{
    Config::load(path).unwrap_or_else(|e| {
        eprintln!("Unreadable settings ({e}), starting fresh.");
        let _ = std::fs::rename(path, path.with_extension(BROKEN_EXTENSION));
        Config::default()
    })
}

fn start_engine(
    app: &AppHandle,
    config: Arc<Mutex<Config>>,
    woken: Receiver<()>,
)
{
    let handle = app.clone();

    thread::spawn(move || {
        engine::run(config, woken, |statuses| {
            handle.state::<AppState>().set_statuses(statuses);
            let _ = handle.emit("statuses", statuses);
        })
    });
}

/// A hidden window would be hard to get back without a tray icon.
fn open_first_window(app: &mut App, has_tray: bool)
{
    let is_hidden = std::env::args().any(|a| a == HIDDEN_FLAG);

    if is_hidden && has_tray {
        start_hidden(app);
    } else {
        window::show(app.handle());
    }
}

fn set_up(app: &mut App) -> Result<(), Box<dyn Error>>
{
    let path = app.path().app_config_dir()?.join(CONFIG_FILE);
    let config = Arc::new(Mutex::new(load_config(&path)));
    let (wake, woken) = mpsc::channel();

    app.manage(Finder::new()?);
    app.manage(SharedState::default());
    app.manage(Updates::default());
    app.manage(AppState::new(config.clone(), path, wake));
    start_engine(app.handle(), config, woken);
    let tray = tray::build(app.handle());
    if let Err(e) = &tray {
        eprintln!("No tray icon: {e}");
    }
    open_first_window(app, tray.is_ok());
    let handle = app.handle().clone();
    thread::spawn(move || watch(handle));
    Ok(())
}

/// The single instance plugin must stay first.
fn add_plugins(builder: Builder<Wry>) -> Builder<Wry>
{
    let launcher = MacosLauncher::LaunchAgent;
    let flags = Some(vec![HIDDEN_FLAG]);

    builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show(app)
        }))
        .plugin(tauri_plugin_autostart::init(launcher, flags))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
}

fn add_commands(builder: Builder<Wry>) -> Builder<Wry>
{
    builder.invoke_handler(tauri::generate_handler![
        settings::get_snapshot,
        settings::save_entry,
        settings::delete_entry,
        settings::set_single,
        settings::set_paused,
        apps::list_running_apps,
        apps::describe_file,
        apps::find_logos,
        apps::load_image,
        updates::get_update,
        updates::check_update,
        updates::install_update,
        updates::postpone_update
    ])
}

pub fn run()
{
    add_commands(add_plugins(Builder::default()))
        .setup(set_up)
        .on_window_event(window::handle_event)
        .build(tauri::generate_context!())
        .expect("failed to start AppCord")
        .run(window::handle_run_event);
}
