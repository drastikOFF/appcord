#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

use std::{
    collections::BTreeSet,
    io::{Error, ErrorKind},
    path::PathBuf,
};

pub const ABSENT: &str = "Discord is not running.";
const PREFIX: &str = "discord-ipc-";

/// Discord opens one socket for each connected account.
pub type Sockets = BTreeSet<PathBuf>;

fn make_absent_error(_error: Error) -> Error
{
    Error::new(ErrorKind::NotFound, ABSENT)
}
