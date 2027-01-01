//! The hub's door while something is going on behind it: a phone removed in the middle of a request, a Mac that is slow to answer, a
//! connection that falls, another version on the other side, and connections that say or read nothing. Each phone here is the client the
//! app's bridge uses, or its bare channel.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use serde_json::value::to_raw_value;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::timeout;

use super::*;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::rounds::{self, Call, Reply};

/// A host whose answers take a while, as a turn of a new tree, a big sync or a `Watch` do, and that can answer with a lot.
struct Slow {
    takes: Duration,
    bytes: usize,
    asked: Arc<AtomicU32>,
}

impl Host for Slow {
    fn answer(&self, _: &Caller<'_>, channel: &str, _: &str) -> Option<Box<RawValue>> {
        if channel == rounds::CHANNEL {
            let chunk = Reply::Chunk {
                path: "work/index.md".to_owned(),
                total: 0,
                offset: 0,
                data: "A".repeat(self.bytes),
            };
            return to_raw_value(&chunk).ok();
        }
        self.asked.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.takes);
        let items = serde_json::json!([{"question": "her words"}]);
        to_raw_value(&AiReply::Conversations { items }).ok()
    }
}

fn mac_with(
    folder: &Path,
    host: Slow,
    agents: impl Fn() -> Agents + Send + Sync + 'static,
) -> Result<Mac, EngineError> {
    let now = Arc::new(Mutex::new(UNIX_EPOCH + Duration::from_secs(1_800_000_000)));
    let changes = Arc::new(Mutex::new(0));
    let clock = Arc::clone(&now);
    let hub = Hub::open(HubConfig {
        folder: folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(agents),
        clock: Arc::new(move || {
            *clock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        }),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(host)),
    })?;
    Ok(Mac { hub, now, changes })
}

fn slow(takes: Duration, bytes: usize) -> (Slow, Arc<AtomicU32>) {
    let asked = Arc::new(AtomicU32::new(0));
    let host = Slow {
        takes,
        bytes,
        asked: Arc::clone(&asked),
    };
    (host, asked)
}

fn connected() -> Agents {
    Agents {
        claude: true,
        codex: false,
    }
}

async fn until_served(asked: &AtomicU32) {
    while asked.load(Ordering::SeqCst) == 0 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn conversations() -> AiCall {
    AiCall::Conversations {
        work_id: "work".to_owned(),
    }
}

/// «Quitar» on the last phone while the Mac answers one of its requests. The Tauri command is a plain `fn`, so it runs on the main
/// thread: as long as this takes, the window is frozen.
#[tokio::test(flavor = "multi_thread")]
async fn removing_the_last_phone_does_not_wait_for_the_request_it_made() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, asked) = slow(Duration::from_secs(8), 0);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let target = mac.target()?;
    let phone = mine.clone();
    let request = tokio::spawn(async move {
        let mut session = Session::open(&phone, &target).await?;
        session.ai(conversations()).await
    });
    until_served(&asked).await;
    let fingerprint = mine.fingerprint();
    let started = Instant::now();
    tokio::task::block_in_place(|| mac.hub.remove_device(&fingerprint));
    let took = started.elapsed();
    let _ = request.await;
    assert!(
        took < Duration::from_secs(2),
        "«Quitar» took {took:?}: it waited for the phone's request to end"
    );
    Ok(())
}

/// The phone she removes while the Mac prepares an answer for it still gets the answer.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_removed_while_its_request_is_served_gets_no_answer() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, asked) = slow(Duration::from_secs(2), 0);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    // Another phone keeps the Mac listening.
    paired_phone(&mac, "Guardián").await?;
    let target = mac.target()?;
    let phone = mine.clone();
    let request = tokio::spawn(async move {
        let mut session = Session::open(&phone, &target).await?;
        session.ai(conversations()).await
    });
    until_served(&asked).await;
    mac.hub.remove_device(&mine.fingerprint());
    assert_eq!(mac.hub.view().devices.len(), 1);
    let answer = request.await?;
    assert!(
        answer.is_err(),
        "the removed phone was sent the author's conversations: {answer:?}"
    );
    Ok(())
}

