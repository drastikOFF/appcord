mod schedule;
#[cfg(test)]
mod tests;
mod watcher;

pub use watcher::watch;

use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// The update to offer in the window.
#[derive(Default)]
pub struct Updates(Mutex<Option<Update>>);

#[derive(Clone, Serialize)]
pub struct Offer {
    version: String,
    current: String,
}

impl From<Update> for Offer {
    fn from(update: Update) -> Self
    {
        Self { version: update.version, current: update.current_version }
    }
}

impl Updates {
    pub fn get(&self) -> Option<Update>
    {
        self.0.lock().unwrap().clone()
    }

    pub fn set(&self, update: Option<Update>)
    {
        *self.0.lock().unwrap() = update;
    }
}

pub async fn check(app: &AppHandle) -> Result<Option<Offer>, Error>
{
    let update = app.updater()?.check().await?;

    app.state::<Updates>().set(update.clone());
    Ok(update.map(Offer::from))
}
