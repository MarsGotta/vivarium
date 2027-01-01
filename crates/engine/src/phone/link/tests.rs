//! The hub's door, tried with real sockets: a phone made of the client the app's bridge uses, a Mac made of the hub itself.

use std::net::TcpStream;
use std::path::Path;
use std::sync::Mutex;

use super::*;

type Tested = Result<(), Box<dyn std::error::Error>>;

struct Mac {
    hub: Hub,
    now: Arc<Mutex<SystemTime>>,
    changes: Arc<Mutex<u32>>,
}

fn mac(folder: &Path) -> Result<Mac, EngineError> {
    let now = Arc::new(Mutex::new(UNIX_EPOCH + Duration::from_secs(1_800_000_000)));
    let changes = Arc::new(Mutex::new(0));
    let (clock, count) = (Arc::clone(&now), Arc::clone(&changes));
    let hub = Hub::open(HubConfig {
        folder: folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(move || {
            *clock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        }),
        on_change: Arc::new(move || {
            *count
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
        }),
        host: None,
    })?;
    Ok(Mac { hub, now, changes })
}

impl Mac {
    fn later(&self, by: Duration) {
        *self
            .now
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += by;
    }

    /// What the QR code holds, with the address the test reaches the Mac by.
    fn offer(&self) -> Result<PairingPayload, Box<dyn std::error::Error>> {
        let offer = self.hub.view().offer.ok_or("no pairing window")?;
        let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
        payload.addresses = vec!["127.0.0.1".to_owned()];
        payload.tailscale = Vec::new();
        Ok(payload)
    }

    fn target(&self) -> Result<MacTarget, Box<dyn std::error::Error>> {
        Ok(MacTarget {
            fingerprint: self.hub.fingerprint(),
            port: self.hub.port().ok_or("not listening")?,
            addresses: vec!["127.0.0.1".to_owned()],
        })
    }
}

fn phone(name: &str) -> Result<Identity, EngineError> {
    Identity::generate(name)
}

fn open(port: u16) -> bool {
    TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(300),
    )
    .is_ok()
}

fn until(mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..40 {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Waits until the Mac asks the author about a phone.
async fn until_asked(mac: &Mac) -> bool {
    for _ in 0..80 {
        if mac.hub.view().confirm.is_some() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

/// A phone pairs and the author says «Conectar» when the Mac asks.
async fn pair_and_confirm(
    mac: &Mac,
    phone: &Identity,
    offer: &PairingPayload,
    name: &str,
) -> Result<PairedMac, ClientError> {
    let author = async {
        if until_asked(mac).await {
            mac.hub.confirm_pairing();
        }
    };
    let (result, ()) = tokio::join!(pair(phone, offer, name), author);
    result
}

/// A phone pairs with a valid token and the author does `answer` when the Mac asks.
async fn pair_and_answer(
    mac: &Mac,
    phone: &Identity,
    offer: &PairingPayload,
    answer: impl FnOnce(),
) -> Result<PairedMac, ClientError> {
    let author = async {
        if until_asked(mac).await {
            answer();
        }
    };
    let (result, ()) = tokio::join!(pair(phone, offer, "iPhone"), author);
    result
}

/// Opens a window and pairs a new phone with it, as the author does once.
async fn paired_phone(mac: &Mac, name: &str) -> Result<Identity, Box<dyn std::error::Error>> {
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    let phone = phone(name)?;
    pair_and_confirm(mac, &phone, &offer, name).await?;
    Ok(phone)
}

fn mac_in(folder: &tempfile::TempDir) -> Result<Mac, EngineError> {
    mac(folder.path())
}

#[tokio::test]
async fn a_phone_pairs_with_the_token_and_the_mac_lists_it() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    assert!(
        mac.hub.port().is_none(),
        "nothing listens before a pairing window or a phone"
    );
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    assert!(offer.token.len() >= 32, "128 bits at the least");
    assert_eq!(offer.expires, 1_800_000_000 + 600, "ten minutes");
    assert_eq!(offer.fingerprint, mac.hub.fingerprint());
    let first = phone("iPhone de prueba")?;
    let paired = pair_and_confirm(&mac, &first, &offer, "iPhone de prueba").await?;
    assert_eq!(paired.name, "Mac de prueba");
    let devices = mac.hub.view().devices;
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].name, "iPhone de prueba");
    assert_eq!(devices[0].fingerprint, first.fingerprint());
    assert!(
        mac.hub.view().offer.is_none(),
        "the token was spent: the window closed"
    );
    assert!(
        *mac.changes.lock().map_err(|_| "poisoned")? > 0,
        "the screen is told"
    );
    Ok(())
}

#[tokio::test]
async fn a_paired_phone_says_hello_and_hears_about_claude_and_codex() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let reply = hello(&mine, &mac.target()?).await?;
    assert_eq!(
        (reply.name.as_str(), reply.claude, reply.codex),
        ("Mac de prueba", true, false)
    );
    Ok(())
}

