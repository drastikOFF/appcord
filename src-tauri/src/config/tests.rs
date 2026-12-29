use super::{entry::Button, Config, Entry};
use std::{env, fs, process};

fn make_entry() -> Entry
{
    Entry {
        id: "1".into(),
        target: "/bin/x".into(),
        name: "Editor".into(),
        ..Default::default()
    }
}

fn make_buttons(label: &str, url: &str, count: usize) -> Vec<Button>
{
    vec![Button { label: label.into(), url: url.into() }; count]
}

fn assert_refused(entry: Entry)
{
    assert!(entry.validate().is_err(), "{entry:?}");
}

#[test]
fn accepts_a_minimal_entry()
{
    assert_eq!(make_entry().validate(), Ok(()));
}

#[test]
fn refuses_bad_texts()
{
    assert_refused(Entry { name: "A".into(), ..make_entry() });
    assert_refused(Entry { details: "x".repeat(129), ..make_entry() });
}

#[test]
fn refuses_bad_images()
{
    for url in ["http://example.com/a.png", "https://"] {
        assert_refused(Entry { image_url: url.into(), ..make_entry() });
    }
}

#[test]
fn refuses_bad_buttons()
{
    let bad = [
        make_buttons("Site", "javascript:x", 1),
        make_buttons("", "https://a.io", 1),
        make_buttons("Site", "https://a.io", 3),
    ];

    for buttons in bad {
        assert_refused(Entry { buttons, ..make_entry() });
    }
}

#[test]
fn normalize_drops_blank_buttons()
{
    let mut entry = Entry {
        name: "  Editor ".into(),
        buttons: vec![Button::default(); 2],
        ..make_entry()
    };

    entry.normalize();
    assert_eq!(entry.name, "Editor");
    assert!(entry.buttons.is_empty());
}

#[test]
fn putting_an_entry_twice_replaces_it()
{
    let mut config = Config::default();

    config.put_entry(make_entry());
    config.put_entry(Entry { name: "Other".into(), ..make_entry() });
    assert_eq!(config.entries.len(), 1);
    assert_eq!(config.entries[0].name, "Other");
}

#[test]
fn survives_a_round_trip()
{
    let name = format!("appcord-config-{}", process::id());
    let dir = env::temp_dir().join(name);
    let path = dir.join("config.json");
    let entries = vec![make_entry()];
    let config = Config { entries, paused: true, single: false };

    assert_eq!(Config::load(&path).unwrap(), Config::default());
    config.save(&path).unwrap();
    config.save(&path).unwrap();
    assert_eq!(Config::load(&path).unwrap(), config);
    fs::remove_dir_all(dir).unwrap();
}
