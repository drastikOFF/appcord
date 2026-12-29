//! Minimal client for Discord's local RPC socket.
//!
//! Discord ties an activity to the connection that set it, so each displayed app gets its own
//! `Session`: a thread that owns one connection. A stalled connection then affects one app only.

use crate::config::{ActivityKind, Entry};
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::{
        mpsc::{self, RecvTimeoutError},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;
const MAX_FRAME: u32 = 1 << 20;

const RETRY: Duration = Duration::from_secs(5);
/// How often an idle connection is checked, to notice that Discord restarted.
const PING_EVERY: Duration = Duration::from_secs(15);

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::fs::File;

#[cfg(unix)]
fn open() -> io::Result<Stream> {
    use std::path::PathBuf;
    // Flatpak and Snap builds of Discord put their socket in a subfolder.
    const SUBDIRS: [&str; 5] =
        ["", "app/com.discordapp.Discord", "app/com.discordapp.DiscordCanary", "app/dev.vencord.Vesktop", "snap.discord"];
    let bases = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .chain([PathBuf::from("/tmp")]);
    for base in bases {
        for sub in SUBDIRS {
            for i in 0..10 {
                if let Ok(s) = Stream::connect(base.join(sub).join(format!("discord-ipc-{i}"))) {
                    s.set_read_timeout(Some(Duration::from_secs(10)))?;
                    s.set_write_timeout(Some(Duration::from_secs(10)))?;
                    return Ok(s);
                }
            }
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "Discord is not running."))
}

#[cfg(windows)]
fn open() -> io::Result<Stream> {
    for i in 0..10 {
        let pipe = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(f) = std::fs::OpenOptions::new().read(true).write(true).open(pipe) {
            return Ok(f);
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "Discord is not running."))
}

fn write_frame(s: &mut impl Write, op: u32, body: &Value) -> io::Result<()> {
    let body = body.to_string();
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend(op.to_le_bytes());
    frame.extend((body.len() as u32).to_le_bytes());
    frame.extend(body.as_bytes());
    s.write_all(&frame)
}

fn read_frame(s: &mut impl Read) -> io::Result<(u32, Value)> {
    let mut head = [0u8; 8];
    s.read_exact(&mut head)?;
    let op = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    if len > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Unexpected answer from Discord."));
    }
    let mut body = vec![0u8; len as usize];
    s.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
}

/// Reads until a frame of type `op` arrives, answering pings on the way.
fn expect(s: &mut (impl Read + Write), op: u32) -> io::Result<Value> {
    loop {
        match read_frame(s)? {
            (got, body) if got == op => return Ok(body),
            (OP_PING, body) => write_frame(s, OP_PONG, &body)?,
            (OP_CLOSE, body) => {
                let reason = body["message"].as_str().unwrap_or("Discord closed the connection.");
                return Err(io::Error::new(io::ErrorKind::ConnectionAborted, reason.to_string()));
            }
            _ => {}
        }
    }
}

fn handshake(s: &mut (impl Read + Write), client_id: &str) -> io::Result<()> {
    write_frame(s, OP_HANDSHAKE, &json!({ "v": 1, "client_id": client_id }))?;
    expect(s, OP_FRAME).map(drop)
}

/// Sends an activity. The inner result is Discord's verdict on its content.
fn set_activity(s: &mut (impl Read + Write), pid: u32, activity: &Value, nonce: u64) -> io::Result<Result<(), String>> {
    let nonce = nonce.to_string();
    write_frame(
        s,
        OP_FRAME,
        &json!({ "cmd": "SET_ACTIVITY", "args": { "pid": pid, "activity": activity }, "nonce": nonce }),
    )?;
    loop {
        let answer = expect(s, OP_FRAME)?;
        if answer["nonce"] != nonce.as_str() {
            continue;
        }
        return Ok(if answer["evt"] == "ERROR" {
            Err(answer["data"]["message"].as_str().unwrap_or("Discord refused this activity.").to_string())
        } else {
            Ok(())
        });
    }
}

/// The activity object for an entry. `started` is a Unix time in seconds.
pub fn activity(entry: &Entry, kind: ActivityKind, started: u64) -> Value {
    let mut a = json!({ "name": entry.name, "type": kind.code(), "status_display_type": 0 });
    if !entry.details.is_empty() {
        a["details"] = json!(entry.details);
    }
    if !entry.state.is_empty() {
        a["state"] = json!(entry.state);
    }
    if entry.show_elapsed && started > 0 {
        a["timestamps"] = json!({ "start": started * 1000 });
    }
    if !entry.image_url.is_empty() {
        a["assets"] = json!({ "large_image": entry.image_url, "large_text": entry.name });
    }
    if !entry.buttons.is_empty() {
        a["buttons"] = json!(entry.buttons);
    }
    a
}

#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    Connecting,
    Shown,
    Failed(String),
}

pub struct Session {
    tx: mpsc::Sender<(u32, Value)>,
    link: Arc<Mutex<Link>>,
}

impl Session {
    pub fn start(client_id: String) -> Self {
        let (tx, rx) = mpsc::channel();
        let link = Arc::new(Mutex::new(Link::Connecting));
        let shared = link.clone();
        thread::spawn(move || run(open, &client_id, rx, &shared, RETRY));
        Self { tx, link }
    }

    pub fn set(&self, pid: u32, activity: Value) {
        let _ = self.tx.send((pid, activity));
    }

    pub fn link(&self) -> Link {
        self.link.lock().unwrap().clone()
    }
}

