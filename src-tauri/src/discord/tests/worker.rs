#![cfg(unix)]

use crate::discord::{
    frame::{read_frame, write_frame, OP_FRAME, OP_HANDSHAKE},
    session::{Link, Request},
    worker::Worker,
};
use serde_json::{json, Value};
use std::{
    io::Error,
    os::unix::net::UnixStream,
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const CLIENT_ID: &str = "42";
const PID: u32 = 7;
const LIMIT: Duration = Duration::from_secs(5);
const PAUSE: Duration = Duration::from_millis(2);

/// Plays Discord's side of the connection.
struct FakeDiscord {
    streams: Sender<UnixStream>,
    requests: Option<Sender<Request>>,
    link: Arc<Mutex<Link>>,
    worker: Option<JoinHandle<()>>,
}

fn start_worker(
    streams: Receiver<UnixStream>,
    requests: Receiver<Request>,
    link: Arc<Mutex<Link>>,
) -> JoinHandle<()>
{
    let open =
        move || streams.recv().map_err(|_| Error::other("no more streams"));

    thread::spawn(move || {
        let mut worker = Worker::new(open, CLIENT_ID.into(), link);
        worker.retry = PAUSE;
        worker.run(requests)
    })
}

impl FakeDiscord {
    fn start() -> Self
    {
        let (streams, opened) = mpsc::channel();
        let (requests, received) = mpsc::channel();
        let link = Arc::new(Mutex::new(Link::Connecting));
        let worker = Some(start_worker(opened, received, link.clone()));

        Self { streams, requests: Some(requests), link, worker }
    }

    fn ask(&self, name: &str)
    {
        let request = (PID, json!({ "name": name }));

        self.requests.as_ref().unwrap().send(request).unwrap();
    }

    fn accept(&self) -> UnixStream
    {
        let (client, mut server) = UnixStream::pair().unwrap();

        self.streams.send(client).unwrap();
        let (op, hello) = read_frame(&mut server).unwrap();
        assert_eq!(op, OP_HANDSHAKE);
        assert_eq!(hello["client_id"], CLIENT_ID);
        let ready = json!({ "evt": "READY" });
        write_frame(&mut server, OP_FRAME, &ready).unwrap();
        server
    }

    fn wait_link(&self, wanted: Link)
    {
        let start = Instant::now();

        while *self.link.lock().unwrap() != wanted {
            assert!(start.elapsed() < LIMIT, "never reached {wanted:?}");
            thread::sleep(PAUSE);
        }
    }

    fn drop_session(&mut self)
    {
        self.requests = None;
    }

    fn join(&mut self)
    {
        self.worker.take().unwrap().join().unwrap();
    }
}

fn answer(server: &mut UnixStream, mut reply: Value) -> Value
{
    let request = read_frame(server).unwrap().1;

    reply["nonce"] = request["nonce"].clone();
    write_frame(server, OP_FRAME, &reply).unwrap();
    request["args"].clone()
}

#[test]
fn connects_again_after_losing_discord()
{
    let discord = FakeDiscord::start();
    let expected = json!({ "pid": PID, "activity": { "name": "one" } });

    discord.ask("one");
    let mut server = discord.accept();
    assert_eq!(answer(&mut server, json!({})), expected);
    discord.wait_link(Link::Shown);
    drop(server);
    discord.ask("two");
    let mut server = discord.accept();
    let request = answer(&mut server, json!({}));
    assert_eq!(request["activity"]["name"], "two");
}

#[test]
fn reports_a_refusal_then_clears_the_activity()
{
    let mut discord = FakeDiscord::start();
    let refusal = json!({ "evt": "ERROR", "data": { "message": "nope" } });

    discord.ask("one");
    let mut server = discord.accept();
    answer(&mut server, refusal);
    discord.wait_link(Link::Failed("nope".into()));
    discord.drop_session();
    let request = answer(&mut server, json!({}));
    assert_eq!(request["activity"], Value::Null);
    discord.join();
}