/// A Mac whose Claude or Codex takes eleven seconds to say how it stands (each may take ten, one after the other): it answers at once
/// all the same, without saying what it does not know, and with what it knew once they have answered.
#[tokio::test(flavor = "multi_thread")]
async fn a_mac_slow_to_ask_its_agents_answers_hello_with_what_it_knows() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, _) = slow(Duration::ZERO, 0);
    let mac = mac_with(folder.path(), host, || {
        std::thread::sleep(Duration::from_secs(11));
        connected()
    })?;
    let mine = paired_phone(&mac, "Mío").await?;
    let first = hello(&mine, &mac.target()?).await?;
    assert!(!first.known, "nothing is said of Claude or Codex yet");
    tokio::time::sleep(Duration::from_secs(8)).await;
    let later = hello(&mine, &mac.target()?).await?;
    assert_eq!(
        (later.known, later.claude, later.codex),
        (true, true, false)
    );
    Ok(())
}

/// Opens the channel as a paired phone and hands over the bare stream.
async fn bare(
    mine: &Identity,
    port: u16,
    mac: &Mac,
) -> Result<tokio_rustls::client::TlsStream<tokio::net::TcpStream>, Box<dyn std::error::Error>> {
    let (config, _) = tls::client_config(mine, &mac.hub.fingerprint())?;
    let name = rustls::pki_types::ServerName::try_from(tls::SERVER_NAME)?;
    let stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await?;
    Ok(tokio_rustls::TlsConnector::from(config)
        .connect(name, stream)
        .await?)
}

/// Sends one frame as it is and gives the frame the Mac answers.
async fn says<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    body: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    stream
        .write_all(&u32::try_from(body.len())?.to_be_bytes())
        .await?;
    stream.write_all(body).await?;
    stream.flush().await?;
    let mut head = [0_u8; 4];
    let read = timeout(Duration::from_secs(5), stream.read_exact(&mut head)).await?;
    assert!(read.is_ok(), "the Mac hung up: {read:?}");
    let mut said = vec![0_u8; usize::try_from(u32::from_be_bytes(head))?];
    stream.read_exact(&mut said).await?;
    Ok(said)
}

