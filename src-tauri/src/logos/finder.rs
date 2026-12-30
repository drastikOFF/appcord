use super::{
    names::{get_search_name, match_names, Match},
    ranking::rank_logos,
    sources::{parse_store, Game, Store},
    Logo,
};
use reqwest::{Client, Error, RequestBuilder};
use serde::de::DeserializeOwned;
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::async_runtime;

const APP_STORE: &str = "https://itunes.apple.com/search";
const FLATHUB: &str = "https://flathub.org/api/v2/search";
const GAMES: &str = "https://discord.com/api/v10/applications/detectable";
const OFFLINE: &str =
    "Could not look for a logo. Check your internet connection.";
const TIMEOUT: Duration = Duration::from_secs(12);

/// Desktop icons are preferred to phone icons.
const STORES: [Store; 3] = [Store::MacApps, Store::Flathub, Store::PhoneApps];

type Found = Result<Vec<Logo>, Error>;

/// The list of games of Discord is only loaded when it is needed.
#[derive(Clone)]
pub struct Finder {
    pub http: Client,
    games: Arc<Mutex<Option<Arc<Vec<Game>>>>>,
}

impl Finder {
    /// HTTPS is also required from redirects. The provider is the one of the
    /// updater plugin, and setting it only fails if it is already set.
    #[allow(deprecated)]
    pub fn new() -> Result<Self, Error>
    {
        let provider = rustls::crypto::ring::default_provider();
        let _ = provider.install_default();
        let http = Client::builder()
            .https_only(true)
            .timeout(TIMEOUT)
            .user_agent("AppCord")
            .build()?;

        Ok(Self { http, games: Arc::default() })
    }

    async fn load_json<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, Error>
    {
        request.send().await?.error_for_status()?.json().await
    }

    fn make_request(&self, store: Store, name: &str) -> RequestBuilder
    {
        let entity = match store {
            Store::MacApps => "macSoftware",
            Store::PhoneApps => "software",
            Store::Flathub => {
                let query = json!({ "query": name, "filters": [] });
                return self.http.post(FLATHUB).json(&query);
            }
        };
        let query = [("term", name), ("entity", entity), ("limit", "8")];

        self.http.get(APP_STORE).query(&query)
    }

    async fn search_store(self, store: Store, name: String) -> Found
    {
        let request = self.make_request(store, &name);

        Ok(parse_store(store, &self.load_json(request).await?))
    }

    async fn search_stores(&self, name: &str) -> Vec<Found>
    {
        let tasks = STORES.map(|store| {
            let search = self.clone().search_store(store, name.to_string());
            async_runtime::spawn(search)
        });
        let mut answers = Vec::new();

        for task in tasks {
            answers.extend(task.await);
        }
        answers
    }

    async fn load_games(&self) -> Result<Arc<Vec<Game>>, Error>
    {
        if let Some(games) = self.games.lock().unwrap().clone() {
            return Ok(games);
        }
        let mut games: Vec<Game> =
            self.load_json(self.http.get(GAMES)).await?;
        games.retain(Game::has_icon);
        games.shrink_to_fit();
        let games = Arc::new(games);
        *self.games.lock().unwrap() = Some(games.clone());
        Ok(games)
    }

    async fn search_games(&self, name: &str) -> Found
    {
        let games = self.load_games().await?;
        let is_match =
            |game: &&Game| match_names(name, &game.name) != Match::None;

        Ok(games
            .iter()
            .filter(is_match)
            .filter_map(Game::make_logo)
            .collect())
    }

    pub async fn find(&self, name: &str) -> Result<Vec<Logo>, String>
    {
        let name = get_search_name(name);
        let is_exact =
            |logo: &Logo| match_names(&name, &logo.name) == Match::Exact;
        let mut answers = self.search_stores(&name).await;

        if !answers.iter().flatten().flatten().any(is_exact) {
            answers.push(self.search_games(&name).await);
        }
        if answers.iter().all(Result::is_err) {
            return Err(OFFLINE.into());
        }
        let found = answers.into_iter().flatten().flatten().collect();
        Ok(rank_logos(&name, found))
    }
}
