use super::{socket::open_socket, worker::Worker};
use serde_json::Value;
use std::{
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex,
    },
    thread,
};

/// A process identifier and its activity.
pub type Request = (u32, Value);

#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    Connecting,
    Shown,
    Failed(String),
}

/// Discord ties an activity to the connection that set it, so each displayed
/// app has its own. Dropping the session removes the activity.
pub struct Session {
    requests: Sender<Request>,
    link: Arc<Mutex<Link>>,
}

impl Session {
    pub fn start(client_id: String) -> Self
    {
        let (requests, received) = mpsc::channel();
        let link = Arc::new(Mutex::new(Link::Connecting));
        let worker = Worker::new(open_socket, client_id, link.clone());

        thread::spawn(move || worker.run(received));
        Self { requests, link }
    }

    pub fn send(&self, request: Request)
    {
        let _ = self.requests.send(request);
    }

    pub fn get_link(&self) -> Link
    {
        self.link.lock().unwrap().clone()
    }
}