/// A newer phone asks this Mac something it does not know: `Response::Unknown` exists to say so.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_this_mac_does_not_know_is_answered_and_not_hung_up_on() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let port = mac.hub.port().ok_or("no port")?;
    let mut stream = bare(&mine, port, &mac).await?;
    let said = says(&mut stream, br#"{"type":"somethingNewer"}"#).await?;
    assert_eq!(said, br#"{"type":"unknown"}"#);
    // The conversation goes on: what this Mac does know is still answered.
    wire::write(&mut stream, &wire::Request::Link(wire::Knock::Hello))
        .await
        .map_err(|_| "not sent")?;
    let next: wire::Response = wire::read(&mut stream, wire::MAX_FRAME)
        .await
        .map_err(|_| "not read")?;
    let hello = matches!(next, wire::Response::Link(wire::Notice::Hello { .. }));
    assert!(hello, "{next:?}");
    Ok(())
}

/// A Mac of another version, answering each connection's first request with `said`.
fn another_mac(said: String) -> Result<(Identity, u16), Box<dyn std::error::Error>> {
    let identity = phone("Mac de otra versión")?;
    let bound = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    bound.set_nonblocking(true)?;
    let port = bound.local_addr()?.port();
    let config = tls::server_config(&identity, Arc::new(|_: &str| true))?;
    let listener = tokio::net::TcpListener::from_std(bound)?;
    tokio::spawn(async move {
        let acceptor = TlsAcceptor::from(config);
        while let Ok((stream, _)) = listener.accept().await {
            let Ok(mut tls) = acceptor.accept(stream).await else {
                continue;
            };
            let mut head = [0_u8; 4];
            let _ = tls.read_exact(&mut head).await;
            let mut asked = vec![0_u8; usize::try_from(u32::from_be_bytes(head)).unwrap_or(0)];
            let _ = tls.read_exact(&mut asked).await;
            let length = u32::try_from(said.len()).unwrap_or(0);
            let _ = tls.write_all(&length.to_be_bytes()).await;
            let _ = tls.write_all(said.as_bytes()).await;
            let _ = tls.shutdown().await;
        }
    });
    Ok((identity, port))
}

/// One side was updated and the other was not: the phone is told so, and not that the Mac is away or does not know it.
#[tokio::test(flavor = "multi_thread")]
async fn a_mac_of_another_version_is_told_as_that() -> Tested {
    let mine = phone("Mío")?;
    let older = format!(
        r#"{{"type":"hello","protocol":{},"name":"Mac","claude":true,"codex":false}}"#,
        PROTOCOL - 1
    );
    let newer = format!(
        r#"{{"type":"hello","protocol":{},"name":"Mac","claude":true,"codex":false,"more":1}}"#,
        PROTOCOL + 1
    );
    for said in [older, newer, r#"{"type":"unknown"}"#.to_owned()] {
        let (mac, port) = another_mac(said)?;
        let target = MacTarget {
            fingerprint: mac.fingerprint(),
            port,
            addresses: vec!["127.0.0.1".to_owned()],
        };
        assert_eq!(hello(&mine, &target).await, Err(ClientError::Version));
    }
    Ok(())
}

/// What a phone of the last version sends to begin a sync, as it was on the wire.
const LAST_SYNC: &[u8] =
    br#"{"type":"sync","space":null,"call":{"type":"sync","begin":{"baseCommit":"","base":{},
    "changed":[{"path":"work/a.md","hash":null,"size":0}],"snapshots":[],"device":"iPhone"}}}"#;

/// A sync of the last version and one of this say other things with the same words: neither side begins the other's, and the phone is
/// told that one of the two is older.
#[tokio::test(flavor = "multi_thread")]
async fn a_sync_with_an_app_of_the_last_version_does_not_begin() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let port = mac.hub.port().ok_or("no port")?;
    let mut stream = bare(&mine, port, &mac).await?;
    let said = says(&mut stream, LAST_SYNC).await?;
    assert_eq!(said, br#"{"type":"unknown"}"#);
    // And its Mac does not know how this one begins.
    let last: serde_json::Value = serde_json::from_slice(LAST_SYNC)?;
    let begin = serde_json::from_value(last["call"]["begin"].clone())?;
    let ours = serde_json::to_value(Call::Sync { begin })?;
    assert_ne!(ours["type"], last["call"]["type"]);
    Ok(())
}

/// A phone removed while its connection is open and says nothing: the next thing it asks is told as what it is.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_removed_between_two_requests_is_told_it_is_not_paired() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, asked) = slow(Duration::ZERO, 0);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    paired_phone(&mac, "Guardián").await?;
    let mut session = Session::open(&mine, &mac.target()?).await?;
    session.ai(conversations()).await?;
    mac.hub.remove_device(&mine.fingerprint());
    assert_eq!(
        session.ai(conversations()).await.err(),
        Some(ClientError::NotPaired)
    );
    assert_eq!(asked.load(Ordering::SeqCst), 1, "the second was not served");
    Ok(())
}

