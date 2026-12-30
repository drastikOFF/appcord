mod creation;
mod events;

pub use events::{handle_event, handle_run_event};

use crate::dock::set_in_dock;
use creation::{bring_to_front, create};
use std::{
    sync::{Mutex, MutexGuard},
    thread,
};
use tauri::{AppHandle, Manager, PhysicalSize, WebviewWindow};

const MAIN_WINDOW: &str = "main";

/// The size is the one of the last window. A window is quiet when it opened by
/// itself, and the user did not ask for it since.
#[derive(Default)]
pub struct WindowState {
    size: Option<PhysicalSize<u32>>,
    is_open: bool,
    is_quiet: bool,
}

pub type SharedState = Mutex<WindowState>;

fn lock_state(app: &AppHandle) -> MutexGuard<'_, WindowState>
{
    app.state::<SharedState>().inner().lock().unwrap()
}

fn get_window(app: &AppHandle) -> Option<WebviewWindow>
{
    app.get_webview_window(MAIN_WINDOW)
}

/// Also true while the window is being created.
pub fn is_open(app: &AppHandle) -> bool
{
    lock_state(app).is_open
}

/// Returns false if there is already a window.
fn start_opening(app: &AppHandle, is_quiet: bool) -> bool
{
    let mut state = lock_state(app);
    let can_open = !state.is_open;

    state.is_open = true;
    state.is_quiet = is_quiet && (can_open || state.is_quiet);
    can_open
}

/// The page takes a lot of memory, so it only exists while the window is open.
/// Windows would freeze if it was created on the main thread.
fn open(app: &AppHandle, is_quiet: bool)
{
    let app = app.clone();

    if !start_opening(&app, is_quiet) {
        return;
    }
    set_in_dock(&app, true);
    thread::spawn(move || {
        if let Err(e) = create(&app, is_quiet) {
            lock_state(&app).is_open = false;
            eprintln!("Could not open the window: {e}");
        }
    });
}

pub fn show(app: &AppHandle)
{
    if let Some(window) = get_window(app) {
        lock_state(app).is_quiet = false;
        set_in_dock(app, true);
        return bring_to_front(&window);
    }
    open(app, false);
}

/// Leaves the user in the app that they are using.
pub fn show_quietly(app: &AppHandle)
{
    open(app, true);
}

pub fn close_if_quiet(app: &AppHandle)
{
    if lock_state(app).is_quiet {
        let _ = get_window(app).map(|window| window.close());
    }
}
