#![cfg(windows)]

use crate::discord::socket::{list_pipes, open_socket};
use std::path::Path;

/// Windows always has some pipes of its own.
#[test]
fn lists_the_pipes_of_the_system()
{
    let pipes = list_pipes("");

    assert!(!pipes.is_empty());
    assert!(pipes.iter().all(|p| p.starts_with(r"\\.\pipe")));
}

#[test]
fn says_when_discord_is_closed()
{
    let missing = Path::new(r"\\.\pipe\appcord-missing");
    let error = open_socket(missing).unwrap_err();

    assert_eq!(error.to_string(), "Discord is not running.");
}
