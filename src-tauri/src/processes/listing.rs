use super::{
    paths::{find_bundle, get_target, is_system},
    Proc,
};
use serde::Serialize;
use std::{collections::BTreeMap, env, path::Path};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunningApp {
    pub name: String,
    pub target: String,
}

impl RunningApp {
    pub fn from_target(target: &Path) -> Self
    {
        let name = if cfg!(target_os = "linux") {
            target.file_name()
        } else {
            target.file_stem()
        };

        Self {
            name: name.unwrap_or_default().to_string_lossy().into_owned(),
            target: target.to_string_lossy().into_owned(),
        }
    }
}

/// On macOS, anything outside a bundle is a daemon or a command line tool.
fn is_app(exe: &Path) -> bool
{
    let is_tool = cfg!(target_os = "macos") && find_bundle(exe).is_none();

    !is_tool && !is_system(exe)
}

/// Every running app once, sorted by name.
pub fn list_apps(procs: &[Proc]) -> Vec<RunningApp>
{
    let own = env::current_exe().unwrap_or_default();
    let sorted: BTreeMap<_, _> = procs
        .iter()
        .filter(|p| p.exe != own && is_app(&p.exe))
        .map(|p| RunningApp::from_target(get_target(&p.exe)))
        .filter(|app| !app.name.is_empty())
        .map(|app| ((app.name.to_lowercase(), app.target.clone()), app))
        .collect();

    sorted.into_values().collect()
}