#[tokio::test]
async fn a_token_that_was_used_pairs_nobody_else() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    pair_and_confirm(&mac, &phone("Uno")?, &offer, "Uno").await?;
    assert!(pair(&phone("Otro")?, &offer, "Otro").await.is_err());
    assert_eq!(mac.hub.view().devices.len(), 1);
    Ok(())
}

#[tokio::test]
async fn a_wrong_token_is_refused_and_does_not_close_the_window() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let mut offer = mac.offer()?;
    let right = std::mem::replace(&mut offer.token, "0".repeat(64));
    assert_eq!(
        pair(&phone("Intruso")?, &offer, "Intruso").await,
        Err(ClientError::TokenRefused)
    );
    assert!(
        mac.hub.view().offer.is_some(),
        "one wrong token does not close the window"
    );
    offer.token = right;
    assert!(
        pair_and_confirm(&mac, &phone("Mía")?, &offer, "Mía")
            .await
            .is_ok(),
        "the right one still works"
    );
    Ok(())
}

#[tokio::test]
async fn five_wrong_tokens_close_the_window() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let mut offer = mac.offer()?;
    let right = std::mem::replace(&mut offer.token, "1".repeat(64));
    for _ in 0..5 {
        assert!(pair(&phone("Intruso")?, &offer, "Intruso").await.is_err());
    }
    offer.token = right;
    assert!(
        pair(&phone("Tarde")?, &offer, "Tarde").await.is_err(),
        "the window is closed"
    );
    assert!(mac.hub.view().devices.is_empty());
    Ok(())
}

#[tokio::test]
async fn a_token_works_until_ten_minutes_and_not_after() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    mac.later(Duration::from_secs(599));
    assert!(
        pair_and_confirm(&mac, &phone("A tiempo")?, &offer, "A tiempo")
            .await
            .is_ok(),
        "one second before ten minutes"
    );
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    mac.later(Duration::from_secs(601));
    assert!(
        pair(&phone("Tarde")?, &offer, "Tarde").await.is_err(),
        "after ten minutes"
    );
    assert_eq!(mac.hub.view().devices.len(), 1);
    Ok(())
}

#[test]
fn an_expired_window_is_gone_for_good() {
    let token = "ab".repeat(32);
    let mut state = State {
        saved: Saved::default(),
        pending: None,
        window: Some(Window {
            token: token.clone(),
            expires: UNIX_EPOCH + Duration::from_secs(10),
            wrong: 0,
        }),
        listener: None,
        next_id: 0,
    };
    let at = |seconds| UNIX_EPOCH + Duration::from_secs(seconds);
    assert_eq!(state.redeem(&token, at(10)), Err(Redeem::Expired));
    assert_eq!(state.redeem(&token, at(0)), Err(Redeem::NoWindow));
}

#[tokio::test]
async fn an_unknown_certificate_gets_no_answer_with_a_window_open_or_not() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    paired_phone(&mac, "Guardián").await?;
    mac.hub.open_pairing()?;
    let target = mac.target()?;
    let other = phone("Otro")?;
    // With a window open an unknown certificate reaches the door, but `hello` is for paired phones only.
    assert_eq!(hello(&other, &target).await, Err(ClientError::NotPaired));
    mac.hub.close_pairing();
    assert_eq!(
        hello(&other, &target).await,
        Err(ClientError::NotPaired),
        "no window"
    );
    Ok(())
}

