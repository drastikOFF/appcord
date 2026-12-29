use crate::{
    config::{ActivityKind, Config, Entry},
    processes::{find_process, Proc},
};
use std::cmp::Reverse;

pub struct Shown<'a> {
    pub entry: &'a Entry,
    pub proc: &'a Proc,
    pub kind: ActivityKind,
}

fn match_entry<'a>(entry: &'a Entry, procs: &'a [Proc]) -> Option<Shown<'a>>
{
    let proc = find_process(&entry.target, procs)?;

    Some(Shown { entry, proc, kind: entry.kind })
}

/// Discord displays a single Playing activity. The app opened first keeps it.
fn limit_playing(shown: &mut [Shown])
{
    shown
        .iter_mut()
        .rev()
        .filter(|s| s.kind == ActivityKind::Playing)
        .skip(1)
        .for_each(|s| s.kind = ActivityKind::Watching);
}

/// The most recently opened apps win.
pub fn select_entries<'a>(
    config: &'a Config,
    procs: &'a [Proc],
    slots: usize,
) -> Vec<Shown<'a>>
{
    let slots = if config.single { slots.min(1) } else { slots };
    let mut shown: Vec<_> = config
        .entries
        .iter()
        .filter(|e| e.enabled && !config.paused)
        .filter_map(|e| match_entry(e, procs))
        .collect();

    shown.sort_by_key(|s| Reverse((s.proc.started, s.proc.pid)));
    shown.truncate(slots);
    limit_playing(&mut shown);
    shown
}