/// Sixteen connections of a paired phone that ask for a big answer and stop reading (an app put in the background, a phone that went
/// out of reach): once the Mac has waited for them to read, their places are free again.
#[tokio::test(flavor = "multi_thread")]
async fn phones_that_stop_reading_do_not_hold_their_places_for_ever() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, _) = slow(Duration::ZERO, 7 * 1024 * 1024);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let port = mac.hub.port().ok_or("no port")?;
    // The pairing's own connection ends first.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let mut held = Vec::new();
    for _ in 0..CONNECTIONS {
        let mut stream = bare(&mine, port, &mac).await?;
        let step = wire::Request::Step(wire::Asked {
            channel: rounds::CHANNEL.to_owned(),
            space: None,
            call: to_raw_value(&Call::NoteDigests)?,
        });
        wire::write(&mut stream, &step)
            .await
            .map_err(|_| "not sent")?;
        held.push(stream);
    }
    assert!(
        let_in_within(&mine, &mac.target()?, 20).await,
        "{} connections nobody reads keep the author's phone out",
        held.len()
    );
    Ok(())
}

/// Whether the Mac answers the phone within that many seconds.
async fn let_in_within(mine: &Identity, target: &MacTarget, seconds: u32) -> bool {
    for _ in 0..seconds {
        if hello(mine, target).await.is_ok() {
            return true;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    false
}

/// Bare connections of anyone on the network, with no certificate and no word, do not keep the author's phone out.
#[tokio::test(flavor = "multi_thread")]
async fn strangers_that_say_nothing_do_not_keep_the_authors_phone_out() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let port = mac.hub.port().ok_or("no port")?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let mut held = Vec::new();
    for _ in 0..40 {
        held.push(std::net::TcpStream::connect(("127.0.0.1", port))?);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let answer = hello(&mine, &mac.target()?).await;
    assert!(answer.is_ok(), "{} strangers: {answer:?}", held.len());
    Ok(())
}

/// A way to the Mac that breaks `after` the phone's connection opens: the Wi-Fi goes, or the Mac falls asleep. Gives its port.
async fn way_that_breaks(to: u16, after: Duration) -> Result<u16, Box<dyn std::error::Error>> {
    let door = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = door.local_addr()?.port();
    tokio::spawn(async move {
        while let Ok((mut phone, _)) = door.accept().await {
            if let Ok(mut mac) = tokio::net::TcpStream::connect(("127.0.0.1", to)).await {
                let _ = timeout(after, tokio::io::copy_bidirectional(&mut phone, &mut mac)).await;
            }
        }
    });
    Ok(port)
}

/// The connection falls while the Mac prepares the first answer of a connection (every AI request opens its own).
#[tokio::test(flavor = "multi_thread")]
async fn a_connection_that_falls_is_not_a_phone_the_mac_forgot() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, asked) = slow(Duration::from_secs(3), 0);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let mut target = mac.target()?;
    target.addresses = vec!["127.0.0.1".to_owned()];
    target.port = way_that_breaks(target.port, Duration::from_secs(1)).await?;
    let mut session = Session::open(&mine, &target).await?;
    let answer = session.ai(conversations()).await;
    assert_eq!(asked.load(Ordering::SeqCst), 1, "the Mac was serving it");
    assert_eq!(mac.hub.view().devices.len(), 1, "the phone is still paired");
    assert_ne!(
        answer.err(),
        Some(ClientError::NotPaired),
        "the phone is told the Mac does not know it"
    );
    Ok(())
}

/// The control: the same fall once the connection has answered something is told as what it is.
#[tokio::test(flavor = "multi_thread")]
async fn control_a_connection_that_falls_after_an_answer_is_dropped() -> Tested {
    let folder = tempfile::tempdir()?;
    let (host, _) = slow(Duration::from_millis(700), 0);
    let mac = mac_with(folder.path(), host, connected)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let mut target = mac.target()?;
    target.addresses = vec!["127.0.0.1".to_owned()];
    target.port = way_that_breaks(target.port, Duration::from_millis(1_200)).await?;
    let mut session = Session::open(&mine, &target).await?;
    assert!(session.ai(conversations()).await.is_ok());
    assert_eq!(
        session.ai(conversations()).await.err(),
        Some(ClientError::Dropped)
    );
    Ok(())
}
