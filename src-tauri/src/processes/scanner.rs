use std::path::PathBuf;
use sysinfo::{
    Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind,
};

/// `started` is a Unix time in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub exe: PathBuf,
    pub started: u64,
}

pub struct Scanner(System);

fn read_process(process: &Process) -> Option<Proc>
{
    Some(Proc {
        pid: process.pid().as_u32(),
        exe: process.exe()?.to_path_buf(),
        started: process.start_time(),
    })
}

impl Scanner {
    pub fn new() -> Result<Self, String>
    {
        System::new()
            .map(Self)
            .map_err(|e| format!("Could not list the running apps: {e:?}"))
    }

    pub fn scan(&mut self) -> Vec<Proc>
    {
        let details = ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .without_tasks();

        self.0.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            details,
        );
        self.0.processes().values().filter_map(read_process).collect()
    }
}
