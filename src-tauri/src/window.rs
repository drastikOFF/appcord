use crate::{dock::set_in_dock, tray};
use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

const MAIN_WINDOW: &str = "main";

pub fn show(app: &AppHandle)
{
    set_in_dock(app, true);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Closing the window only hides it, as long as the tray can bring it back.
pub fn handle_event(window: &Window, event: &WindowEvent)
{
    let app = window.app_handle();
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };

    if app.tray_by_id(tray::TRAY_ID).is_some() {
        api.prevent_close();
        let _ = window.hide();
        set_in_dock(app, false);
    }
}

#[cfg(target_os = "macos")]
pub fn handle_run_event(app: &AppHandle, event: RunEvent)
{
    if let RunEvent::Reopen { .. } = event {
        show(app);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn handle_run_event(_app: &AppHandle, _event: RunEvent)
{
}
