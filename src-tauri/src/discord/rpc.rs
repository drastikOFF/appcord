use super::{
    frame::{
        wait_frame, write_frame, OP_FRAME, OP_HANDSHAKE, OP_PING, OP_PONG,
    },
    session::Request,
};
use serde_json::{json, Value};
use std::io::{Read, Result, Write};

const VERSION: u8 = 1;

/// What Discord thinks of the content of an activity.
pub type Verdict = std::result::Result<(), String>;

pub fn send_handshake(stream: &mut (impl Read + Write), client_id: &str)
    -> Result<()>
{
    let hello = json!({ "v": VERSION, "client_id": client_id });

    write_frame(stream, OP_HANDSHAKE, &hello)?;
    wait_frame(stream, OP_FRAME).map(drop)
}

pub fn send_ping(stream: &mut (impl Read + Write)) -> Result<()>
{
    write_frame(stream, OP_PING, &json!({}))?;
    wait_frame(stream, OP_PONG).map(drop)
}

fn wait_answer(stream: &mut (impl Read + Write), nonce: &str) -> Result<Value>
{
    loop {
        let answer = wait_frame(stream, OP_FRAME)?;
        if answer["nonce"] == nonce {
            return Ok(answer);
        }
    }
}

fn read_verdict(answer: &Value) -> Verdict
{
    let message = answer["data"]["message"].as_str();

    if answer["evt"] != "ERROR" {
        return Ok(());
    }
    Err(message.unwrap_or("Discord refused this activity.").to_string())
}

pub fn send_activity(
    stream: &mut (impl Read + Write),
    (pid, activity): &Request,
    nonce: u64,
) -> Result<Verdict>
{
    let nonce = nonce.to_string();
    let command = json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": pid, "activity": activity },
        "nonce": nonce,
    });

    write_frame(stream, OP_FRAME, &command)?;
    Ok(read_verdict(&wait_answer(stream, &nonce)?))
}
