use std::env;

const OVERRIDE: &str = "APPCORD_DISCORD_CLIENT_IDS";

/// Discord displays one activity per application ID.
/// These are public. Never add a client secret or a bot token here.
const DISCORD_CLIENT_IDS: [&str; 4] = [
    "1587582688561467494",
    "1587584217452380192",
    "1587584347567816726",
    "1587585356021371158",
];

fn split_ids(ids: &str) -> Vec<String>
{
    ids.split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(String::from)
        .collect()
}

pub fn get_client_ids() -> Vec<String>
{
    match env::var(OVERRIDE) {
        Ok(ids) => split_ids(&ids),
        Err(_) => DISCORD_CLIENT_IDS.map(String::from).to_vec(),
    }
}
