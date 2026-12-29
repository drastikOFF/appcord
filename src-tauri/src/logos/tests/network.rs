use crate::logos::Finder;
use std::net::TcpListener;
use tauri::async_runtime::block_on;

const REDIRECT: &str = "https://httpbingo.org/redirect-to?url=";

#[test]
fn never_connects_without_https()
{
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    let request = Finder::new().unwrap().http.get(url);

    server.set_nonblocking(true).unwrap();
    assert!(block_on(request.send()).is_err());
    assert!(server.accept().is_err());
}

#[test]
#[ignore = "uses the network"]
fn refuses_a_redirect_that_drops_https()
{
    let finder = Finder::new().unwrap();
    let safe = format!("{REDIRECT}https%3A%2F%2Fexample.com%2F");
    let unsafe_url = format!("{REDIRECT}http%3A%2F%2Fexample.com%2F");

    assert!(block_on(finder.load_image(&safe)).is_ok());
    assert!(block_on(finder.load_image(&unsafe_url)).is_err());
}

#[test]
#[ignore = "uses the network"]
fn finds_real_logos()
{
    let finder = Finder::new().unwrap();
    let names = ["Blender", "DaVinci Resolve", "Code.exe", "Spotify"];

    for name in names {
        let logos = block_on(finder.find(name)).unwrap();
        assert!(logos[0].sure, "{name}: {logos:?}");
    }
    let games = block_on(finder.find("League of Legends")).unwrap();
    assert_eq!(games[0].source, "Discord");
}
