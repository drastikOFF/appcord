mod display;
mod selection;
mod status;
#[cfg(test)]
mod tests;

pub use status::Statuses;

use crate::{
    config::{get_client_ids, Config},
    discord::list_sockets,
    processes::Scanner,
};
use display::Display;
use selection::select_entries;
use status::Status;
use std::{
    sync::{
        mpsc::{Receiver, RecvTimeoutError},
        Arc, Mutex,
    },
    time::Duration,
};

const SCAN_EVERY: Duration = Duration::from_secs(3);
const SETTLE_EVERY: Duration = Duration::from_millis(300);

/// Returns false once nobody can wake the engine anymore.
fn wait_next(wake: &Receiver<()>, statuses: &Statuses) -> bool
{
    let is_settling = statuses.values().any(|s| *s == Status::Connecting);
    let wait = if is_settling { SETTLE_EVERY } else { SCAN_EVERY };
    let result = wake.recv_timeout(wait);

    wake.try_iter().for_each(drop);
    result != Err(RecvTimeoutError::Disconnected)
}

/// Compares the running processes with the config, and updates Discord.
pub fn run(
    config: Arc<Mutex<Config>>,
    wake: Receiver<()>,
    mut report: impl FnMut(&Statuses),
)
{
    let mut scanner = match Scanner::new() {
        Ok(scanner) => scanner,
        Err(e) => return eprintln!("{e}"),
    };
    let mut display = Display::new(get_client_ids());
    let mut last = Statuses::new();
    let mut is_awake = true;

    while is_awake {
        let config = config.lock().unwrap().clone();
        let procs = scanner.scan();
        let shown = select_entries(&config, &procs, display.count_slots());
        display.update(&shown, &list_sockets());
        let statuses = display.read_statuses(&config, &procs);
        if statuses != last {
            report(&statuses);
        }
        last = statuses;
        is_awake = wait_next(&wake, &last);
    }
}
