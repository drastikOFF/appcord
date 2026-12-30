#![cfg(unix)]

use crate::discord::{
    frame::{read_frame, write_frame, OP_FRAME},
    socket::list_folder,
    Broadcast, Link, Sockets,
};
use serde_json::{json, Value};
use std::{
    env, fs,
    os::unix::{fs::symlink, net::UnixListener},
    path::{Path, PathBuf},
    process,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};

const LIMIT: Duration = Duration::from_secs(5);

fn make_folder(name: &str) -> PathBuf
{
    let name = format!("appcord-{name}-{}", process::id());
    let folder = env::temp_dir().join(name);

    let _ = fs::remove_dir_all(&folder);
    fs::create_dir(&folder).unwrap();
    folder.canonicalize().unwrap()
}

/// Accepts one app, and reports the activities that it sends.
fn serve_account(listener: UnixListener, activities: Sender<Value>)
{
    let mut stream = listener.accept().unwrap().0;
    let ready = json!({ "evt": "READY" });

    read_frame(&mut stream).unwrap();
    write_frame(&mut stream, OP_FRAME, &ready).unwrap();
    while let Ok((op, body)) = read_frame(&mut stream) {
        if op == OP_FRAME {
            let answer = json!({ "nonce": body["nonce"] });
            activities.send(body["args"]["activity"].clone()).unwrap();
            write_frame(&mut stream, op, &answer).unwrap();
        }
    }
}

fn open_account(socket: &Path) -> Receiver<Value>
{
    let listener = UnixListener::bind(socket).unwrap();
    let (activities, received) = mpsc::channel();

    thread::spawn(move || serve_account(listener, activities));
    received
}

fn expect_activity(account: &Receiver<Value>, name: &str)
{
    let activity = account.recv_timeout(LIMIT).unwrap();

    assert_eq!(activity["name"], name);
}

#[test]
fn shows_the_activity_on_every_account()
{
    let folder = make_folder("every");
    let sockets = ["discord-ipc-0", "discord-ipc-1"].map(|n| folder.join(n));
    let accounts = sockets.each_ref().map(|socket| open_account(socket));
    let mut broadcast = Broadcast::new("42".into());

    for name in ["one", "two"] {
        let request = (1, json!({ "name": name }));
        broadcast.send(request, &Sockets::from(sockets.clone()));
        accounts.iter().for_each(|account| expect_activity(account, name));
    }
    drop(broadcast);
    for account in &accounts {
        assert_eq!(account.recv_timeout(LIMIT), Ok(Value::Null));
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn follows_the_accounts_that_come_and_go()
{
    let folder = make_folder("follow");
    let first = folder.join("discord-ipc-0");
    let second = folder.join("discord-ipc-1");
    let request = (1, json!({ "name": "one" }));
    let mut broadcast = Broadcast::new("42".into());

    let account = open_account(&first);
    broadcast.send(request.clone(), &Sockets::from([first]));
    expect_activity(&account, "one");
    let other = open_account(&second);
    broadcast.send(request, &Sockets::from([second]));
    assert_eq!(account.recv_timeout(LIMIT), Ok(Value::Null));
    expect_activity(&other, "one");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn says_when_discord_is_closed()
{
    let mut broadcast = Broadcast::new("42".into());
    let expected = Link::Failed("Discord is not running.".into());

    broadcast.send((1, Value::Null), &Sockets::new());
    assert_eq!(broadcast.get_link(), expected);
}

#[test]
fn counts_a_linked_socket_once()
{
    let folder = make_folder("link");
    let socket = folder.join("discord-ipc-0");
    let _listener = UnixListener::bind(&socket).unwrap();

    symlink(&socket, folder.join("discord-ipc-1")).unwrap();
    let found: Sockets = list_folder(folder.clone()).collect();
    assert_eq!(found, Sockets::from([socket]));
    fs::remove_dir_all(folder).unwrap();
}
