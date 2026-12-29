use serde_json::Value;
use std::io::{Error, ErrorKind, Read, Result, Write};

pub const OP_HANDSHAKE: u32 = 0;
pub const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
pub const OP_PING: u32 = 3;
pub const OP_PONG: u32 = 4;
const WORD: usize = size_of::<u32>();
const MAX_FRAME: usize = 1 << 20;

pub fn write_frame(stream: &mut impl Write, op: u32, body: &Value)
    -> Result<()>
{
    let body = body.to_string();
    let mut frame = Vec::with_capacity(2 * WORD + body.len());

    frame.extend(op.to_le_bytes());
    frame.extend((body.len() as u32).to_le_bytes());
    frame.extend(body.as_bytes());
    stream.write_all(&frame)
}

fn read_word(stream: &mut impl Read) -> Result<u32>
{
    let mut word = [0; WORD];

    stream.read_exact(&mut word)?;
    Ok(u32::from_le_bytes(word))
}

pub fn read_frame(stream: &mut impl Read) -> Result<(u32, Value)>
{
    let op = read_word(stream)?;
    let len = read_word(stream)? as usize;

    if len > MAX_FRAME {
        let message = "Unexpected answer from Discord.";
        return Err(Error::new(ErrorKind::InvalidData, message));
    }
    let mut body = vec![0; len];
    stream.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
}

fn make_close_error(body: &Value) -> Error
{
    let reason = body["message"]
        .as_str()
        .unwrap_or("Discord closed the connection.");

    Error::new(ErrorKind::ConnectionAborted, reason.to_string())
}

/// Reads until a frame of type `op` arrives, and answers pings on the way.
pub fn wait_frame(stream: &mut (impl Read + Write), op: u32) -> Result<Value>
{
    loop {
        match read_frame(stream)? {
            (got, body) if got == op => return Ok(body),
            (OP_PING, body) => write_frame(stream, OP_PONG, &body)?,
            (OP_CLOSE, body) => return Err(make_close_error(&body)),
            _ => {}
        }
    }
}
