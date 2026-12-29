use super::selection::select_entries;
use crate::{
    config::{ActivityKind, Config, Entry},
    processes::Proc,
};

const SLOTS: usize = 4;

fn make_entry(id: &str, enabled: bool) -> Entry
{
    let target = format!("/gone/{id}");

    Entry { id: id.into(), enabled, target, ..Default::default() }
}

fn make_config() -> Config
{
    let entries = vec![
        make_entry("a", true),
        make_entry("b", true),
        make_entry("off", false),
        make_entry("closed", true),
    ];

    Config { entries, ..Default::default() }
}

fn make_procs() -> Vec<Proc>
{
    let opened = [("a", 10), ("b", 20), ("off", 30)];
    let make = |(id, started)| Proc {
        pid: started as u32,
        exe: format!("/gone/{id}").into(),
        started,
    };

    opened.map(make).to_vec()
}

fn select_ids(config: &Config, slots: usize) -> Vec<String>
{
    let procs = make_procs();
    let shown = select_entries(config, &procs, slots);

    shown.iter().map(|s| s.entry.id.clone()).collect()
}

fn select_kinds(config: &Config) -> Vec<ActivityKind>
{
    let procs = make_procs();
    let shown = select_entries(config, &procs, SLOTS);

    shown.iter().map(|s| s.kind).collect()
}

#[test]
fn shows_every_enabled_running_app()
{
    assert_eq!(select_ids(&make_config(), SLOTS), ["b", "a"]);
}

#[test]
fn keeps_the_latest_apps_when_room_runs_out()
{
    assert_eq!(select_ids(&make_config(), 1), ["b"]);
    assert!(select_ids(&make_config(), 0).is_empty());
}

#[test]
fn only_the_first_opened_app_is_playing()
{
    use ActivityKind::{Listening, Playing, Watching};
    let mut config = make_config();

    assert_eq!(select_kinds(&config), [Watching, Playing]);
    config.entries[0].kind = Listening;
    assert_eq!(select_kinds(&config), [Playing, Listening]);
}

#[test]
fn single_mode_keeps_the_latest()
{
    let config = Config { single: true, ..make_config() };

    assert_eq!(select_ids(&config, SLOTS), ["b"]);
}

#[test]
fn paused_shows_nothing()
{
    let config = Config { paused: true, ..make_config() };

    assert!(select_ids(&config, SLOTS).is_empty());
}
