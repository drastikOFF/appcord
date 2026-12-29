use super::Entry;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Error, ErrorKind, Result},
    path::Path,
};

/// With `single`, only the most recently started app is shown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub entries: Vec<Entry>,
    pub paused: bool,
    pub single: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self>
    {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(Error::from),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Goes through a temporary file, so a crash cannot leave half a config.
    pub fn save(&self, path: &Path) -> Result<()>
    {
        let temp = path.with_extension("tmp");

        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }

    pub fn put_entry(&mut self, entry: Entry)
    {
        match self.entries.iter_mut().find(|e| e.id == entry.id) {
            Some(existing) => *existing = entry,
            None => self.entries.push(entry),
        }
    }
}
