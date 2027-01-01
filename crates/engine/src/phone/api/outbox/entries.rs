//! What the phone keeps of the Mac's answers to «Pulir mi voz» and «Atribuir con la IA», which no sync carries.
//!
//! «Pulir mi voz» is a setting of the author space on the desktop, kept in `.vivarium/space.json`, which does not travel: the Mac's
//! answer says how it is now, and the phone keeps the same through its own store so that Tu voz shows it. It changes no voice file.
//! What the attribution proposes waits in the Mac's `.vivarium/canon/`, which does not travel either: the answer carries the
//! document as the Mac reads it, proposals beside their lines, and a decision is written by the Mac into the document, whose new
//! text reaches the phone by the next sync. Nothing here applies model text on the phone.

use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::host::ai::AiReply;

impl Engine {
    /// Keeps what an answer of the Mac says that no sync carries: how «Pulir mi voz» stands. Only the phone keeps it.
    pub(crate) fn keep_from_mac(&self, reply: &AiReply) {
        self.keep_setting_from_mac(reply);
        if let AiReply::Polish { polish, .. } = reply
            && self.phone
        {
            // The answer is kept as a setting of her space; when it cannot be written, Tu voz goes on showing the last one.
            self.set_voice_polish(*polish)
                .noted("device", "voice-setting-not-saved");
        }
    }

    /// What a queued request that starts no conversation started, as the queue names it (a draft, «Pulir mi voz», an attribution),
    /// after keeping what its answer says.
    pub(crate) fn taken_entry(&self, reply: &AiReply) -> String {
        self.keep_from_mac(reply);
        match reply {
            AiReply::Draft { .. } => "draft",
            AiReply::Polish { .. } => "polish",
            AiReply::Models { .. } => "models",
            AiReply::Spelling { .. } => "spelling",
            _ => "canon",
        }
        .to_owned()
    }
}