/// Runs until the `Session` is dropped. Closing the connection removes the activity from Discord.
fn run<S: Read + Write>(
    open: impl Fn() -> io::Result<S>,
    client_id: &str,
    rx: mpsc::Receiver<(u32, Value)>,
    link: &Mutex<Link>,
    retry: Duration,
) {
    let Ok(mut wanted) = rx.recv() else { return };
    let mut conn: Option<S> = None;
    let mut dirty = true;
    let mut nonce = 0u64;
    let mut last_io = Instant::now();
    loop {
        let outcome = (|| -> io::Result<()> {
            if conn.is_none() {
                let mut s = open()?;
                handshake(&mut s, client_id)?;
                conn = Some(s);
                dirty = true;
            }
            let s = conn.as_mut().unwrap();
            if dirty {
                nonce += 1;
                let verdict = set_activity(s, wanted.0, &wanted.1, nonce)?;
                dirty = false;
                last_io = Instant::now();
                *link.lock().unwrap() = verdict.map_or_else(Link::Failed, |()| Link::Shown);
            } else if last_io.elapsed() >= PING_EVERY {
                write_frame(s, OP_PING, &json!({}))?;
                expect(s, OP_PONG)?;
                last_io = Instant::now();
            }
            Ok(())
        })();
        let wait = if let Err(e) = outcome {
            conn = None;
            *link.lock().unwrap() = Link::Failed(e.to_string());
            retry
        } else {
            PING_EVERY
        };
        match rx.recv_timeout(wait) {
            Ok(next) => {
                // Only the latest request matters.
                wanted = rx.try_iter().last().unwrap_or(next);
                dirty = true;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(mut s) = conn {
                    let _ = set_activity(&mut s, wanted.0, &Value::Null, nonce + 1);
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Button;

    #[test]
    fn activity_leaves_out_empty_fields() {
        let a = activity(&Entry { name: "Editor".into(), ..Default::default() }, ActivityKind::Playing, 10);
        assert_eq!(a, json!({ "name": "Editor", "type": 0, "status_display_type": 0 }));
    }

    #[test]
    fn activity_has_every_field() {
        let e = Entry {
            name: "Editor".into(),
            details: "Cutting".into(),
            state: "Scene 2".into(),
            image_url: "https://a.io/i.png".into(),
            show_elapsed: true,
            buttons: vec![Button { label: "Site".into(), url: "https://a.io".into() }],
            ..Default::default()
        };
        let a = activity(&e, ActivityKind::Watching, 10);
        assert_eq!(a["type"], 3);
        assert_eq!(a["timestamps"]["start"], 10_000);
        assert_eq!(a["assets"]["large_image"], "https://a.io/i.png");
        assert_eq!(a["buttons"][0], json!({ "label": "Site", "url": "https://a.io" }));
    }

    #[test]
    fn oversized_frames_are_refused() {
        let mut head = OP_FRAME.to_le_bytes().to_vec();
        head.extend(u32::MAX.to_le_bytes());
        assert!(read_frame(&mut head.as_slice()).is_err());
    }

    /// Plays Discord's side: an accepted activity, a dropped connection, a refusal, then a clear.
    #[cfg(unix)]
    #[test]
    fn session_reconnects_reports_errors_and_clears() {
        let (conn_tx, conn_rx) = mpsc::channel::<Stream>();
        let conn_rx = Mutex::new(conn_rx);
        let (tx, rx) = mpsc::channel();
        let link = Arc::new(Mutex::new(Link::Connecting));
        let shared = link.clone();
        let worker = thread::spawn(move || {
            let open = || conn_rx.lock().unwrap().recv().map_err(|_| io::Error::other("no server"));
            run(open, "42", rx, &shared, Duration::from_millis(5));
        });
        let accept = || {
            let (client, mut server) = Stream::pair().unwrap();
            conn_tx.send(client).unwrap();
            let (op, hello) = read_frame(&mut server).unwrap();
            assert_eq!((op, &hello["client_id"]), (OP_HANDSHAKE, &json!("42")));
            write_frame(&mut server, OP_FRAME, &json!({ "evt": "READY" })).unwrap();
            server
        };
        let wait_for = |wanted: Link| {
            let limit = Instant::now() + Duration::from_secs(5);
            while *link.lock().unwrap() != wanted {
                assert!(Instant::now() < limit, "never reached {wanted:?}");
                thread::sleep(Duration::from_millis(2));
            }
        };

        tx.send((7, json!({ "name": "one" }))).unwrap();
        let mut server = accept();
        let req = read_frame(&mut server).unwrap().1;
        assert_eq!((&req["args"]["pid"], &req["args"]["activity"]["name"]), (&json!(7), &json!("one")));
        write_frame(&mut server, OP_FRAME, &json!({ "nonce": req["nonce"] })).unwrap();
        wait_for(Link::Shown);

        drop(server);
        tx.send((7, json!({ "name": "two" }))).unwrap();
        let mut server = accept();
        let req = read_frame(&mut server).unwrap().1;
        assert_eq!(req["args"]["activity"]["name"], "two");
        let refusal = json!({ "nonce": req["nonce"], "evt": "ERROR", "data": { "message": "nope" } });
        write_frame(&mut server, OP_FRAME, &refusal).unwrap();
        wait_for(Link::Failed("nope".into()));

        drop(tx);
        let req = read_frame(&mut server).unwrap().1;
        assert_eq!(req["args"]["activity"], Value::Null);
        write_frame(&mut server, OP_FRAME, &json!({ "nonce": req["nonce"] })).unwrap();
        worker.join().unwrap();
    }
}