#[tokio::test]
async fn a_removed_phone_is_refused_and_the_others_are_not() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    // A second phone keeps the door open, so that the refusal of the first is the Mac's and not a closed port.
    let keeper = paired_phone(&mac, "Guardián").await?;
    let target = mac.target()?;
    assert!(hello(&mine, &target).await.is_ok());
    mac.hub.remove_device(&mine.fingerprint());
    assert_eq!(mac.hub.view().devices.len(), 1, "only the guardian is left");
    assert_eq!(
        hello(&mine, &target).await,
        Err(ClientError::NotPaired),
        "removed"
    );
    assert!(hello(&keeper, &target).await.is_ok());
    Ok(())
}

#[tokio::test]
async fn a_phone_refuses_a_mac_whose_certificate_is_not_the_one_it_was_told() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let mut offer = mac.offer()?;
    offer.fingerprint = "ee".repeat(32);
    let mine = phone("Mío")?;
    assert_eq!(pair(&mine, &offer, "Mío").await, Err(ClientError::WrongMac));
    assert!(mac.hub.view().devices.is_empty(), "nothing was paired");
    let mut target = mac.target()?;
    target.fingerprint = "ee".repeat(32);
    assert_eq!(hello(&mine, &target).await, Err(ClientError::WrongMac));
    Ok(())
}

#[tokio::test]
async fn the_door_is_open_only_while_a_window_is_open() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    assert!(!mac.hub.view().listening);
    mac.hub.open_pairing()?;
    let port = mac.hub.port().ok_or("not listening")?;
    assert!(open(port));
    mac.hub.close_pairing();
    assert!(mac.hub.port().is_none());
    assert!(
        until(|| !open(port)),
        "the port is closed with no window and no phone"
    );
    Ok(())
}

#[tokio::test]
async fn the_door_closes_when_the_last_phone_is_removed() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let port = mac.hub.port().ok_or("a paired phone keeps the door")?;
    assert!(open(port));
    mac.hub.remove_device(&mine.fingerprint());
    assert!(
        until(|| !open(port)),
        "the last phone left: the door closes"
    );
    assert!(!mac.hub.view().listening);
    Ok(())
}

#[tokio::test]
async fn an_expired_window_closes_the_door_when_nobody_is_paired() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let port = mac.hub.port().ok_or("not listening")?;
    mac.later(Duration::from_secs(601));
    assert!(until(|| !open(port)));
    Ok(())
}

#[tokio::test]
async fn the_phones_and_the_identity_survive_a_restart_and_the_files_are_private() -> Tested {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir()?;
    let (fingerprint, mine) = {
        let mac = mac_in(&folder)?;
        (mac.hub.fingerprint(), paired_phone(&mac, "Mío").await?)
    };
    let again = mac_in(&folder)?;
    assert_eq!(again.hub.fingerprint(), fingerprint, "the same Mac");
    assert_eq!(again.hub.view().devices.len(), 1);
    assert!(
        again.hub.port().is_some(),
        "a paired phone: it listens at once"
    );
    assert!(hello(&mine, &again.target()?).await.is_ok());
    let mode = std::fs::metadata(folder.path().join("hub/state.json"))?
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    Ok(())
}

#[tokio::test]
async fn what_cannot_be_read_when_the_hub_opens_is_left_as_it_is_and_the_phones_stay_paired()
-> Tested {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir()?;
    let (fingerprint, mine) = {
        let mac = mac_in(&folder)?;
        (mac.hub.fingerprint(), paired_phone(&mac, "Mío").await?)
    };
    for kept in ["device-key.der", "device-cert.der", "state.json"] {
        let file = folder.path().join("hub").join(kept);
        std::fs::set_permissions(&file, PermissionsExt::from_mode(0o000))?;
        assert!(
            mac_in(&folder).is_err(),
            "opened without reading its {kept}"
        );
        std::fs::set_permissions(&file, PermissionsExt::from_mode(0o600))?;
    }
    let again = mac_in(&folder)?;
    assert_eq!(again.hub.fingerprint(), fingerprint, "the same Mac");
    assert!(hello(&mine, &again.target()?).await.is_ok());
    Ok(())
}

