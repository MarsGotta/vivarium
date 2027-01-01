//! What is not at the same place on both sides because a move waits: it was moved on one of them, and on the other she has it open or
//! is typing in it. Until the move is done both sides go on calling it as both had it, and its text and its notes go on travelling.
//!
//! A work's folder and the files in it can wait at once. A file is told by the names the Mac gives now to the folders it is in; the
//! phone may have those folders under another name.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A file, or a work's folder, that waits to be moved on one side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// Where both had it.
    pub was: String,
    /// Where the phone has it.
    pub phone: String,
    /// Where the Mac has it.
    pub mac: String,
}

impl Place {
    fn is_folder(&self) -> bool {
        !self.was.contains('/')
    }
}

type Name = fn(&Place) -> &str;

const WAS: Name = |place| &place.was;
const PHONE: Name = |place| &place.phone;
const MAC: Name = |place| &place.mac;

/// Everything that waits, to say the name each side has for a path.
#[derive(Clone, Copy)]
pub(crate) struct Places<'a>(pub(crate) &'a [Place]);

impl Places<'_> {
    fn file(self, path: String, from: Name, to: Name) -> String {
        let mut files = self.0.iter().filter(|place| !place.is_folder());
        files
            .find(|place| from(place) == path)
            .map_or(path, |place| to(place).to_owned())
    }

    fn folder(self, path: &str, from: Name, to: Name) -> String {
        let mut folders = self.0.iter().filter(|place| place.is_folder());
        folders
            .find_map(|place| moved_path(path, from(place), to(place)))
            .unwrap_or_else(|| path.to_owned())
    }

    /// Where the phone has what the Mac has at `mac`.
    pub(crate) fn on_phone(self, mac: &str) -> String {
        self.folder(&self.file(mac.to_owned(), MAC, PHONE), MAC, PHONE)
    }

    /// What both call the file the Mac has at `mac`.
    pub(crate) fn known(self, mac: &str) -> String {
        self.folder(&self.file(mac.to_owned(), MAC, WAS), MAC, WAS)
    }

    /// Where the Mac has the file both call `known`.
    pub(crate) fn on_mac(self, known: &str) -> String {
        self.file(self.folder(known, WAS, MAC), WAS, MAC)
    }

    /// Where the phone has the file both call `known`.
    pub(crate) fn of_known(self, known: &str) -> String {
        self.on_phone(&self.on_mac(known))
    }

    /// What both call the file the phone has at `phone`.
    pub(crate) fn of_phone(self, phone: &str) -> String {
        self.known(&self.file(self.folder(phone, PHONE, MAC), PHONE, MAC))
    }

    /// A path the Mac says of a file that moves, by the name the phone has for its folder.
    pub(crate) fn in_phone_folder(self, mac: &str) -> String {
        self.folder(mac, MAC, PHONE)
    }

    /// A path the Mac says of a file that moves, by the name both had for its folder.
    pub(crate) fn in_known_folder(self, mac: &str) -> String {
        self.folder(mac, MAC, WAS)
    }

    /// Where the phone would have `known` but for the move of the file itself.
    fn before(self, known: &str) -> String {
        self.folder(known, WAS, PHONE)
    }

    /// The names the phone itself gave: each file's or folder's before it moved it, and the one it has now. The folders first.
    pub(crate) fn renamed_on_phone(self) -> Vec<(String, String)> {
        let (folders, files): (Vec<_>, Vec<_>) = self.0.iter().partition(|place| place.is_folder());
        let folders = folders
            .into_iter()
            .map(|place| (place.was.clone(), place.phone.clone()));
        let files = files.into_iter().map(|place| {
            (
                self.in_phone_folder(&place.was),
                self.in_phone_folder(&place.phone),
            )
        });
        folders
            .chain(files)
            .filter(|(was, now)| was != now)
            .collect()
    }

    /// What the phone keeps by name, once what both call `from` is at `to`: the two by the names the phone has for them.
    pub(crate) fn kept_by(self, from: &str, to: &str) -> (String, String) {
        (self.before(from), self.before(to))
    }

    /// The ones that still are where the phone had them. One she moved again, or took back, is looked for anew.
    pub(crate) fn that_stand(self, phone_has: impl Fn(&str) -> bool) -> Vec<Place> {
        let mut standing: Vec<Place> = self.0.to_vec();
        standing.retain(|place| !place.is_folder() || phone_has(&place.phone));
        let folders = standing.clone();
        standing.retain(|place| {
            place.is_folder() || phone_has(&Places(&folders).in_phone_folder(&place.phone))
        });
        standing
    }
}

