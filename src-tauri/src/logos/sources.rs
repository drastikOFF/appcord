use super::Logo;
use serde::Deserialize;
use serde_json::Value;

const GAME_ICONS: &str = "https://cdn.discordapp.com/app-icons";

#[derive(Clone, Copy)]
pub enum Store {
    MacApps,
    Flathub,
    PhoneApps,
}

/// Only what is needed from the list of games of Discord, which is large.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Game {
    id: String,
    pub name: String,
    icon_hash: Option<String>,
}

impl Game {
    pub fn has_icon(&self) -> bool
    {
        self.icon_hash.is_some()
    }

    pub fn make_logo(&self) -> Option<Logo>
    {
        let hash = self.icon_hash.as_ref()?;
        let url = format!("{GAME_ICONS}/{}/{hash}.png?size=256", self.id);

        Some(Logo {
            name: self.name.clone(),
            url,
            source: "Discord",
            sure: false,
        })
    }
}

fn make_logo(name: &Value, url: String, source: &'static str) -> Option<Logo>
{
    let name = name.as_str()?.to_string();

    Some(Logo { name, url, source, sure: false })
}

/// The `.jpg` version of an icon has white corners.
fn parse_store_app(app: &Value) -> Option<Logo>
{
    let url = app["artworkUrl512"].as_str()?.replace("bb.jpg", "bb.png");

    make_logo(&app["trackName"], url, "App Store")
}

fn parse_flathub_app(app: &Value) -> Option<Logo>
{
    make_logo(&app["name"], app["icon"].as_str()?.to_string(), "Flathub")
}

fn parse_list(list: &Value, parse: fn(&Value) -> Option<Logo>) -> Vec<Logo>
{
    list.as_array().into_iter().flatten().filter_map(parse).collect()
}

pub fn parse_store(store: Store, answer: &Value) -> Vec<Logo>
{
    match store {
        Store::Flathub => parse_list(&answer["hits"], parse_flathub_app),
        _ => parse_list(&answer["results"], parse_store_app),
    }
}
