//! The bridge's side of pairing, against a real Mac made of the engine's hub: the phone pairs through the bridge's functions, says
//! hello, and is refused when the Mac's certificate is not the one in the code.

use std::sync::Arc;
use std::time::SystemTime;

use vivarium_engine::{Agents, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    LinkError, LinkedMac, check_pairing_code, confirmation_digits, hello_mac, new_device_identity,
    pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

fn mac(folder: &std::path::Path) -> Result<Hub, Box<dyn std::error::Error>> {
    Ok(Hub::open(HubConfig {
        folder: folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: true,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: None,
    })?)
}

/// The code the Mac's screen would show, with the address the test reaches it by.
fn code(hub: &Hub) -> Result<String, Box<dyn std::error::Error>> {
    let offer = hub.view().offer.ok_or("no pairing window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    Ok(payload.encode()?)
}

/// The phone pairs and the author says «Conectar» when the Mac asks, with the same six digits on both screens.
async fn pair_confirmed(
    hub: &Hub,
    key: Vec<u8>,
    certificate: Vec<u8>,
    code: String,
    name: &str,
) -> Result<LinkedMac, LinkError> {
    let digits = confirmation_digits(certificate.clone(), code.clone())?;
    let author = async {
        let hung = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while std::time::Instant::now() < hung {
            if let Some(asked) = hub.view().confirm {
                assert_eq!(asked.code, digits, "the same code on both sides");
                hub.confirm_pairing();
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    };
    let (linked, ()) = tokio::join!(
        pair_with_mac(key, certificate, code, name.to_owned()),
        author
    );
    linked
}

/// A Mac with its window open, and the code it shows.
fn open_mac(folder: &std::path::Path) -> Result<(Hub, String), Box<dyn std::error::Error>> {
    let hub = mac(folder)?;
    hub.open_pairing()?;
    let code = code(&hub)?;
    Ok((hub, code))
}

#[tokio::test(flavor = "multi_thread")]
async fn the_phone_pairs_through_the_bridge_and_says_hello() -> Tested {
    let folder = tempfile::tempdir()?;
    let (hub, code) = open_mac(folder.path())?;
    check_pairing_code(code.clone())?;
    let me = new_device_identity("iPhone de prueba".to_owned())?;
    let name = "iPhone de prueba".to_owned();
    let linked = pair_confirmed(
        &hub,
        me.key_der.clone(),
        me.certificate_der.clone(),
        code,
        &name,
    )
    .await?;
    assert_eq!(
        (linked.name.as_str(), linked.route.as_str()),
        ("Mac de prueba", "wifi")
    );
    assert_eq!(linked.fingerprint, hub.fingerprint());
    assert_eq!(hub.view().devices[0].fingerprint, me.fingerprint);
    let (key, certificate) = (me.key_der, me.certificate_der);
    let status = hello_mac(
        key,
        certificate,
        linked.fingerprint,
        linked.port,
        linked.addresses,
    )
    .await?;
    assert_eq!((status.claude, status.codex), (true, true));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_code_that_was_used_does_not_pair_another_phone() -> Tested {
    let folder = tempfile::tempdir()?;
    let (hub, code) = open_mac(folder.path())?;
    let first = new_device_identity("Uno".to_owned())?;
    pair_confirmed(
        &hub,
        first.key_der,
        first.certificate_der,
        code.clone(),
        "Uno",
    )
    .await?;
    let second = new_device_identity("Otro iPhone".to_owned())?;
    let again = pair_with_mac(
        second.key_der,
        second.certificate_der,
        code,
        "Otro iPhone".to_owned(),
    )
    .await;
    assert!(matches!(
        again,
        Err(LinkError::Unreachable | LinkError::NotPaired | LinkError::TokenRefused)
    ));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_refuses_another_mac_and_a_text_that_is_no_code() -> Tested {
    let folder = tempfile::tempdir()?;
    let (_hub, code) = open_mac(folder.path())?;
    let me = new_device_identity("iPhone de prueba".to_owned())?;
    let mut payload: PairingPayload = PairingPayload::parse(&code)?;
    payload.fingerprint = "ee".repeat(32);
    let other = pair_with_mac(
        me.key_der.clone(),
        me.certificate_der.clone(),
        payload.encode()?,
        "iPhone".to_owned(),
    )
    .await;
    assert!(matches!(other, Err(LinkError::WrongMac)));
    let hello = hello_mac(
        me.key_der,
        me.certificate_der,
        "ee".repeat(32),
        payload.port,
        payload.addresses,
    )
    .await;
    assert!(matches!(hello, Err(LinkError::WrongMac)));
    assert!(matches!(
        check_pairing_code("https://example.com".to_owned()),
        Err(LinkError::BadCode { .. })
    ));
    Ok(())
}
