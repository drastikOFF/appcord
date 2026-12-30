use super::lock_state;
use tauri::{
    AppHandle, Result, UserAttentionType, WebviewWindow, WebviewWindowBuilder,
};

pub fn bring_to_front(window: &WebviewWindow)
{
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

fn restore_size(app: &AppHandle, window: &WebviewWindow) -> Result<()>
{
    let size = lock_state(app).size;

    if let Some(size) = size {
        window.set_size(size)?;
        window.center()?;
    }
    Ok(())
}

pub fn create(app: &AppHandle, is_quiet: bool) -> Result<()>
{
    let config = &app.config().app.windows[0];
    let window = WebviewWindowBuilder::from_config(app, config)?
        .visible(is_quiet)
        .focused(!is_quiet)
        .build()?;
    let attention = Some(UserAttentionType::Informational);

    restore_size(app, &window)?;
    if is_quiet {
        return window.request_user_attention(attention);
    }
    bring_to_front(&window);
    Ok(())
}