/// What both called `from` is at `to` on both by now: it waits no more.
pub(crate) fn settled(places: &mut Vec<Place>, from: &str) {
    let done = places
        .iter()
        .position(|place| place.was == from || Places(places).folder(&place.was, MAC, WAS) == from);
    if let Some(done) = done {
        places.remove(done);
    }
}

/// What both sides hold of a file from now on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Agreed {
    /// The file both had at `from`, or the folder with all it holds, is at `to` on both.
    Moved {
        /// Where both had it.
        from: String,
        /// Where both have it.
        to: String,
    },
    /// Both hold a text with this one in it; none when neither has the file.
    Text {
        /// The file.
        path: String,
        /// The hash of the text.
        hash: Option<String>,
    },
    /// Both hold these notes of a part, each with the hash of its record.
    Notes {
        /// The part's file.
        path: String,
        /// The hash of each note's record by its id.
        notes: BTreeMap<String, String>,
    },
}

/// Where `path` is once `from` (a file, or a folder with all it holds) is at `to`; none when it is not one of its files.
pub(crate) fn moved_path(path: &str, from: &str, to: &str) -> Option<String> {
    let rest = path.strip_prefix(from)?;
    (rest.is_empty() || rest.starts_with('/')).then(|| format!("{to}{rest}"))
}

impl Agreed {
    /// Counts it in what both sides hold of the files.
    pub(crate) fn settle(self, base: &mut BTreeMap<String, String>) {
        match self {
            Agreed::Notes { .. } => {}
            Agreed::Moved { from, to } => rekey(base, &from, &to),
            Agreed::Text {
                path,
                hash: Some(hash),
            } => {
                base.insert(path, hash);
            }
            Agreed::Text { path, hash: None } => {
                base.remove(&path);
            }
        }
    }
}

/// Gives the entries of a list kept by path the paths they have once `from` is at `to`.
pub(crate) fn rekey<T>(listed: &mut BTreeMap<String, T>, from: &str, to: &str) {
    for (path, value) in std::mem::take(listed) {
        let now = moved_path(&path, from, to).unwrap_or(path);
        listed.insert(now, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(was: &str, phone: &str, mac: &str) -> Place {
        Place {
            was: was.to_owned(),
            phone: phone.to_owned(),
            mac: mac.to_owned(),
        }
    }

    /// A work renamed on one side and a part moved inside it, both waiting: each side's names lead to the others'.
    #[test]
    fn a_name_of_either_side_leads_to_the_others() {
        let on_the_phone = [
            place("w", "x", "w"),
            place("w/a.md", "w/arc/a.md", "w/a.md"),
        ];
        let places = Places(&on_the_phone);
        for (known, phone, mac) in [
            ("w/a.md", "x/arc/a.md", "w/a.md"),
            ("w/b.md", "x/b.md", "w/b.md"),
            ("v/c.md", "v/c.md", "v/c.md"),
        ] {
            assert_eq!(places.on_phone(mac), phone);
            assert_eq!(places.known(mac), known);
            assert_eq!(places.on_mac(known), mac);
            assert_eq!(places.of_phone(phone), known);
            assert_eq!(places.of_known(known), phone);
        }
        let on_the_mac = [
            place("w", "w", "n"),
            place("n/a.md", "n/a.md", "n/arc/a.md"),
        ];
        let places = Places(&on_the_mac);
        for (known, phone, mac) in [
            ("w/a.md", "w/a.md", "n/arc/a.md"),
            ("w/b.md", "w/b.md", "n/b.md"),
        ] {
            assert_eq!(places.on_phone(mac), phone);
            assert_eq!(places.known(mac), known);
            assert_eq!(places.on_mac(known), mac);
            assert_eq!(places.of_phone(phone), known);
        }
    }

    #[test]
    fn what_is_done_waits_no_more() {
        let mut places = vec![
            place("w", "w", "n"),
            place("n/a.md", "n/a.md", "n/arc/a.md"),
        ];
        settled(&mut places, "w/a.md");
        assert_eq!(places, [place("w", "w", "n")]);
        settled(&mut places, "w");
        assert_eq!(places, []);
    }
}
