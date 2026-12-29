use super::{find_process, paths::find_bundle, Proc, Scanner};
use std::{
    env,
    path::{Path, PathBuf},
    process,
};

fn make_proc(pid: u32, exe: impl Into<PathBuf>, started: u64) -> Proc
{
    Proc { pid, exe: exe.into(), started }
}

#[test]
fn helpers_belong_to_no_bundle()
{
    let app = Path::new("/Applications/A.app");
    let helper = app.join("Contents/Frameworks/B.app/Contents/MacOS/B");

    assert_eq!(find_bundle(&app.join("Contents/MacOS/A")), Some(app));
    assert_eq!(find_bundle(&helper), None);
    assert_eq!(find_bundle(Path::new("/usr/bin/vim")), None);
}

#[test]
fn picks_the_oldest_process()
{
    let procs = [
        make_proc(9, "/opt/none/editor", 50),
        make_proc(4, "/opt/none/editor", 20),
        make_proc(1, "/opt/none/other", 1),
    ];

    assert_eq!(find_process("/opt/none/editor", &procs), Some(&procs[1]));
    assert_eq!(find_process("/opt/none/absent", &procs), None);
}

#[test]
fn matches_by_name_only_when_the_saved_path_is_gone()
{
    let own = env::current_exe().unwrap();
    let name = own.file_name().unwrap().to_str().unwrap();
    let procs = [make_proc(1, Path::new("/elsewhere").join(name), 1)];

    assert_eq!(find_process(own.to_str().unwrap(), &procs), None);
    assert!(find_process(&format!("/gone/{name}"), &procs).is_some());
}

#[test]
fn scan_sees_this_process()
{
    let procs = Scanner::new().unwrap().scan();
    let own = procs.iter().find(|p| p.pid == process::id()).unwrap();

    assert!(own.started > 0);
}

#[cfg(target_os = "macos")]
#[test]
fn finds_a_bundle_from_its_executable()
{
    let procs = [make_proc(3, "/Gone/A.app/Contents/MacOS/A", 5)];
    let apps = super::list_apps(&procs);

    assert_eq!(find_process("/Gone/A.app", &procs), Some(&procs[0]));
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].name, "A");
    assert_eq!(apps[0].target, "/Gone/A.app");
}
