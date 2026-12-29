use crate::{config::Config, engine::Statuses};
use std::{
    path::PathBuf,
    sync::{mpsc::Sender, Arc, Mutex},
};
use tauri::{menu::CheckMenuItem, Wry};

pub struct AppState {
    config: Arc<Mutex<Config>>,
    path: PathBuf,
    wake: Sender<()>,
    statuses: Mutex<Statuses>,
    pub pause_item: Mutex<Option<CheckMenuItem<Wry>>>,
}

impl AppState {
    pub fn new(
        config: Arc<Mutex<Config>>,
        path: PathBuf,
        wake: Sender<()>,
    ) -> Self
    {
        Self {
            config,
            path,
            wake,
            statuses: Mutex::default(),
            pause_item: Mutex::default(),
        }
    }

    pub fn get_config(&self) -> Config
    {
        self.config.lock().unwrap().clone()
    }

    pub fn get_statuses(&self) -> Statuses
    {
        self.statuses.lock().unwrap().clone()
    }

    pub fn set_statuses(&self, statuses: &Statuses)
    {
        *self.statuses.lock().unwrap() = statuses.clone();
    }

    /// Applies a change, and keeps it only if it could be saved.
    pub fn update(
        &self,
        change: impl FnOnce(&mut Config),
    ) -> Result<Config, String>
    {
        let mut config = self.config.lock().unwrap();
        let mut next = config.clone();

        change(&mut next);
        next.save(&self.path)
            .map_err(|e| format!("Could not save the settings: {e}"))?;
        *config = next.clone();
        let _ = self.wake.send(());
        Ok(next)
    }
}
