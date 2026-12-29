//! User settings, and the rules an entry must satisfy before Discord accepts it.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

/// Application IDs from the Discord developer portal.
///
/// Discord displays one activity per application ID, so the number of IDs is the number of apps
/// AppCord can show at once. These are public identifiers, not secrets. Never add a client secret
/// or a bot token here.
pub const DISCORD_CLIENT_IDS: [&str; 4] =
    ["1587582688561467494", "1587584217452380192", "1587584347567816726", "1587585356021371158"];

/// The IDs in use. During development, `APPCORD_DISCORD_CLIENT_IDS` replaces them with a
/// comma-separated list.
pub fn client_ids() -> Vec<String> {
    match std::env::var("APPCORD_DISCORD_CLIENT_IDS") {
        Ok(ids) => ids.split(',').map(str::trim).filter(|i| !i.is_empty()).map(String::from).collect(),
        Err(_) => DISCORD_CLIENT_IDS.map(String::from).to_vec(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Button {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    #[default]
    Playing,
    Listening,
    Watching,
    Competing,
}

impl ActivityKind {
    pub fn code(self) -> u8 {
        match self {
            Self::Playing => 0,
            Self::Listening => 2,
            Self::Watching => 3,
            Self::Competing => 5,
        }
    }
}

/// One application the user added.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    pub id: String,
    pub enabled: bool,
    /// Executable path, or the `.app` bundle on macOS.
    pub target: String,
    pub name: String,
    pub kind: ActivityKind,
    pub details: String,
    pub state: String,
    pub image_url: String,
    pub show_elapsed: bool,
    pub buttons: Vec<Button>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub entries: Vec<Entry>,
    pub paused: bool,
    /// Show only the most recently started app instead of all of them.
    pub single: bool,
}

fn check_text(label: &str, value: &str, required: bool) -> Result<(), String> {
    let len = value.chars().count();
    if len == 0 && !required {
        return Ok(());
    }
    if !(2..=128).contains(&len) {
        return Err(format!("{label} must be between 2 and 128 characters."));
    }
    Ok(())
}

pub fn check_url(label: &str, value: &str, max: usize, schemes: &[&str]) -> Result<(), String> {
    let rest = schemes.iter().find_map(|s| value.strip_prefix(s));
    let valid = rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/'))
        && !value.contains(char::is_whitespace);
    if !valid {
        return Err(format!("{label} must be a link starting with {}.", schemes.join(" or ")));
    }
    if value.len() > max {
        return Err(format!("{label} is too long ({max} characters at most)."));
    }
    Ok(())
}

impl Entry {
    /// Trims the fields and drops the buttons left blank.
    pub fn normalize(&mut self) {
        for field in [&mut self.name, &mut self.details, &mut self.state, &mut self.image_url] {
            *field = field.trim().to_string();
        }
        for button in &mut self.buttons {
            button.label = button.label.trim().to_string();
            button.url = button.url.trim().to_string();
        }
        self.buttons.retain(|b| !b.label.is_empty() || !b.url.is_empty());
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.target.is_empty() {
            return Err("Choose an application first.".into());
        }
        check_text("Name", &self.name, true)?;
        check_text("First line", &self.details, false)?;
        check_text("Second line", &self.state, false)?;
        if !self.image_url.is_empty() {
            check_url("Image", &self.image_url, 256, &["https://"])?;
        }
        if self.buttons.len() > 2 {
            return Err("Discord allows 2 buttons at most.".into());
        }
        for button in &self.buttons {
            // Discord counts bytes here, so accented letters use up more room.
            if button.label.is_empty() || button.label.len() > 32 {
                return Err("Button text must be between 1 and 32 characters.".into());
            }
            check_url("Button link", &button.url, 512, &["https://", "http://"])?;
        }
        Ok(())
    }
}

impl Config {
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Writes to a temporary file first, so a crash cannot leave a half-written config.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> Entry {
        Entry { id: "1".into(), target: "/bin/x".into(), name: "Editor".into(), ..Default::default() }
    }

    #[test]
    fn accepts_a_minimal_entry() {
        assert_eq!(entry().validate(), Ok(()));
    }

    #[test]
    fn rejects_what_discord_would_refuse() {
        let bad = [
            Entry { name: "A".into(), ..entry() },
            Entry { details: "x".repeat(129), ..entry() },
            Entry { image_url: "http://example.com/a.png".into(), ..entry() },
            Entry { image_url: "https://".into(), ..entry() },
            Entry { buttons: vec![Button { label: "Site".into(), url: "javascript:x".into() }], ..entry() },
            Entry { buttons: vec![Button { label: String::new(), url: "https://a.io".into() }], ..entry() },
        ];
        for e in bad {
            assert!(e.validate().is_err(), "{e:?}");
        }
    }

    #[test]
    fn normalize_drops_blank_buttons() {
        let mut e = Entry { name: "  Editor ".into(), buttons: vec![Button::default(); 2], ..entry() };
        e.normalize();
        assert_eq!(e.name, "Editor");
        assert!(e.buttons.is_empty());
    }

    #[test]
    fn config_survives_a_round_trip() {
        let dir = std::env::temp_dir().join(format!("appcord-config-{}", std::process::id()));
        let path = dir.join("config.json");
        assert_eq!(Config::load(&path).unwrap(), Config::default());
        let config = Config { entries: vec![entry()], paused: true, single: false };
        config.save(&path).unwrap();
        config.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), config);
        fs::remove_dir_all(dir).unwrap();
    }
}
