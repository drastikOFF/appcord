use super::{socket::open_socket, worker::Worker};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex,
    },
    thread,
};

/// A process identifier and its activity.
pub type Request = (u32, Value);

/// From the worst to the best.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Link {
    Failed(String),
    Connecting,
    Shown,
}

/// One activity on one account. Dropping the session removes the activity.
pub struct Session {
    requests: Sender<Request>,
    link: Arc<Mutex<Link>>,
}

impl Session {
    pub fn start(socket: PathBuf, client_id: String) -> Self
    {
        let (requests, received) = mpsc::channel();
        let link = Arc::new(Mutex::new(Link::Connecting));
        let open = move || open_socket(&socket);
        let worker = Worker::new(open, client_id, link.clone());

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
