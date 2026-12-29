//! The phone's talk against a server of the test's own on this computer: nothing leaves it.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use super::super::super::cloud::{Auth, Copy, RemoteError};
use super::link::{Link, Service};

type Tested = Result<(), Box<dyn std::error::Error>>;

/// Answers each request with `answer`, and hands over what each one said above its body.
fn server(answer: String) -> std::io::Result<(String, mpsc::Receiver<String>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}/nora/space.git", listener.local_addr()?);
    let (heard, told) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let Ok(mut out) = stream.try_clone() else {
                continue;
            };
            let mut head = String::new();
            let mut from = BufReader::new(stream);
            while from.read_line(&mut head).is_ok_and(|read| read > 2) {}
            let _ = heard.send(head);
            let _ = out.write_all(answer.as_bytes());
        }
    });
    Ok((address, told))
}

fn copy(address: &str) -> Copy {
    Copy {
        address: address.to_owned(),
        auth: Some(Auth {
            user: "nora".to_owned(),
            key: "not-a-real-key".to_owned(),
        }),
        github: None,
    }
}

fn asked(address: &str) -> Option<RemoteError> {
    let link = Link::plain(&copy(address)).ok()?;
    link.advertised(Service::Upload).err()
}

fn empty(status: &str, more: &str) -> String {
    format!("HTTP/1.1 {status}\r\n{more}Content-Length: 0\r\nConnection: close\r\n\r\n")
}

#[test]
fn e117_no_redirect_is_followed_and_the_key_goes_nowhere_else() -> Tested {
    let (elsewhere, followed) = server(empty("200 OK", ""))?;
    let moved = empty("302 Found", &format!("Location: {elsewhere}\r\n"));
    let (address, told) = server(moved)?;
    assert_eq!(asked(&address), Some(RemoteError::Failed));
    let head = told.recv()?.to_ascii_lowercase();
    assert!(head.starts_with("get /nora/space.git/info/refs?service=git-upload-pack "));
    assert!(head.contains("authorization: basic bm9yytpub3qtys1yzwfslwtleq=="));
    assert!(followed.try_recv().is_err());
    Ok(())
}

#[test]
fn e118_what_the_server_refuses_is_said_for_what_it_is() -> Tested {
    for (status, said) in [
        ("401 Unauthorized", RemoteError::SignIn),
        ("403 Forbidden", RemoteError::SignIn),
        ("404 Not Found", RemoteError::Gone),
        ("413 Payload Too Large", RemoteError::NoRoom),
        ("500 Internal Server Error", RemoteError::Failed),
    ] {
        let (address, _told) = server(empty(status, ""))?;
        assert_eq!(asked(&address), Some(said), "{status}");
    }
    Ok(())
}

#[test]
fn e117_an_address_that_is_not_https_is_never_asked() -> Tested {
    let (address, told) = server(empty("200 OK", ""))?;
    let link = Link::to(&copy(&address)).map_err(|error| format!("{error:?}"))?;
    let refused = link.advertised(Service::Upload).err();
    assert_eq!(refused, Some(RemoteError::Failed));
    assert!(told.try_recv().is_err());
    Ok(())
}
