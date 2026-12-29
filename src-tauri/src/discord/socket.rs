use std::io::{Error, ErrorKind, Result};

const MAX_SOCKETS: usize = 10;

fn make_absent_error() -> Error
{
    Error::new(ErrorKind::NotFound, "Discord is not running.")
}

#[cfg(unix)]
mod system {
    use super::{make_absent_error, Result, MAX_SOCKETS};
    use std::{
        env, os::unix::net::UnixStream, path::PathBuf, time::Duration,
    };

    const TIMEOUT: Duration = Duration::from_secs(10);
    const BASES: [&str; 4] = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"];

    /// Flatpak and Snap builds of Discord put their socket in a subfolder.
    const FOLDERS: [&str; 5] = [
        "",
        "app/com.discordapp.Discord",
        "app/com.discordapp.DiscordCanary",
        "app/dev.vencord.Vesktop",
        "snap.discord",
    ];

    fn list_folders() -> impl Iterator<Item = PathBuf>
    {
        BASES
            .iter()
            .filter_map(env::var_os)
            .map(PathBuf::from)
            .chain([PathBuf::from("/tmp")])
            .flat_map(|base| FOLDERS.map(|folder| base.join(folder)))
    }

    fn connect(folder: PathBuf) -> Option<UnixStream>
    {
        (0..MAX_SOCKETS)
            .map(|i| folder.join(format!("discord-ipc-{i}")))
            .find_map(|path| UnixStream::connect(path).ok())
    }

    pub fn open_socket() -> Result<UnixStream>
    {
        let stream = list_folders()
            .find_map(connect)
            .ok_or_else(make_absent_error)?;

        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        Ok(stream)
    }
}

#[cfg(windows)]
mod system {
    use super::{make_absent_error, Result, MAX_SOCKETS};
    use std::fs::{File, OpenOptions};

    pub fn open_socket() -> Result<File>
    {
        let mut options = OpenOptions::new();

        options.read(true).write(true);
        (0..MAX_SOCKETS)
            .map(|i| format!(r"\\.\pipe\discord-ipc-{i}"))
            .find_map(|pipe| options.open(pipe).ok())
            .ok_or_else(make_absent_error)
    }
}

pub use system::open_socket;
