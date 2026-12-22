//! The Mac as the hub of the author's iPhone and iPad: what Ajustes › Conexiones shows and asks, one engine call each. They run off the
//! main thread: saving a device or opening the door touches the disk and the network, and the window goes on meanwhile.

use super::Reply;
use tauri::State;
use vivarium_engine::{Hub, HubView};

area! {
    hub_view,
    hub_open_pairing,
    hub_close_pairing,
    hub_confirm_pairing,
    hub_remove_device,
}

/// The paired devices, the pairing window and whether the Mac listens.
#[tauri::command(async)]
fn hub_view(hub: State<'_, Hub>) -> Reply<HubView> {
    Ok(hub.view())
}

/// Opens a pairing window of ten minutes and returns what Ajustes shows.
#[tauri::command(async)]
fn hub_open_pairing(hub: State<'_, Hub>) -> Reply<HubView> {
    hub.open_pairing().map_err(|error| error.to_api())?;
    Ok(hub.view())
}

/// Closes the pairing window.
#[tauri::command(async)]
fn hub_close_pairing(hub: State<'_, Hub>) -> Reply<HubView> {
    hub.close_pairing();
    Ok(hub.view())
}

/// «Conectar» on the phone that waits for the author's answer.
#[tauri::command(async)]
fn hub_confirm_pairing(hub: State<'_, Hub>) -> Reply<HubView> {
    hub.confirm_pairing();
    Ok(hub.view())
}

/// Forgets a paired device by the fingerprint of its certificate.
#[tauri::command(async)]
fn hub_remove_device(hub: State<'_, Hub>, fingerprint: String) -> Reply<HubView> {
    hub.remove_device(&fingerprint);
    Ok(hub.view())
}
