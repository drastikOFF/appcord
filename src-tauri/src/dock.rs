#[cfg(target_os = "macos")]
use tauri::ActivationPolicy;
use tauri::{App, AppHandle};

#[cfg(target_os = "macos")]
pub fn set_in_dock(app: &AppHandle, is_visible: bool)
{
    let policy = if is_visible {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    };

    let _ = app.set_activation_policy(policy);
}

#[cfg(not(target_os = "macos"))]
pub fn set_in_dock(_app: &AppHandle, _is_visible: bool)
{
}

#[cfg(target_os = "macos")]
pub fn start_hidden(app: &mut App)
{
    app.set_activation_policy(ActivationPolicy::Accessory);
}

#[cfg(not(target_os = "macos"))]
pub fn start_hidden(_app: &mut App)
{
}
