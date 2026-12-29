//! Looks up an app's logo by name.
//!
//! Discord only accepts public image links, so an icon taken from the computer would not work.
//! Only the app's name is sent to the sources below.

use crate::config::check_url;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};

const LIMIT: usize = 6;
const MAX_IMAGE: usize = 8 << 20;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Logo {
    pub name: String,
    pub url: String,
    pub source: &'static str,
    /// The names agree well enough to use this logo without asking.
    pub sure: bool,
}

type Found = Result<Vec<Logo>, reqwest::Error>;

fn logo(name: &str, url: &str, source: &'static str) -> Logo {
    Logo { name: name.into(), url: url.into(), source, sure: false }
}

/// Lowercase words, without punctuation or an `.exe` ending.
fn words(name: &str) -> String {
    let lower = name.to_lowercase();
    let base = lower.strip_suffix(".exe").unwrap_or(&lower);
    let spaced: String = base.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Executables whose file name is not the name people know.
fn search_name(name: &str) -> String {
    let known = match words(name).as_str() {
        "code" => "Visual Studio Code",
        "chrome" => "Google Chrome",
        "msedge" => "Microsoft Edge",
        "winword" => "Microsoft Word",
        "excel" => "Microsoft Excel",
        "powerpnt" => "Microsoft PowerPoint",
        "photoshop" => "Adobe Photoshop",
        "resolve" => "DaVinci Resolve",
        "obs64" | "obs" => "OBS Studio",
        "blender launcher" => "Blender",
        _ => return name.trim().to_string(),
    };
    known.to_string()
}

/// 3: same name. 2: same name followed by a tagline. 1: longer name. 0: something else.
fn score(wanted: &str, found: &str) -> u8 {
    let (w, f) = (words(wanted), words(found));
    if w.is_empty() {
        return 0;
    }
    // "Spotify: Music and Podcasts", "Canva - Design"
    let title = found.split([':', '|']).next().and_then(|t| t.split(" - ").next()).unwrap_or(found);
    if w == f {
        3
    } else if w == words(title) {
        2
    } else if format!(" {f} ").contains(&format!(" {w} ")) {
        1
    } else {
        0
    }
}

/// Keeps the logos whose name matches, best first, without duplicates.
fn rank(wanted: &str, found: Vec<Logo>) -> Vec<Logo> {
    let mut seen = HashSet::new();
    let mut scored: Vec<_> = found
        .into_iter()
        .map(|l| (score(wanted, &l.name), l))
        .filter(|(s, l)| *s > 0 && check_url("Image", &l.url, 256, &["https://"]).is_ok() && seen.insert(l.url.clone()))
        .collect();
    scored.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    scored.into_iter().take(LIMIT).map(|(s, l)| Logo { sure: s >= 2, ..l }).collect()
}

fn parse_app_store(answer: &Value) -> Vec<Logo> {
    let results = answer["results"].as_array().into_iter().flatten();
    results
        .filter_map(|r| {
            // The .jpg version has white corners.
            let url = r["artworkUrl512"].as_str()?.replace("bb.jpg", "bb.png");
            Some(logo(r["trackName"].as_str()?, &url, "App Store"))
        })
        .collect()
}

fn parse_flathub(answer: &Value) -> Vec<Logo> {
    let hits = answer["hits"].as_array().into_iter().flatten();
    hits.filter_map(|h| Some(logo(h["name"].as_str()?, h["icon"].as_str()?, "Flathub"))).collect()
}

fn parse_discord(answer: &Value) -> Vec<Logo> {
    let apps = answer.as_array().into_iter().flatten();
    apps.filter_map(|a| {
        let (id, hash) = (a["id"].as_str()?, a["icon_hash"].as_str()?);
        let url = format!("https://cdn.discordapp.com/app-icons/{id}/{hash}.png?size=256");
        Some(logo(a["name"].as_str()?, &url, "Discord"))
    })
    .collect()
}

#[derive(Clone)]
pub struct Finder {
    http: reqwest::Client,
    /// Discord's list of known games. It is large, so it is fetched once, and only if needed.
    games: Arc<Mutex<Option<Arc<Vec<Logo>>>>>,
}

impl Finder {
    pub fn new() -> Result<Self, reqwest::Error> {
        // Same provider as the updater plugin: the alternative needs a C toolchain to build.
        // Setting it fails only if one is already set, which suits us too.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        // Also applies to redirects, so an image link cannot lead to an unencrypted address.
        let http = reqwest::Client::builder()
            .https_only(true)
            .timeout(Duration::from_secs(12))
            .user_agent("AppCord")
            .build()?;
        Ok(Self { http, games: Arc::default() })
    }

    async fn json(&self, request: reqwest::RequestBuilder) -> Result<Value, reqwest::Error> {
        request.send().await?.error_for_status()?.json().await
    }

    async fn app_store(&self, name: &str, entity: &str) -> Found {
        let request = self
            .http
            .get("https://itunes.apple.com/search")
            .query(&[("term", name), ("entity", entity), ("limit", "8")]);
        Ok(parse_app_store(&self.json(request).await?))
    }

    async fn flathub(&self, name: &str) -> Found {
        let request =
            self.http.post("https://flathub.org/api/v2/search").json(&json!({ "query": name, "filters": [] }));
        Ok(parse_flathub(&self.json(request).await?))
    }

    async fn discord(&self) -> Result<Arc<Vec<Logo>>, reqwest::Error> {
        if let Some(games) = self.games.lock().unwrap().clone() {
            return Ok(games);
        }
        let request = self.http.get("https://discord.com/api/v10/applications/detectable");
        let games = Arc::new(parse_discord(&self.json(request).await?));
        *self.games.lock().unwrap() = Some(games.clone());
        Ok(games)
    }

    /// Downloads an image, so that the interface can read its pixels. A page may display an image
    /// from another site, but not read it.
    pub async fn image(&self, url: &str) -> Result<Vec<u8>, String> {
        check_url("Image", url, 256, &["https://"])?;
        let failed = |_| "Could not load this image.".to_string();
        let mut answer = self.http.get(url).send().await.and_then(|r| r.error_for_status()).map_err(failed)?;
        let mut bytes = Vec::new();
        while let Some(chunk) = answer.chunk().await.map_err(failed)? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > MAX_IMAGE {
                return Err("This image is too large.".into());
            }
        }
        Ok(bytes)
    }

    pub async fn find(&self, name: &str) -> Result<Vec<Logo>, String> {
        let name = search_name(name);
        let spawn = |entity: Option<&'static str>| {
            let (finder, name) = (self.clone(), name.clone());
            tauri::async_runtime::spawn(async move {
                match entity {
                    Some(entity) => finder.app_store(&name, entity).await,
                    None => finder.flathub(&name).await,
                }
            })
        };
        // In order of preference: desktop icons come before phone icons.
        let searches = [spawn(Some("macSoftware")), spawn(None), spawn(Some("software"))];
        let mut found = Vec::new();
        let mut answered = false;
        for search in searches {
            if let Ok(Ok(logos)) = search.await {
                answered = true;
                found.extend(logos);
            }
        }
        if !found.iter().any(|l| score(&name, &l.name) == 3) {
            if let Ok(games) = self.discord().await {
                answered = true;
                found.extend(games.iter().filter(|g| score(&name, &g.name) > 0).cloned());
            }
        }
        if !answered {
            return Err("Could not look for a logo. Check your internet connection.".into());
        }
        Ok(rank(&name, found))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_names() {
        assert_eq!(score("Blender", "blender"), 3);
        assert_eq!(score("Spotify", "Spotify: Music and Podcasts"), 2);
        assert_eq!(score("Canva", "Canva - Design"), 2);
        assert_eq!(score("Blender", "Blender 3D: Image to 3D"), 1);
        assert_eq!(score("Xcode", "WhatsApp"), 0);
        assert_eq!(score("Code", "Codeshot"), 0);
        assert_eq!(score("...", "Anything"), 0);
    }

    #[test]
    fn known_executables_get_their_real_name() {
        assert_eq!(search_name("Code.exe"), "Visual Studio Code");
        assert_eq!(search_name(" Blender "), "Blender");
    }

    #[test]
    fn ranks_best_first_and_drops_the_rest() {
        let found = vec![
            logo("WhatsApp", "https://a.io/w.png", "App Store"),
            logo("Blender 3D", "https://a.io/3d.png", "App Store"),
            logo("Blender", "http://a.io/unsafe.png", "Flathub"),
            logo("Blender", "https://a.io/b.png", "Flathub"),
            logo("Blender", "https://a.io/b.png", "Flathub"),
        ];
        let ranked: Vec<_> = rank("Blender", found).into_iter().map(|l| (l.url, l.sure)).collect();
        assert_eq!(ranked, [("https://a.io/b.png".into(), true), ("https://a.io/3d.png".into(), false)]);
    }

    #[test]
    fn reads_each_source() {
        let store = json!({ "results": [{ "trackName": "A", "artworkUrl512": "https://a.io/512x512bb.jpg" }, {}] });
        assert_eq!(parse_app_store(&store), [logo("A", "https://a.io/512x512bb.png", "App Store")]);
        let flathub = json!({ "hits": [{ "name": "B", "icon": "https://b.io/b.png" }, { "name": "C", "icon": null }] });
        assert_eq!(parse_flathub(&flathub), [logo("B", "https://b.io/b.png", "Flathub")]);
        let discord = json!([{ "id": "1", "name": "D", "icon_hash": "h" }, { "id": "2", "name": "E", "icon_hash": null }]);
        let url = "https://cdn.discordapp.com/app-icons/1/h.png?size=256";
        assert_eq!(parse_discord(&discord), [logo("D", url, "Discord")]);
        assert!(parse_discord(&json!({ "error": true })).is_empty());
    }

    #[test]
    fn never_connects_without_https() {
        // Nothing may reach this server, even though it is there.
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        let sent = tauri::async_runtime::block_on(Finder::new().unwrap().http.get(url).send());
        assert!(sent.is_err());
        assert!(server.accept().is_err());
    }

    /// Uses the network: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn refuses_a_redirect_that_drops_https() {
        let finder = Finder::new().unwrap();
        let get = |url: &str| tauri::async_runtime::block_on(finder.image(url));
        let redirect = "https://httpbingo.org/redirect-to?url=";
        assert!(get(&format!("{redirect}https%3A%2F%2Fexample.com%2F")).is_ok());
        assert!(get(&format!("{redirect}http%3A%2F%2Fexample.com%2F")).is_err());
    }

    /// Uses the network: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn finds_real_logos() {
        let finder = Finder::new().unwrap();
        for name in ["Blender", "DaVinci Resolve", "Code.exe", "League of Legends", "Spotify", "Xcode", "Discord", "Steam"] {
            let logos = tauri::async_runtime::block_on(finder.find(name)).unwrap();
            println!("{name}: {:?}", logos.iter().map(|l| (&l.name, l.source, l.sure)).collect::<Vec<_>>());
        }
    }
}
