use std::path::Path;

const LINUX_SYSTEM: [&str; 4] =
    ["/usr/lib/systemd", "/usr/libexec", "/usr/sbin", "/sbin"];

fn is_bundle(path: &Path) -> bool
{
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))
}

/// The outermost `.app` bundle whose main executable folder holds `exe`.
pub fn find_bundle(exe: &Path) -> Option<&Path>
{
    let bundle = exe.ancestors().filter(|a| is_bundle(a)).last()?;
    let inside = exe.strip_prefix(bundle).ok()?;

    inside.starts_with("Contents/MacOS").then_some(bundle)
}

pub fn is_same_path(a: &Path, b: &Path) -> bool
{
    if cfg!(windows) {
        a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
    } else {
        a == b
    }
}

/// What the user knows as the app: its bundle on macOS, or its executable.
pub fn get_target(exe: &Path) -> &Path
{
    if cfg!(target_os = "macos") {
        find_bundle(exe).unwrap_or(exe)
    } else {
        exe
    }
}

fn is_in_windows_folder(exe: &Path) -> bool
{
    let folder =
        std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let exe = exe.to_string_lossy().to_lowercase();

    exe.starts_with(&folder.to_lowercase())
}

pub fn is_system(exe: &Path) -> bool
{
    if cfg!(windows) {
        return is_in_windows_folder(exe);
    }
    if cfg!(target_os = "macos") {
        let is_app = exe.starts_with("/System/Applications");
        return exe.starts_with("/usr/libexec")
            || (exe.starts_with("/System") && !is_app);
    }
    LINUX_SYSTEM.iter().any(|folder| exe.starts_with(folder))
}
