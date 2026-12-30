use super::{
    session::{Link, Request, Session},
    socket::{Sockets, ABSENT},
};
use std::{collections::HashMap, path::PathBuf};

/// One activity on every connected account. Dropping it removes them all.
pub struct Broadcast {
    client_id: String,
    request: Option<Request>,
    sessions: HashMap<PathBuf, Session>,
}

impl Broadcast {
    pub fn new(client_id: String) -> Self
    {
        Self { client_id, request: None, sessions: HashMap::new() }
    }

    pub fn has_id(&self, client_id: &str) -> bool
    {
        self.client_id == client_id
    }

    fn start_session(&self, socket: PathBuf, request: Request) -> Session
    {
        let session = Session::start(socket, self.client_id.clone());

        session.send(request);
        session
    }

    /// Follows the accounts that come and go, even with the same request.
    pub fn send(&mut self, request: Request, sockets: &Sockets)
    {
        let is_new = self.request.as_ref() != Some(&request);

        self.sessions.retain(|socket, _| sockets.contains(socket));
        for session in self.sessions.values().filter(|_| is_new) {
            session.send(request.clone());
        }
        for socket in sockets {
            if !self.sessions.contains_key(socket) {
                let session =
                    self.start_session(socket.clone(), request.clone());
                self.sessions.insert(socket.clone(), session);
            }
        }
        self.request = Some(request);
    }

    /// One account is enough for the activity to be shown.
    pub fn get_link(&self) -> Link
    {
        self.sessions
            .values()
            .map(Session::get_link)
            .max()
            .unwrap_or(Link::Failed(ABSENT.into()))
    }
}
