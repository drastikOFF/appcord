use super::{make_absent_error, Sockets, PREFIX};
use std::{
    env,
    io::Result,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};

const MAX_SOCKETS: usize = 10;
const BASES: [&str; 4] = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"];

/// Discord delays by 30 seconds an app that connects too often.
const TIMEOUT: Duration = Duration::from_secs(90);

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

/// Resolves the links, so that no socket is counted twice.
pub fn list_folder(folder: PathBuf) -> impl Iterator<Item = PathBuf>
{
    (0..MAX_SOCKETS)
        .map(move |i| folder.join(format!("{PREFIX}{i}")))
        .filter_map(|path| path.canonicalize().ok())
}

pub fn list_sockets() -> Sockets
{
    list_folders().flat_map(list_folder).collect()
}

pub fn open_socket(path: &Path) -> Result<UnixStream>
{
    let stream = UnixStream::connect(path).map_err(make_absent_error)?;

    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    Ok(stream)
}
