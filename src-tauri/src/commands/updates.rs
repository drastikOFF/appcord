use crate::{
    updates::{self, Offer, Updates},
    window,
};
use tauri::{AppHandle, State};

/// The update found before the window was open.
#[tauri::command]
pub fn get_update(updates: State<Updates>) -> Option<Offer>
{
    updates.get().map(Offer::from)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<Offer>, String>
{
    updates::check(&app).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<(), String>
{
    let update = updates.get().ok_or("There is no update to install.")?;

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    app.restart()
}

/// The next check offers the update again.
#[tauri::command]
pub fn postpone_update(app: AppHandle, updates: State<Updates>)
{
    updates.set(None);
    window::close_if_quiet(&app);
}
