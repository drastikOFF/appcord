use super::Logo;
use serde_json::Value;

#[derive(Clone, Copy)]
pub enum Store {
    MacApps,
    Flathub,
    PhoneApps,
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

fn parse_game(game: &Value) -> Option<Logo>
{
    let id = game["id"].as_str()?;
    let hash = game["icon_hash"].as_str()?;
    let folder = "https://cdn.discordapp.com/app-icons";

    make_logo(
        &game["name"],
        format!("{folder}/{id}/{hash}.png?size=256"),
        "Discord",
    )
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

pub fn parse_games(answer: &Value) -> Vec<Logo>
{
    parse_list(answer, parse_game)
}
