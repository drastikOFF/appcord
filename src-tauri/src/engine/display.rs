use super::{selection::Shown, status::Status, Statuses};
use crate::{
    config::{Config, Entry},
    discord::{build_activity, Request, Session},
    processes::{find_process, Proc},
};
use std::collections::HashMap;

struct Active {
    session: Session,
    client_id: String,
    sent: Option<Request>,
}

/// The apps on the profile. Each one keeps its application ID while shown.
pub struct Display {
    client_ids: Vec<String>,
    actives: HashMap<String, Active>,
}

impl Active {
    fn start(client_id: String) -> Self
    {
        let session = Session::start(client_id.clone());

        Self { session, client_id, sent: None }
    }

    fn show(&mut self, request: Request)
    {
        if self.sent.as_ref() != Some(&request) {
            self.session.send(request.clone());
            self.sent = Some(request);
        }
    }
}

impl Display {
    pub fn new(client_ids: Vec<String>) -> Self
    {
        Self { client_ids, actives: HashMap::new() }
    }

    pub fn count_slots(&self) -> usize
    {
        self.client_ids.len()
    }

    fn find_free_id(&self) -> Option<String>
    {
        let is_free =
            |id: &&String| self.actives.values().all(|a| a.client_id != **id);

        self.client_ids.iter().find(is_free).cloned()
    }

    fn find_or_start(&mut self, id: &str) -> Option<&mut Active>
    {
        if !self.actives.contains_key(id) {
            let active = Active::start(self.find_free_id()?);
            self.actives.insert(id.to_string(), active);
        }
        self.actives.get_mut(id)
    }

    pub fn update(&mut self, shown: &[Shown])
    {
        self.actives.retain(|id, _| shown.iter().any(|s| s.entry.id == *id));
        for Shown { entry, proc, kind } in shown {
            let activity = build_activity(entry, *kind, proc.started);
            if let Some(active) = self.find_or_start(&entry.id) {
                active.show((proc.pid, activity));
            }
        }
    }

    fn read_status(&self, entry: &Entry, procs: &[Proc]) -> Status
    {
        if let Some(active) = self.actives.get(&entry.id) {
            return active.session.get_link().into();
        }
        match find_process(&entry.target, procs) {
            Some(_) => Status::Running,
            None => Status::Stopped,
        }
    }

    pub fn read_statuses(&self, config: &Config, procs: &[Proc]) -> Statuses
    {
        config
            .entries
            .iter()
            .map(|e| (e.id.clone(), self.read_status(e, procs)))
            .collect()
    }
}
