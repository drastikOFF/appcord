use super::{check, schedule::Schedule, Offer};
use crate::window;
use chrono::{Local, NaiveDateTime};
use std::{thread, time::Duration};
use tauri::{async_runtime::block_on, AppHandle, Emitter};

/// Short, because a long pause would not count the time spent asleep.
const TICK: Duration = Duration::from_secs(30);

fn get_time() -> NaiveDateTime
{
    Local::now().naive_local()
}

fn announce(app: &AppHandle, offer: Offer)
{
    if window::is_open(app) {
        let _ = app.emit("update", offer);
    } else {
        window::show_quietly(app);
    }
}

/// Tells whether an answer came, with or without an update.
fn run_check(app: &AppHandle) -> bool
{
    match block_on(check(app)) {
        Ok(Some(offer)) => announce(app, offer),
        Ok(None) => {}
        Err(e) => {
            eprintln!("Could not check for updates: {e}");
            return false;
        }
    }
    true
}

pub fn watch(app: AppHandle)
{
    let mut schedule = Schedule::new(get_time());

    loop {
        if schedule.is_due(get_time()) {
            let has_worked = run_check(&app);
            schedule.plan_next(get_time(), has_worked);
        }
        thread::sleep(TICK);
    }
}
