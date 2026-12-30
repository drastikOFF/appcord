use super::lock_state;
use crate::{dock::set_in_dock, tray};
use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

fn has_tray(app: &AppHandle) -> bool
{
    app.tray_by_id(tray::TRAY_ID).is_some()
}

pub fn handle_event(window: &Window, event: &WindowEvent)
{
    let app = window.app_handle();

    match event {
        WindowEvent::CloseRequested { .. } => {
            lock_state(app).size = window.inner_size().ok();
        }
        WindowEvent::Destroyed => {
            lock_state(app).is_open = false;
            set_in_dock(app, false);
        }
        _ => {}
    }
}

/// Without a window, the app keeps running as long as the tray can open one.
/// The exit has a code when it was asked for, from the tray or an update.
pub fn handle_run_event(app: &AppHandle, event: RunEvent)
{
    match event {
        RunEvent::ExitRequested { code: None, api, .. } if has_tray(app) => {
            api.prevent_exit();
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => super::show(app),
        _ => {}
    }
}
