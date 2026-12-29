use crate::{commands::settings, state::AppState, window};
use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Result, Wry,
};

pub const TRAY_ID: &str = "main";
const OPEN_ID: &str = "open";
const PAUSE_ID: &str = "pause";
const QUIT_ID: &str = "quit";
const NO_SHORTCUT: Option<&str> = None;

/// macOS recolors a monochrome icon. Other systems need the color one.
fn load_icon() -> Image<'static>
{
    if cfg!(target_os = "macos") {
        tauri::include_image!("icons/tray.png")
    } else {
        tauri::include_image!("icons/32x32.png")
    }
}

fn toggle_pause(app: &AppHandle)
{
    let is_paused = app.state::<AppState>().get_config().paused;

    let _ = settings::set_paused(app.clone(), !is_paused);
}

fn handle_menu(app: &AppHandle, event: MenuEvent)
{
    match event.id().as_ref() {
        OPEN_ID => window::show(app),
        PAUSE_ID => toggle_pause(app),
        QUIT_ID => app.exit(0),
        _ => {}
    }
}

fn build_menu(app: &AppHandle, pause: &CheckMenuItem<Wry>)
    -> Result<Menu<Wry>>
{
    let open =
        MenuItem::with_id(app, OPEN_ID, "Open AppCord", true, NO_SHORTCUT)?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit", true, NO_SHORTCUT)?;

    Menu::with_items(app, &[&open, pause, &quit])
}

pub fn build(app: &AppHandle) -> Result<()>
{
    let state = app.state::<AppState>();
    let is_paused = state.get_config().paused;
    let pause = CheckMenuItem::with_id(
        app, PAUSE_ID, "Pause", true, is_paused, NO_SHORTCUT,
    )?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(load_icon())
        .tooltip("AppCord")
        .menu(&build_menu(app, &pause)?)
        .on_menu_event(handle_menu)
        .build(app)?;
    *state.pause_item.lock().unwrap() = Some(pause);
    Ok(())
}