#[tokio::test]
async fn a_valid_token_records_nothing_until_the_author_says_conectar() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    let me = phone("iPhone de prueba")?;
    let expected = confirmation_code(&mac.hub.fingerprint(), &me.fingerprint(), &offer.token);
    let result = pair_and_answer(&mac, &me, &offer, || {
        let view = mac.hub.view();
        let asked = view.confirm.map(|asked| (asked.name, asked.code));
        assert_eq!(
            asked,
            Some(("iPhone".to_owned(), expected.clone())),
            "the phone and the six digits"
        );
        assert!(
            view.devices.is_empty(),
            "nothing is recorded before «Conectar»"
        );
        assert!(view.offer.is_none(), "the window turned into the question");
        mac.hub.confirm_pairing();
    })
    .await;
    assert!(result.is_ok());
    assert_eq!(mac.hub.view().devices.len(), 1);
    assert!(mac.hub.view().confirm.is_none());
    Ok(())
}

async fn refused_when(answer: impl FnOnce(&Mac)) -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    mac.hub.open_pairing()?;
    let offer = mac.offer()?;
    let result = pair_and_answer(&mac, &phone("Uno")?, &offer, || answer(&mac)).await;
    assert!(result.is_err(), "refused");
    assert!(mac.hub.view().devices.is_empty(), "nothing recorded");
    assert!(
        pair(&phone("Otro")?, &offer, "Otro").await.is_err(),
        "the token is spent"
    );
    assert!(mac.hub.view().devices.is_empty());
    Ok(())
}

#[tokio::test]
async fn rechazar_refuses_and_spends_the_token() -> Tested {
    refused_when(|mac| mac.hub.reject_pairing()).await
}

#[tokio::test]
async fn closing_the_window_refuses_and_spends_the_token() -> Tested {
    refused_when(|mac| mac.hub.close_pairing()).await
}

#[tokio::test]
async fn two_minutes_without_an_answer_refuse_and_spend_the_token() -> Tested {
    refused_when(|mac| mac.later(Duration::from_secs(121))).await
}

/// Something that answers the handshake with a certificate that is not the Mac's, on `[::1]:port`.
fn impostor(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let listener = std::net::TcpListener::bind(("::1", port))?;
    listener.set_nonblocking(true)?;
    let config = tls::server_config(&phone("Impostor")?, Arc::new(|_: &str| true))?;
    tokio::spawn(async move {
        let Ok(listener) = TcpListener::from_std(listener) else {
            return;
        };
        let acceptor = TlsAcceptor::from(config);
        while let Ok((stream, _)) = listener.accept().await {
            let _ = acceptor.accept(stream).await;
        }
    });
    Ok(())
}

#[tokio::test]
async fn an_impostor_at_one_address_does_not_stop_the_search_for_the_mac() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    let mine = paired_phone(&mac, "Mío").await?;
    let mut target = mac.target()?;
    impostor(target.port)?;
    target.addresses = vec!["::1".to_owned(), "127.0.0.1".to_owned()];
    let reply = hello(&mine, &target).await?;
    assert_eq!(
        reply.via, "127.0.0.1",
        "the Mac was found past the impostor"
    );
    target.addresses = vec!["::1".to_owned()];
    assert_eq!(
        hello(&mine, &target).await,
        Err(ClientError::WrongMac),
        "no address reached the Mac"
    );
    Ok(())
}

#[tokio::test]
async fn only_the_pinned_mac_can_say_it_does_not_know_the_phone() -> Tested {
    let folder = tempfile::tempdir()?;
    let mac = mac_in(&folder)?;
    paired_phone(&mac, "Guardián").await?;
    let mut target = mac.target()?;
    impostor(target.port)?;
    target.addresses = vec!["::1".to_owned(), "127.0.0.1".to_owned()];
    assert_eq!(
        hello(&phone("Otro")?, &target).await,
        Err(ClientError::NotPaired)
    );
    Ok(())
}

mod door;
mod frames;

#[test]
fn pairings_that_do_not_read_go_aside_and_are_not_written_over() -> Tested {
    let folder = tempfile::tempdir()?;
    let hub = folder.path().join("hub");
    let broken = "{\"devices\":[{";
    std::fs::create_dir(&hub)?;
    std::fs::write(hub.join("state.json"), broken)?;

    let mac = mac(folder.path())?;
    assert_eq!(mac.hub.view().devices.len(), 0);

    let mut kept = Vec::new();
    for entry in std::fs::read_dir(&hub)? {
        let path = entry?.path();
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("state.json.unreadable"))
        {
            kept.push(std::fs::read_to_string(path)?);
        }
    }
    assert_eq!(kept, [broken]);
    Ok(())
}
