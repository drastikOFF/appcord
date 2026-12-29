/// Executables whose file name is not the name people know.
const KNOWN_NAMES: [(&str, &str); 11] = [
    ("code", "Visual Studio Code"),
    ("chrome", "Google Chrome"),
    ("msedge", "Microsoft Edge"),
    ("winword", "Microsoft Word"),
    ("excel", "Microsoft Excel"),
    ("powerpnt", "Microsoft PowerPoint"),
    ("photoshop", "Adobe Photoshop"),
    ("resolve", "DaVinci Resolve"),
    ("obs64", "OBS Studio"),
    ("obs", "OBS Studio"),
    ("blender launcher", "Blender"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Match {
    None,
    Longer,
    WithTagline,
    Exact,
}

/// Lowercase words, without punctuation or an `.exe` ending.
fn simplify(name: &str) -> String
{
    let lower = name.to_lowercase();
    let base = lower.strip_suffix(".exe").unwrap_or(&lower);

    base.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn get_search_name(name: &str) -> String
{
    let simple = simplify(name);
    let known = KNOWN_NAMES.iter().find(|(file, _)| *file == simple);

    known.map_or(name.trim(), |(_, title)| title).to_string()
}

/// Leaves out what follows the name, as in "Spotify: Music and Podcasts".
fn remove_tagline(name: &str) -> &str
{
    let title = name.split([':', '|']).next().unwrap_or(name);

    title.split(" - ").next().unwrap_or(title)
}

fn has_words(name: &str, words: &str) -> bool
{
    format!(" {name} ").contains(&format!(" {words} "))
}

pub fn match_names(wanted: &str, found: &str) -> Match
{
    let words = simplify(wanted);
    let name = simplify(found);

    if words.is_empty() || !has_words(&name, &words) {
        return Match::None;
    }
    if words == name {
        return Match::Exact;
    }
    if words == simplify(remove_tagline(found)) {
        return Match::WithTagline;
    }
    Match::Longer
}
