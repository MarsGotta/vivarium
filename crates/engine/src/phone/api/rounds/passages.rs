//! A text both sides changed, while it waits for the author: the phone keeps the Mac's version and the one both started from, and works
//! the passages out from what the three say now. What the sheet shows is what her choice settles, and everything else both wrote stays.

use std::path::Path;

use vivarium_core::{Contested, JoinSide, Joined};

use super::ConflictView;
use crate::phone::rounds::inbox::is_text;
use crate::phone::rounds::told::SyncChoice;
use crate::phone::rounds::{Hunk, relative};
use crate::store::{self, Directory, hash};

/// A text that waits, with what each side says.
pub(super) struct Waiting {
    pub(super) held: store::Held,
    mine: Vec<u8>,
    mac: Option<Vec<u8>>,
    /// The two joined, when both are text.
    joined: Option<Joined>,
}

fn text_of(bytes: &[u8]) -> Option<&str> {
    is_text(bytes)
        .then(|| std::str::from_utf8(bytes).ok())
        .flatten()
}

impl Waiting {
    /// Reads what each side says of a text that waits; none when the phone does not have it any more.
    pub(super) fn read(root: &Path, space: &Directory, held: store::Held) -> Option<Self> {
        let mine = space.read(&relative(&held.path)?).ok()?;
        let kept = |hash: &Option<String>| store::kept_text(root, hash.as_deref()?);
        let mac = kept(&held.mac_hash);
        let base = kept(&held.base_hash);
        let joined = match (mac.as_deref().and_then(text_of), text_of(&mine)) {
            (Some(mac), Some(mine)) => Some(super::deciding::joined(
                &held.path,
                base.as_deref().and_then(text_of),
                mac,
                mine,
            )),
            _ => None,
        };
        Some(Self {
            held,
            mine,
            mac,
            joined,
        })
    }

    /// Whether nothing is left for her to choose: the next sync joins it.
    pub(super) fn is_settled(&self) -> bool {
        self.joined
            .as_ref()
            .is_some_and(|joined| joined.whole().is_some())
            || self.mac.as_ref() == Some(&self.mine)
    }

    fn hunks(&self) -> Vec<Hunk> {
        let passages = self.joined.as_ref().map(Joined::passages);
        passages.unwrap_or_default().into_iter().map(hunk).collect()
    }

    /// What tells what she is shown from anything else: the passages, or for a file that is no text the two whole.
    fn stamp(&self) -> String {
        let shown = match &self.joined {
            Some(_) => serde_json::to_vec(&self.hunks()),
            None => serde_json::to_vec(&(&self.held.mac_hash, hash(&self.mine))),
        };
        hash(&shown.unwrap_or_default())
    }

    /// The text as the sheet shows it.
    pub(super) fn view(&self) -> ConflictView {
        ConflictView {
            path: self.held.path.clone(),
            binary: self.held.binary,
            hunks: self.hunks(),
            has_mac: self.mac.is_some(),
            stamp: self.stamp(),
            note: None,
        }
    }

    /// What the file says once she chooses, over which text: only the passages both changed take a side. None when what she was shown
    /// is not what there is now.
    pub(super) fn chosen(&self, choice: SyncChoice, stamp: &str) -> Option<(Vec<u8>, String)> {
        if self.stamp() != stamp {
            return None;
        }
        let whole = match (&self.joined, choice) {
            (Some(joined), SyncChoice::Mine) => joined.settled(JoinSide::Theirs).into_bytes(),
            (Some(joined), SyncChoice::Mac) => joined.settled(JoinSide::Ours).into_bytes(),
            (None, SyncChoice::Mine) => self.mine.clone(),
            (None, SyncChoice::Mac) => self.mac.clone()?,
        };
        Some((whole, hash(&self.mine)))
    }
}

/// One side of a passage as a card shows it: without the blank lines before it, and with one line end after it.
fn shown(text: &str) -> String {
    let text = text
        .trim_start_matches(['\n', '\r'])
        .trim_end_matches(['\n', '\r']);
    if text.is_empty() {
        String::new()
    } else {
        format!("{text}\n")
    }
}

fn hunk(passage: &Contested) -> Hunk {
    Hunk {
        base: shown(&passage.base),
        mac: shown(&passage.ours),
        phone: shown(&passage.theirs),
    }
}
