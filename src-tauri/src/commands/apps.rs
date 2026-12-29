use crate::{
    logos::{Finder, Logo},
    processes::{self, RunningApp, Scanner},
};
use std::path::{Path, PathBuf};
use tauri::{ipc::Response, State};

/// Running processes report real paths, so symbolic links must be resolved.
/// On Windows, `canonicalize` returns `\\?\` paths that never match.
fn resolve_target(path: String) -> PathBuf
{
    if cfg!(windows) {
        return path.into();
    }
    Path::new(&path).canonicalize().unwrap_or(path.into())
}

#[tauri::command(async)]
pub fn list_running_apps() -> Result<Vec<RunningApp>, String>
{
    Ok(processes::list_apps(&Scanner::new()?.scan()))
}

#[tauri::command]
pub fn describe_file(path: String) -> RunningApp
{
    RunningApp::from_target(&resolve_target(path))
}

#[tauri::command]
pub async fn find_logos(
    finder: State<'_, Finder>,
    name: String,
) -> Result<Vec<Logo>, String>
{
    finder.find(&name).await
}

#[tauri::command]
pub async fn load_image(
    finder: State<'_, Finder>,
    url: String,
) -> Result<Response, String>
{
    finder.load_image(&url).await.map(Response::new)
}
