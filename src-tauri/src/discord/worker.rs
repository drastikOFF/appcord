use super::{
    rpc::{send_activity, send_handshake, send_ping},
    session::{Link, Request},
};
use serde_json::Value;
use std::{
    io::{Read, Result, Write},
    sync::{
        mpsc::{Receiver, RecvTimeoutError},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

const RETRY: Duration = Duration::from_secs(2);

/// Discord closes its connections when the user changes account. Frequent
/// pings are cheap, and notice it quickly.
const PING_EVERY: Duration = Duration::from_secs(2);

/// Owns one connection to Discord, and opens it again when it is lost.
pub struct Worker<S, F> {
    open: F,
    client_id: String,
    link: Arc<Mutex<Link>>,
    pub retry: Duration,
    stream: Option<S>,
    wanted: Request,
    is_sent: bool,
    nonce: u64,
    last_answer: Instant,
}

impl<S: Read + Write, F: Fn() -> Result<S>> Worker<S, F> {
    pub fn new(open: F, client_id: String, link: Arc<Mutex<Link>>) -> Self
    {
        Self {
            open,
            client_id,
            link,
            retry: RETRY,
            stream: None,
            wanted: (0, Value::Null),
            is_sent: false,
            nonce: 0,
            last_answer: Instant::now(),
        }
    }

    fn set_link(&self, link: Link)
    {
        *self.link.lock().unwrap() = link;
    }

    fn set_wanted(&mut self, request: Request)
    {
        self.wanted = request;
        self.is_sent = false;
    }

    fn connect(&mut self) -> Result<S>
    {
        let mut stream = (self.open)()?;

        self.set_link(Link::Connecting);
        send_handshake(&mut stream, &self.client_id)?;
        self.is_sent = false;
        Ok(stream)
    }

    fn send_wanted(&mut self, stream: &mut S) -> Result<()>
    {
        self.nonce += 1;
        let verdict = send_activity(stream, &self.wanted, self.nonce)?;
        self.is_sent = true;
        self.last_answer = Instant::now();
        self.set_link(verdict.map_or_else(Link::Failed, |()| Link::Shown));
        Ok(())
    }

    fn synchronize(&mut self) -> Result<()>
    {
        let mut stream = match self.stream.take() {
            Some(stream) => stream,
            None => self.connect()?,
        };

        if !self.is_sent {
            self.send_wanted(&mut stream)?;
        } else if self.last_answer.elapsed() >= PING_EVERY {
            send_ping(&mut stream)?;
            self.last_answer = Instant::now();
        }
        self.stream = Some(stream);
        Ok(())
    }

    fn clear(&mut self)
    {
        self.set_wanted((self.wanted.0, Value::Null));
        if let Some(mut stream) = self.stream.take() {
            let _ = self.send_wanted(&mut stream);
        }
    }

    /// Only the latest request matters. Ends when the session is dropped.
    pub fn run(mut self, requests: Receiver<Request>)
    {
        let mut wait = Duration::MAX;

        loop {
            match requests.recv_timeout(wait) {
                Ok(first) => {
                    let latest = requests.try_iter().last();
                    self.set_wanted(latest.unwrap_or(first));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return self.clear(),
            }
            wait = PING_EVERY;
            if let Err(error) = self.synchronize() {
                self.set_link(Link::Failed(error.to_string()));
                wait = self.retry;
            }
        }
    }
}
