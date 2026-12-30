use super::{selection::Shown, status::Status, Statuses};
use crate::{
    config::{Config, Entry},
    discord::{build_activity, Broadcast, Sockets},
    processes::{find_process, Proc},
};
use std::collections::HashMap;

/// The apps on the profile. Each one keeps its application ID while shown.
pub struct Display {
    client_ids: Vec<String>,
    broadcasts: HashMap<String, Broadcast>,
}

impl Display {
    pub fn new(client_ids: Vec<String>) -> Self
    {
        Self { client_ids, broadcasts: HashMap::new() }
    }

    pub fn count_slots(&self) -> usize
    {
        self.client_ids.len()
    }

    fn find_free_id(&self) -> Option<String>
    {
        let is_free =
            |id: &&String| self.broadcasts.values().all(|b| !b.has_id(id));

        self.client_ids.iter().find(is_free).cloned()
    }

    fn find_or_create(&mut self, id: &str) -> Option<&mut Broadcast>
    {
        if !self.broadcasts.contains_key(id) {
            let broadcast = Broadcast::new(self.find_free_id()?);
            self.broadcasts.insert(id.to_string(), broadcast);
        }
        self.broadcasts.get_mut(id)
    }

    pub fn update(&mut self, shown: &[Shown], sockets: &Sockets)
    {
        self.broadcasts.retain(|id, _| shown.iter().any(|s| s.entry.id == *id));
        for Shown { entry, proc, kind } in shown {
            let activity = build_activity(entry, *kind, proc.started);
            if let Some(broadcast) = self.find_or_create(&entry.id) {
                broadcast.send((proc.pid, activity), sockets);
            }
        }
    }

    fn read_status(&self, entry: &Entry, procs: &[Proc]) -> Status
    {
        if let Some(broadcast) = self.broadcasts.get(&entry.id) {
            return broadcast.get_link().into();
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
