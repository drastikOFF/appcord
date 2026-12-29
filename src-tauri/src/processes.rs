//! Finding running applications and matching them with the user's entries.

use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub exe: PathBuf,
    /// Unix time in seconds.
    pub started: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunningApp {
    pub name: String,
    pub target: String,
}

pub struct Scanner(System);

impl Scanner {
    pub fn new() -> Result<Self, String> {
        System::new().map(Self).map_err(|e| format!("Could not list the running apps: {e:?}"))
    }

    pub fn scan(&mut self) -> Vec<Proc> {
        self.0.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet).without_tasks(),
        );
        self.0
            .processes()
            .values()
            .filter_map(|p| {
                Some(Proc { pid: p.pid().as_u32(), exe: p.exe()?.to_path_buf(), started: p.start_time() })
            })
            .collect()
    }
}

/// The outermost `.app` bundle whose main executable folder holds `exe`.
fn bundle_of(exe: &Path) -> Option<&Path> {
    let bundle = exe
        .ancestors()
        .filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))
        .last()?;
    exe.strip_prefix(bundle).ok()?.starts_with("Contents/MacOS").then_some(bundle)
}

fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
    } else {
        a == b
    }
}

fn identity(exe: &Path) -> &Path {
    if cfg!(target_os = "macos") {
        bundle_of(exe).unwrap_or(exe)
    } else {
        exe
    }
}

/// The oldest process of `target`.
///
/// Some apps move on every update (`app-1.0.9/App.exe`) or every launch (AppImages), so when the
/// saved path no longer exists, an executable with the same file name is accepted.
pub fn find<'a>(target: &Path, procs: &'a [Proc]) -> Option<&'a Proc> {
    let by_name = !target.exists();
    procs
        .iter()
        .filter(|p| {
            let id = identity(&p.exe);
            same_path(id, target)
                || (by_name
                    && matches!((id.file_name(), target.file_name()),
                        (Some(a), Some(b)) if same_path(Path::new(a), Path::new(b))))
        })
        .min_by_key(|p| (p.started, p.pid))
}

fn is_system(exe: &Path) -> bool {
    if cfg!(target_os = "macos") {
        (exe.starts_with("/System") && !exe.starts_with("/System/Applications"))
            || exe.starts_with("/usr/libexec")
    } else if cfg!(windows) {
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        exe.to_string_lossy().to_lowercase().starts_with(&windows.to_lowercase())
    } else {
        ["/usr/lib/systemd", "/usr/libexec", "/usr/sbin", "/sbin"].iter().any(|p| exe.starts_with(p))
    }
}

pub fn display_name(target: &Path) -> String {
    let stem = if cfg!(target_os = "linux") { target.file_name() } else { target.file_stem() };
    stem.unwrap_or_default().to_string_lossy().into_owned()
}

/// Applications worth offering in the picker, without duplicates, sorted by name.
pub fn list(procs: &[Proc]) -> Vec<RunningApp> {
    let own = std::env::current_exe().unwrap_or_default();
    let mut found = BTreeMap::new();
    for p in procs {
        // On macOS, anything outside a bundle is a daemon or a command line tool.
        if p.exe == own || is_system(&p.exe) || (cfg!(target_os = "macos") && bundle_of(&p.exe).is_none()) {
            continue;
        }
        let target = identity(&p.exe);
        let name = display_name(target);
        if !name.is_empty() {
            found.insert(
                (name.to_lowercase(), target.to_path_buf()),
                RunningApp { name, target: target.to_string_lossy().into_owned() },
            );
        }
    }
    found.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, exe: &str, started: u64) -> Proc {
        Proc { pid, exe: exe.into(), started }
    }

    #[test]
    fn helpers_belong_to_no_bundle() {
        assert_eq!(
            bundle_of(Path::new("/Applications/A.app/Contents/MacOS/A")),
            Some(Path::new("/Applications/A.app"))
        );
        let helper = "/Applications/A.app/Contents/Frameworks/A Helper.app/Contents/MacOS/A Helper";
        assert_eq!(bundle_of(Path::new(helper)), None);
        assert_eq!(bundle_of(Path::new("/usr/bin/vim")), None);
    }

    #[test]
    fn picks_the_oldest_process() {
        let procs = [p(9, "/opt/none/editor", 50), p(4, "/opt/none/editor", 20), p(1, "/opt/none/other", 1)];
        assert_eq!(find(Path::new("/opt/none/editor"), &procs).unwrap().pid, 4);
        assert!(find(Path::new("/opt/none/absent"), &procs).is_none());
    }

    #[test]
    fn matches_by_name_only_when_the_saved_path_is_gone() {
        let own = std::env::current_exe().unwrap();
        let namesake = Path::new("/elsewhere").join(own.file_name().unwrap());
        let procs = [Proc { pid: 1, exe: namesake, started: 1 }];
        assert!(find(&own, &procs).is_none());
        assert!(find(&Path::new("/gone").join(own.file_name().unwrap()), &procs).is_some());
    }

    #[test]
    fn scan_sees_this_process() {
        let me = std::process::id();
        let procs = Scanner::new().unwrap().scan();
        let found = procs.iter().find(|p| p.pid == me).expect("own process");
        assert!(found.started > 0);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn finds_a_bundle_from_its_executable() {
        let procs = [p(3, "/Gone/A.app/Contents/MacOS/A", 5)];
        assert_eq!(find(Path::new("/Gone/A.app"), &procs).unwrap().pid, 3);
        assert_eq!(list(&procs), [RunningApp { name: "A".into(), target: "/Gone/A.app".into() }]);
    }
}
