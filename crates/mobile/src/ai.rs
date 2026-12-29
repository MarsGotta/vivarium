//! Asking the Mac's editorial team from the phone. Claude Code and Codex never run here: the phone sends what the author asked
//! through the channel to her Mac, which runs its team with Vivarium's tools on its own copy and sends proposals back. Each
//! request is the engine's own (`AiCall`) as JSON, and each answer the Mac's (`AiReply`); the payloads inside are the desktop's
//! (`Conversation`, `DraftState`), typed in `ui/src/engine/bindings.ts`.
//!
//! What she asks while the Mac is away waits in a queue the engine keeps on the phone and is sent, once, when they meet. Nothing
//! here applies model text: a proposal changes the author's prose only when she decides on it, and the Mac's engine writes it.

use vivarium_engine::{AiCall, AiReply, MacTarget};

use super::link::{LinkError, identity, run};
use super::sync::set_progress;
use super::{MobileError, Space, json};

/// How to reach the paired Mac, and who this device is to it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct MacLink {
    /// This device's private key, PKCS #8 DER.
    pub key_der: Vec<u8>,
    /// This device's certificate, DER.
    pub certificate_der: Vec<u8>,
    /// The Mac certificate's fingerprint.
    pub fingerprint: String,
    /// The Mac's port.
    pub port: u16,
    /// The addresses to try, in order.
    pub addresses: Vec<String>,
    /// The name the phone gave itself.
    pub device_name: String,
}

impl MacLink {
    fn parts(self) -> Result<(vivarium_engine::Identity, MacTarget, String), LinkError> {
        let identity = identity(self.key_der, self.certificate_der)?;
        let target = MacTarget {
            fingerprint: self.fingerprint,
            port: self.port,
            addresses: self.addresses,
        };
        Ok((identity, target, self.device_name))
    }
}

pub(crate) fn decoded<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, MobileError> {
    serde_json::from_str(text).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

fn failed(error: impl std::fmt::Display) -> LinkError {
    LinkError::Failed {
        detail: error.to_string(),
    }
}

#[uniffi::export]
impl Space {
    /// What waits for the Mac's team, oldest first (`Queued[]`).
    pub fn ai_queue(&self) -> Result<String, MobileError> {
        json(&self.engine.ai_queue()?)
    }

    /// Keeps a request (`AiCall` as JSON, its id left empty) until the Mac takes it, with the part she was in (`Queued`).
    pub fn ai_enqueue(&self, call_json: String, branch_id: String) -> Result<String, MobileError> {
        let call: AiCall = decoded(&call_json)?;
        json(&self.engine.ai_enqueue(call, &branch_id)?)
    }

    /// Drops a request that waits, or, with `again`, puts one the Mac refused back to wait for it.
    pub fn ai_dequeue(&self, id: String, again: bool) -> Result<(), MobileError> {
        Ok(self.engine.ai_dequeue(&id, again)?)
    }

    /// Sends what waits, after a sync so that the Mac works on her latest text (`Flushed`). A request leaves the queue only when the
    /// Mac says it took it, and the Mac never runs one twice.
    ///
    /// # Errors
    /// When the Mac cannot be reached or refuses the sync; everything stays queued.
    pub async fn ai_flush(&self, link: MacLink) -> Result<String, LinkError> {
        let (identity, target, device_name) = link.parts()?;
        let engine = self.engine.clone();
        let result = run(async move {
            engine
                .ai_flush(&identity, &target, &device_name, &|progress| {
                    set_progress(Some(progress));
                })
                .await
                .map_err(LinkError::from)
        })
        .await;
        set_progress(None);
        serde_json::to_string(&result?).map_err(failed)
    }

    /// Asks the Mac's team one step that is not kept in the queue: following a run, reading conversations, deciding on a proposal
    /// (`AiCall` as JSON). With `sync_first` the phone syncs before, so that the Mac works on her latest text (`AiReply`).
    ///
    /// # Errors
    /// When the Mac cannot be reached or the phone cannot sync.
    pub async fn ai_ask(
        &self,
        link: MacLink,
        call_json: String,
        sync_first: bool,
    ) -> Result<String, LinkError> {
        let (identity, target, device_name) = link.parts()?;
        let call: AiCall = serde_json::from_str(&call_json).map_err(failed)?;
        let engine = self.engine.clone();
        let reply: AiReply = run(async move {
            engine
                .ask_mac(&identity, &target, &device_name, call, sync_first)
                .await
                .map_err(LinkError::from)
        })
        .await?;
        serde_json::to_string(&reply).map_err(failed)
    }
}
