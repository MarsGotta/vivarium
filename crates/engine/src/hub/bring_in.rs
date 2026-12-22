//! The Mac's answer to a paired phone's step of bringing a folder in: the engine behind the hub does it, as the desktop's
//! bring-in screens would. An unpaired or removed phone is never heard (`answer` drops it before this).

use std::sync::Arc;

use super::{Inner, wire};
use crate::mac_ai::AiContext;
use crate::mac_bring_in::{BringInCall, BringInReply};

/// What the Mac says to a paired phone's step of bringing a folder in.
pub(super) async fn answer(
    inner: &Arc<Inner>,
    fingerprint: &str,
    space: Option<String>,
    call: BringInCall,
) -> wire::Response {
    let (Some(host), Some(device)) = (inner.sync.clone(), inner.device_name(fingerprint)) else {
        return wire::Response::BringIn {
            reply: BringInReply::refused("noSpace"),
        };
    };
    let folder = inner.folder.clone();
    let reply = tokio::task::spawn_blocking(move || {
        host.serve_bring_in(
            &AiContext {
                folder: &folder,
                device: &device,
                space: space.as_deref(),
            },
            call,
        )
    })
    .await
    .unwrap_or_else(|_| BringInReply::refused("bad"));
    wire::Response::BringIn { reply }
}
