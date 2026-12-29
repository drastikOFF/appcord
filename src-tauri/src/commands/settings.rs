use crate::{
    config::{get_client_ids, Config, Entry},
    engine::Statuses,
    state::AppState,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Serialize)]
pub struct Snapshot {
    config: Config,
    statuses: Statuses,
    slots: usize,
}

#[tauri::command]
pub fn get_snapshot(state: State<AppState>) -> Snapshot
{
    Snapshot {
        config: state.get_config(),
        statuses: state.get_statuses(),
        slots: get_client_ids().len(),
    }
}

#[tauri::command]
pub fn save_entry(
    state: State<AppState>,
    mut entry: Entry,
) -> Result<Config, String>
{
    entry.normalize();
    entry.validate()?;
    state.update(|config| config.put_entry(entry))
}

#[tauri::command]
pub fn delete_entry(
    state: State<AppState>,
    id: String,
) -> Result<Config, String>
{
    state.update(|config| config.entries.retain(|e| e.id != id))
}

#[tauri::command]
pub fn set_single(
    state: State<AppState>,
    single: bool,
) -> Result<Config, String>
{
    state.update(|config| config.single = single)
}

/// The window and the tray both show this setting, so both are told.
#[tauri::command]
pub fn set_paused(app: AppHandle, paused: bool) -> Result<Config, String>
{
    let state = app.state::<AppState>();
    let result = state.update(|config| config.paused = paused);
    let is_paused = state.get_config().paused;

    if let Some(item) = &*state.pause_item.lock().unwrap() {
        let _ = item.set_checked(is_paused);
    }
    let _ = app.emit("paused", is_paused);
    result
}
