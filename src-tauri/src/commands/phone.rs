//! The paired phone.

use super::{Reply, off_thread};
use crate::hub::opened;
use tauri::AppHandle;
use vivarium_engine::{EngineError, Hub, HubView};

area! {
    hub_view,
    hub_open_pairing,
    hub_close_pairing,
    hub_confirm_pairing,
    hub_remove_device,
}

/// Does `job` with the hub and returns what Ajustes shows after it.
async fn after(
    app: AppHandle,
    job: impl FnOnce(&Hub) -> Result<(), EngineError> + Send + 'static,
) -> Reply<HubView> {
    off_thread(move || {
        let hub = opened(&app)?;
        job(&hub)?;
        Ok(hub.view())
    })
    .await
}

/// The paired devices, the pairing window and whether the Mac listens.
#[tauri::command]
async fn hub_view(app: AppHandle) -> Reply<HubView> {
    after(app, |_| Ok(())).await
}

/// Opens a pairing window of ten minutes.
#[tauri::command]
async fn hub_open_pairing(app: AppHandle) -> Reply<HubView> {
    after(app, Hub::open_pairing).await
}

/// Closes the pairing window.
#[tauri::command]
async fn hub_close_pairing(app: AppHandle) -> Reply<HubView> {
    after(app, |hub| {
        hub.close_pairing();
        Ok(())
    })
    .await
}

/// «Conectar» on the phone that waits for the author's answer.
#[tauri::command]
async fn hub_confirm_pairing(app: AppHandle) -> Reply<HubView> {
    after(app, |hub| {
        hub.confirm_pairing();
        Ok(())
    })
    .await
}

/// Forgets a paired device by the fingerprint of its certificate.
#[tauri::command]
async fn hub_remove_device(app: AppHandle, fingerprint: String) -> Reply<HubView> {
    after(app, move |hub| {
        hub.remove_device(&fingerprint);
        Ok(())
    })
    .await
}
