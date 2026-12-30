use crate::logos::{
    names::{get_search_name, match_names, Match},
    ranking::rank_logos,
    sources::{parse_store, Game, Store},
    Logo,
};
use serde_json::json;

fn make_logo(name: &str, url: &str) -> Logo
{
    let source = "Flathub";

    Logo { name: name.into(), url: url.into(), source, sure: false }
}

#[test]
fn matches_names()
{
    let cases = [
        ("Blender", "blender", Match::Exact),
        ("Spotify", "Spotify: Music and Podcasts", Match::WithTagline),
        ("Canva", "Canva - Design", Match::WithTagline),
        ("Blender", "Blender 3D: Image to 3D", Match::Longer),
        ("Xcode", "WhatsApp", Match::None),
        ("Code", "Codeshot", Match::None),
        ("...", "Anything", Match::None),
    ];

    for (wanted, found, expected) in cases {
        assert_eq!(match_names(wanted, found), expected, "{found}");
    }
}

#[test]
fn known_executables_get_their_real_name()
{
    assert_eq!(get_search_name("Code.exe"), "Visual Studio Code");
    assert_eq!(get_search_name("Blender Launcher"), "Blender");
    assert_eq!(get_search_name(" Blender "), "Blender");
}

#[test]
fn ranks_best_first_and_drops_the_rest()
{
    let found = vec![
        make_logo("WhatsApp", "https://a.io/w.png"),
        make_logo("Blender 3D", "https://a.io/3d.png"),
        make_logo("Blender", "http://a.io/unsafe.png"),
        make_logo("Blender", "https://a.io/b.png"),
        make_logo("Blender", "https://a.io/b.png"),
    ];
    let ranked = rank_logos("Blender", found);

    assert_eq!(ranked.len(), 2);
    assert_eq!(ranked[0].url, "https://a.io/b.png");
    assert!(ranked[0].sure);
    assert_eq!(ranked[1].url, "https://a.io/3d.png");
    assert!(!ranked[1].sure);
}

#[test]
fn reads_the_stores()
{
    let apple = json!({ "results": [
        { "trackName": "A", "artworkUrl512": "https://a.io/512bb.jpg" }, {},
    ] });
    let flathub = json!({ "hits": [
        { "name": "B", "icon": "https://b.io/b.png" },
        { "name": "C", "icon": null },
    ] });
    let apps = parse_store(Store::MacApps, &apple);

    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].url, "https://a.io/512bb.png");
    assert_eq!(
        parse_store(Store::Flathub, &flathub),
        [make_logo("B", "https://b.io/b.png")]
    );
}

#[test]
fn reads_the_games()
{
    let games = json!([
        { "id": "1", "name": "D", "icon_hash": "h", "aliases": ["x"] },
        { "id": "2", "name": "E", "icon_hash": null },
    ]);
    let url = "https://cdn.discordapp.com/app-icons/1/h.png?size=256";
    let games: Vec<Game> = serde_json::from_value(games).unwrap();
    let logo = games[0].make_logo().unwrap();

    assert_eq!(logo.name, "D");
    assert_eq!(logo.url, url);
    assert!(games[0].has_icon());
    assert!(!games[1].has_icon());
    assert_eq!(games[1].make_logo(), None);
}
