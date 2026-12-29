use super::checks::{check_button_url, check_image_url, check_text};
use serde::{Deserialize, Serialize};

const MAX_BUTTONS: usize = 2;
const MAX_LABEL: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Button {
    pub label: String,
    pub url: String,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    #[default]
    Playing = 0,
    Listening = 2,
    Watching = 3,
    Competing = 5,
}

/// `target` is an executable, or the `.app` bundle on macOS.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    pub id: String,
    pub enabled: bool,
    pub target: String,
    pub name: String,
    pub kind: ActivityKind,
    pub details: String,
    pub state: String,
    pub image_url: String,
    pub show_elapsed: bool,
    pub buttons: Vec<Button>,
}

fn trim(field: &mut String)
{
    *field = field.trim().to_string();
}

impl Button {
    fn is_blank(&self) -> bool
    {
        self.label.is_empty() && self.url.is_empty()
    }

    /// Discord counts bytes, so accented letters use up more room.
    fn validate(&self) -> Result<(), String>
    {
        if self.label.is_empty() || self.label.len() > MAX_LABEL {
            return Err(format!(
                "Button text must be between 1 and {MAX_LABEL} characters."
            ));
        }
        check_button_url(&self.url)
    }
}

impl Entry {
    pub fn normalize(&mut self)
    {
        trim(&mut self.name);
        trim(&mut self.details);
        trim(&mut self.state);
        trim(&mut self.image_url);
        for button in &mut self.buttons {
            trim(&mut button.label);
            trim(&mut button.url);
        }
        self.buttons.retain(|b| !b.is_blank());
    }

    fn validate_texts(&self) -> Result<(), String>
    {
        check_text("Name", &self.name)?;
        if !self.details.is_empty() {
            check_text("First line", &self.details)?;
        }
        if !self.state.is_empty() {
            check_text("Second line", &self.state)?;
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String>
    {
        if self.id.is_empty() || self.target.is_empty() {
            return Err("Choose an application first.".into());
        }
        self.validate_texts()?;
        if !self.image_url.is_empty() {
            check_image_url(&self.image_url)?;
        }
        if self.buttons.len() > MAX_BUTTONS {
            return Err(format!(
                "Discord allows {MAX_BUTTONS} buttons at most."
            ));
        }
        self.buttons.iter().try_for_each(Button::validate)
    }
}
