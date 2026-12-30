use super::{make_absent_error, Sockets, PREFIX};
use std::{
    fs::{read_dir, File, OpenOptions},
    io::Result,
    path::Path,
};

const PIPES: &str = r"\\.\pipe\";

/// Opening a pipe to see if it exists would keep it busy.
pub fn list_pipes(prefix: &str) -> Sockets
{
    read_dir(PIPES)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|p| p.file_name().to_string_lossy().starts_with(prefix))
        .map(|pipe| pipe.path())
        .collect()
}

pub fn list_sockets() -> Sockets
{
    list_pipes(PREFIX)
}

pub fn open_socket(path: &Path) -> Result<File>
{
    let mut options = OpenOptions::new();

    options.read(true).write(true);
    options.open(path).map_err(make_absent_error)
}
