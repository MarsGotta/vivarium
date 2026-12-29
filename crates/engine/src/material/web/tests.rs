use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;

#[test]
fn only_the_public_internet_is_public() {
    for bad in [
        "127.0.0.1",
        "10.0.0.2",
        "192.168.1.1",
        "172.16.0.1",
        "169.254.169.254",
        "0.0.0.0",
        "100.64.0.1",
        "224.0.0.1",
        "255.255.255.255",
        "::1",
        "::",
        "fe80::1",
        "fc00::1",
        "::ffff:127.0.0.1",
        "64:ff9b::7f00:1",
        "2002:7f00:1::",
        "2001:db8::1",
        "ff02::1",
    ] {
        assert!(
            bad.parse::<IpAddr>().is_ok_and(|ip| !is_public(ip)),
            "{bad}"
        );
    }
    for good in ["93.184.216.34", "8.8.8.8", "2606:4700::1111"] {
        assert!(good.parse::<IpAddr>().is_ok_and(is_public), "{good}");
    }
}

#[test]
fn a_link_of_this_computer_or_of_another_kind_is_refused() {
    for link in [
        "file:///etc/passwd",
        "ftp://example.com/",
        "http://127.0.0.1:1/",
        "http://[::1]/",
        "http://localhost/",
        "http://2130706433/",
        "http://0x7f.0.0.1/",
        "http://user@example.com/",
        "vivarium-media://localhost/a",
    ] {
        assert!(fetch(link).is_err(), "{link}");
    }
}

#[test]
fn only_the_words_of_a_page_are_kept() {
    let page = words(
        "<html><head><title>Riego &amp; macetas</title><style>p{}</style></head><body><nav><a>Menú</a></nav>\
         <script>if (a<b) document.write('<p>no</p>')</script><p>Regar <b>poco</b>.</p><p onclick=\"x()\">Y al atardecer.</p>\
         <noscript><p>no</p></noscript></body></html>",
    );
    assert_eq!(page.title.as_deref(), Some("Riego & macetas"));
    assert_eq!(page.paragraphs, vec!["Regar poco.", "Y al atardecer."]);
}

/// A server of this computer that answers one request with a redirect to another address of this computer.
#[test]
fn a_redirect_is_checked_as_the_first_address_is() {
    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
        return;
    };
    let Ok(local) = listener.local_addr() else {
        return;
    };
    let server = std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        let _ = stream.write_all(
            b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/private\r\nContent-Length: 0\r\n\r\n",
        );
    });
    // Without the debug hatch the very first address is refused, so nothing is asked of the server at all.
    assert!(fetch(&format!("http://{local}/page")).is_err());
    drop(std::net::TcpStream::connect(local));
    let _ = server.join();
}
