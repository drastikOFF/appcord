//! Background loop: compares the running processes with the config and keeps Discord in sync.

use crate::{
    config::{self, ActivityKind, Config, Entry},
    discord::{self, Link, Session},
    processes::{self, Proc, Scanner},
};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        mpsc::{Receiver, RecvTimeoutError},
        Arc, Mutex,
    },
    time::Duration,
};

const SCAN_EVERY: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", content = "message", rename_all = "camelCase")]
pub enum Status {
    Stopped,
    /// Running, but not displayed: disabled, paused, or no room left on the profile.
    Running,
    Connecting,
    Shown,
    Error(String),
}

pub type Statuses = HashMap<String, Status>;

struct Shown<'a> {
    entry: &'a Entry,
    proc: &'a Proc,
    kind: ActivityKind,
}

/// Which entries to display, given that Discord has room for `slots` of them.
///
/// The most recently opened apps win. Discord also displays a single Playing activity, so only
/// the app opened first keeps that type and the others become Watching.
fn select<'a>(config: &'a Config, procs: &'a [Proc], slots: usize) -> Vec<Shown<'a>> {
    if config.paused {
        return Vec::new();
    }
    let mut shown: Vec<_> = config
        .entries
        .iter()
        .filter(|e| e.enabled)
        .filter_map(|e| {
            Some(Shown { entry: e, proc: processes::find(Path::new(&e.target), procs)?, kind: e.kind })
        })
        .collect();
    shown.sort_by_key(|s| std::cmp::Reverse((s.proc.started, s.proc.pid)));
    shown.truncate(if config.single { slots.min(1) } else { slots });
    let playing = shown.iter_mut().rev().filter(|s| s.kind == ActivityKind::Playing);
    for extra in playing.skip(1) {
        extra.kind = ActivityKind::Watching;
    }
    shown
}

/// An app on display, and what was last sent for it.
struct Active {
    session: Session,
    client_id: String,
    sent: Option<(u32, Value)>,
}

pub fn run(config: Arc<Mutex<Config>>, wake: Receiver<()>, mut report: impl FnMut(&Statuses)) {
    let client_ids = config::client_ids();
    let mut scanner = match Scanner::new() {
        Ok(scanner) => scanner,
        Err(e) => return eprintln!("{e}"),
    };
    let mut sessions: HashMap<String, Active> = HashMap::new();
    let mut last = Statuses::new();
    loop {
        let snapshot = config.lock().unwrap().clone();
        let procs = scanner.scan();
        let chosen = select(&snapshot, &procs, client_ids.len());

        // Dropping a session clears its activity.
        sessions.retain(|id, _| chosen.iter().any(|s| s.entry.id == *id));
        for shown in &chosen {
            let id = &shown.entry.id;
            if !sessions.contains_key(id) {
                // An app keeps its application ID for as long as it is displayed.
                let free = client_ids.iter().find(|c| sessions.values().all(|a| a.client_id != **c));
                let Some(client_id) = free.cloned() else { continue };
                let session = Session::start(client_id.clone());
                sessions.insert(id.clone(), Active { session, client_id, sent: None });
            }
            let wanted = (shown.proc.pid, discord::activity(shown.entry, shown.kind, shown.proc.started));
            if let Some(active) = sessions.get_mut(id).filter(|a| a.sent.as_ref() != Some(&wanted)) {
                active.session.set(wanted.0, wanted.1.clone());
                active.sent = Some(wanted);
            }
        }

        let statuses: Statuses = snapshot
            .entries
            .iter()
            .map(|e| {
                let status = match sessions.get(&e.id).map(|a| a.session.link()) {
                    Some(Link::Connecting) => Status::Connecting,
                    Some(Link::Shown) => Status::Shown,
                    Some(Link::Failed(m)) => Status::Error(m),
                    None if processes::find(Path::new(&e.target), &procs).is_some() => Status::Running,
                    None => Status::Stopped,
                };
                (e.id.clone(), status)
            })
            .collect();
        let settling = statuses.values().any(|s| *s == Status::Connecting);
        if statuses != last {
            report(&statuses);
            last = statuses;
        }

        let wait = if settling { Duration::from_millis(300) } else { SCAN_EVERY };
        match wake.recv_timeout(wait) {
            Ok(()) => while wake.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Config, Vec<Proc>) {
        let entry = |id: &str, enabled| Entry {
            id: id.into(),
            enabled,
            target: format!("/gone/{id}"),
            ..Default::default()
        };
        let proc = |pid, id: &str, started| Proc { pid, exe: format!("/gone/{id}").into(), started };
        let config = Config {
            entries: vec![entry("a", true), entry("b", true), entry("off", false), entry("closed", true)],
            ..Default::default()
        };
        (config, vec![proc(1, "a", 10), proc(2, "b", 20), proc(3, "off", 30)])
    }

    fn ids(config: &Config, procs: &[Proc]) -> Vec<String> {
        select(config, procs, 3).iter().map(|s| s.entry.id.clone()).collect()
    }

    #[test]
    fn shows_every_enabled_running_app() {
        let (config, procs) = setup();
        assert_eq!(ids(&config, &procs), ["b", "a"]);
    }

    #[test]
    fn keeps_the_latest_apps_when_room_runs_out() {
        let (config, procs) = setup();
        let shown = select(&config, &procs, 1);
        assert_eq!(shown.iter().map(|s| s.entry.id.as_str()).collect::<Vec<_>>(), ["b"]);
        assert!(select(&config, &procs, 0).is_empty());
    }

    #[test]
    fn only_the_first_opened_app_is_playing() {
        let (mut config, procs) = setup();
        let kinds = |c: &Config| {
            let mut k: Vec<_> = select(c, &procs, 3).iter().map(|s| (s.entry.id.clone(), s.kind)).collect();
            k.sort_by(|a, b| a.0.cmp(&b.0));
            k.into_iter().map(|(_, kind)| kind).collect::<Vec<_>>()
        };
        assert_eq!(kinds(&config), [ActivityKind::Playing, ActivityKind::Watching]);
        config.entries[0].kind = ActivityKind::Listening;
        assert_eq!(kinds(&config), [ActivityKind::Listening, ActivityKind::Playing]);
    }

    #[test]
    fn single_mode_keeps_the_latest() {
        let (config, procs) = setup();
        assert_eq!(ids(&Config { single: true, ..config }, &procs), ["b"]);
    }

    #[test]
    fn paused_shows_nothing() {
        let (config, procs) = setup();
        assert!(ids(&Config { paused: true, ..config }, &procs).is_empty());
    }
}
