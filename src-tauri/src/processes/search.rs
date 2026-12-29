use super::{
    paths::{get_target, is_same_path},
    Proc,
};
use std::path::Path;

fn has_same_name(a: &Path, b: &Path) -> bool
{
    match (a.file_name(), b.file_name()) {
        (Some(a), Some(b)) => is_same_path(Path::new(a), Path::new(b)),
        _ => false,
    }
}

/// The oldest process of an app.
///
/// Some apps move on every update or launch. When the saved path is gone, an
/// executable with the same file name is accepted.
pub fn find_process<'a>(target: &str, procs: &'a [Proc]) -> Option<&'a Proc>
{
    let target = Path::new(target);
    let is_gone = !target.exists();
    let is_match = |path: &Path| {
        is_same_path(path, target) || (is_gone && has_same_name(path, target))
    };

    procs
        .iter()
        .filter(|p| is_match(get_target(&p.exe)))
        .min_by_key(|p| (p.started, p.pid))
}
