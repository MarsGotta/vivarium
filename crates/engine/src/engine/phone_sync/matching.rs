//! Which file of the phone's is which of the Mac's: what both last held is looked for on each side, and a file that is not at its place
//! any more is found again at its new one when only one can be it: first where an earlier sync found it, while its move waits; then
//! the same name with other case or accents; then the files with
//! the same bytes, in any work; then, inside one work, the texts that are the same but for some change. A whole work's folder that has
//! another name is found before any file (`renamed_works`).
//!
//! When there is more than one candidate nothing is paired: all of them stay, and the caller says so.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{is_same_text, normalize_name, shares_a_paragraph};

/// The hash of each file by its path.
pub(super) type Files = BTreeMap<String, String>;

/// One side of the pairing.
pub(super) struct Side<'a> {
    pub(super) files: &'a Files,
    /// Whether this side cannot say what a path holds, nor that it is gone.
    pub(super) unknown: &'a dyn Fn(&str) -> bool,
    /// What one of its files says, when it is text.
    pub(super) text: &'a dyn Fn(&str) -> Option<String>,
    /// What an earlier sync already found that this side moved: where both had it, and where it is.
    pub(super) known: &'a [(String, String)],
}

/// Where a file is on one side, and the hash of what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct At {
    pub(super) path: String,
    pub(super) hash: String,
}

/// One file as both sides know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Item {
    /// Where both had it, and what both held.
    pub(super) base: Option<At>,
    pub(super) phone: Option<At>,
    pub(super) mac: Option<At>,
    /// It is gone from a side that holds more than one file it could be now, or from the place its new one would take.
    pub(super) unclear: bool,
    /// It is gone from a side where a new file of its work keeps some paragraph of it, and too little of the rest to be called the same.
    pub(super) alike: bool,
}

impl Item {
    /// Every place either side has it: where both had it, where the Mac has it and where the phone does.
    pub(super) fn places(&self) -> Vec<String> {
        let places = [&self.base, &self.mac, &self.phone];
        let known = places.into_iter().flatten();
        known.map(|at| at.path.clone()).collect()
    }

    /// Whether another file may be this one, changed: when this one stays too, she is told.
    pub(super) fn may_be_another(&self) -> bool {
        self.unclear || self.alike
    }
}

/// Where each file that is not at its place on one side is now.
#[derive(Debug, Default)]
struct Moves {
    to: BTreeMap<String, String>,
    unclear: BTreeSet<String>,
    alike: BTreeSet<String>,
}

fn work_of(path: &str) -> &str {
    path.split_once('/').map_or("", |(work, _)| work)
}

/// The paths inside `work`, by what follows its folder.
fn in_work<'a>(paths: &BTreeSet<&'a str>, work: &str) -> BTreeMap<&'a str, &'a str> {
    paths
        .iter()
        .filter_map(|path| Some((path.strip_prefix(work)?.strip_prefix('/')?, *path)))
        .collect()
}

/// The pairs in which each of the two has no other candidate, and the ones on the left that do.
fn only_ones<'a>(
    left: &[&'a str],
    right: &[&'a str],
    fits: impl Fn(&str, &str) -> bool,
) -> (Vec<(&'a str, &'a str)>, BTreeSet<&'a str>) {
    let found: Vec<(&str, &str)> = left
        .iter()
        .flat_map(|from| right.iter().map(move |to| (*from, *to)))
        .filter(|(from, to)| fits(from, to))
        .collect();
    let (only, several): (Vec<_>, Vec<_>) = found
        .iter()
        .partition(|(from, to)| found.iter().filter(|(f, t)| f == from || t == to).count() == 1);
    (only, several.into_iter().map(|(from, _)| from).collect())
}

/// The works of these paths that have no file among `others`.
fn works_only_in<'a>(paths: &BTreeSet<&'a str>, others: &Files) -> Vec<&'a str> {
    let works: BTreeSet<&str> = paths.iter().map(|path| work_of(path)).collect();
    works
        .into_iter()
        .filter(|work| !work.is_empty() && !others.keys().any(|path| work_of(path) == *work))
        .collect()
}

/// The works whose folder has another name on this side, the old one and the new one: every file they had is gone, and a new folder
/// with the same name but for case or accents, or with most of its files and one byte for byte, is there.
pub(super) fn renamed_works(base: &Files, side: &Side<'_>) -> Vec<(String, String)> {
    let Search { gone, new, .. } = Search::new(base, side);
    let mut old = works_only_in(&gone, side.files);
    let mut now = works_only_in(&new, base);
    let known = side.known.iter();
    let known: Vec<(&str, &str)> = known
        .map(|(was, is)| (was.as_str(), is.as_str()))
        .filter(|(was, is)| old.contains(was) && now.contains(is))
        .collect();
    old.retain(|work| !known.iter().any(|(was, _)| was == work));
    now.retain(|work| !known.iter().any(|(_, is)| is == work));
    let (works, _) = only_ones(&old, &now, |old, now| {
        let (had, has) = (in_work(&gone, old), in_work(&new, now));
        let shared: Vec<(&str, &str)> = had
            .iter()
            .filter_map(|(rest, was)| Some((*was, *has.get(rest)?)))
            .collect();
        let same = |(was, is): &(&str, &str)| base.get(*was) == side.files.get(*is);
        normalize_name(old) == normalize_name(now)
            || (shared.len() * 2 >= had.len() && shared.iter().any(same))
    });
    let works = known.into_iter().chain(works);
    works
        .map(|(old, now)| (old.to_owned(), now.to_owned()))
        .collect()
}

/// The files of one side that are not where both had them, and the ones nobody had, while they are paired.
struct Search<'a> {
    gone: BTreeSet<&'a str>,
    new: BTreeSet<&'a str>,
    found: Moves,
}

impl<'a> Search<'a> {
    fn new(base: &'a Files, side: &Side<'a>) -> Self {
        Self {
            gone: base
                .keys()
                .map(String::as_str)
                .filter(|path| !side.files.contains_key(*path) && !(side.unknown)(path))
                .collect(),
            new: side
                .files
                .keys()
                .map(String::as_str)
                .filter(|path| !base.contains_key(*path))
                .collect(),
            found: Moves::default(),
        }
    }

    fn pair(&mut self, from: &str, to: &str) {
        self.gone.remove(from);
        self.new.remove(to);
        self.found.to.insert(from.to_owned(), to.to_owned());
    }

    /// Pairs what fits with only one other, and sets aside, as not clear, what fits with several.
    fn pair_by(&mut self, fits: impl Fn(&str, &str) -> bool) {
        let gone: Vec<&str> = self.gone.iter().copied().collect();
        let new: Vec<&str> = self.new.iter().copied().collect();
        let (pairs, several) = only_ones(&gone, &new, fits);
        for (from, to) in pairs {
            self.pair(from, to);
        }
        for from in several {
            self.gone.remove(from);
            self.found.unclear.insert(from.to_owned());
        }
    }
}

/// Finds again the files of `base` that are not at their place on `side`. `was` says what one of them held.
fn moves(base: &Files, side: &Side<'_>, was: &dyn Fn(&str) -> Option<String>) -> Moves {
    let mut search = Search::new(base, side);
    if search.gone.is_empty() || search.new.is_empty() {
        return search.found;
    }
    for (from, to) in side.known {
        if search.gone.contains(from.as_str()) && search.new.contains(to.as_str()) {
            search.pair(from, to);
        }
    }
    search.pair_by(|from, to| normalize_name(from) == normalize_name(to));
    search.pair_by(|from, to| base.get(from) == side.files.get(to));
    let texts = |paths: &BTreeSet<&str>, read: &dyn Fn(&str) -> Option<String>| {
        paths
            .iter()
            .filter(|path| path.ends_with(".md"))
            .filter_map(|path| Some(((*path).to_owned(), read(path)?)))
            .collect::<BTreeMap<String, String>>()
    };
    if search.gone.is_empty() || search.new.is_empty() {
        return search.found;
    }
    let (had, has) = (texts(&search.gone, was), texts(&search.new, side.text));
    search.pair_by(|from, to| {
        work_of(from) == work_of(to)
            && had
                .get(from)
                .zip(has.get(to))
                .is_some_and(|(had, has)| is_same_text(had, has))
    });
    let alike = |from: &str, had: &str| {
        let new = search.new.iter().filter(|to| work_of(to) == work_of(from));
        new.filter_map(|to| has.get(*to))
            .any(|has| shares_a_paragraph(had, has))
    };
    let gone = search
        .gone
        .iter()
        .filter_map(|from| had.get_key_value(*from));
    search.found.alike = gone
        .filter(|(from, had)| alike(from, had))
        .map(|(from, _)| from.clone())
        .collect();
    search.found
}

fn at(files: &Files, path: &str) -> Option<At> {
    files.get(path).map(|hash| At {
        path: path.to_owned(),
        hash: hash.clone(),
    })
}

/// Forgets the moves to a place where the other side holds another file: the two cannot be one.
fn drop_taken(moves: &mut Moves, other: &Files, others: &Moves) {
    let there: BTreeSet<String> = if moves.to.is_empty() {
        BTreeSet::new()
    } else {
        other.keys().map(|path| normalize_name(path)).collect()
    };
    let taken: Vec<String> = moves
        .to
        .iter()
        .filter(|(from, to)| {
            others.to.get(*from) != Some(to)
                && normalize_name(from) != normalize_name(to)
                && there.contains(&normalize_name(to))
        })
        .map(|(from, _)| from.clone())
        .collect();
    for from in taken {
        moves.to.remove(&from);
        moves.unclear.insert(from);
    }
}

/// Every file either side holds, or both held, as both know it.
pub(super) fn matched(
    base: &Files,
    phone: &Side<'_>,
    mac: &Side<'_>,
    was: &dyn Fn(&str) -> Option<String>,
) -> Vec<Item> {
    let (mut on_phone, mut on_mac) = (moves(base, phone, was), moves(base, mac, was));
    drop_taken(&mut on_phone, mac.files, &on_mac);
    drop_taken(&mut on_mac, phone.files, &on_phone);
    let mut seen: (BTreeSet<&str>, BTreeSet<&str>) = Default::default();
    let mut items = Vec::new();
    for (path, hash) in base {
        let place = |moves: &'_ Moves, files: &Files| {
            let now = moves.to.get(path).map_or(path.as_str(), String::as_str);
            at(files, now)
        };
        seen.0.extend(on_phone.to.get(path).map(String::as_str));
        seen.1.extend(on_mac.to.get(path).map(String::as_str));
        items.push(Item {
            base: Some(At {
                path: path.clone(),
                hash: hash.clone(),
            }),
            phone: place(&on_phone, phone.files),
            mac: place(&on_mac, mac.files),
            unclear: on_phone.unclear.contains(path) || on_mac.unclear.contains(path),
            alike: on_phone.alike.contains(path) || on_mac.alike.contains(path),
        });
    }
    let new = |files: &Files, seen: &BTreeSet<&str>| -> BTreeSet<String> {
        files
            .keys()
            .filter(|path| !base.contains_key(*path) && !seen.contains(path.as_str()))
            .cloned()
            .collect()
    };
    let mut paths = new(phone.files, &seen.0);
    paths.extend(new(mac.files, &seen.1));
    items.extend(paths.into_iter().map(|path| Item {
        base: None,
        phone: at(phone.files, &path).filter(|_| !seen.0.contains(path.as_str())),
        mac: at(mac.files, &path).filter(|_| !seen.1.contains(path.as_str())),
        unclear: false,
        alike: false,
    }));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files written as `path: text`; the hash of a file is its text.
    fn files(listed: &[(&str, &str)]) -> Files {
        listed
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    }

    const LONG: &str = "La farera sube la escalera con la lámpara apagada y cuenta los peldaños.";
    const EDITED: &str =
        "La farera sube la escalera con la lámpara apagada y cuenta los barcos perdidos.";
    const OTHER: &str = "Nora cierra el puesto del mercado antes de que empiece a llover fuerte.";

    /// Where each file of the base is on the phone and on the Mac.
    fn places(base: &Files, phone: &Files, mac: &Files) -> Vec<(String, String, String, bool)> {
        let known = |_: &str| false;
        let shown = |at: Option<At>| at.map_or_else(|| "-".to_owned(), |at| at.path);
        matched(
            base,
            &Side {
                files: phone,
                unknown: &known,
                text: &|path| phone.get(path).cloned(),
                known: &[],
            },
            &Side {
                files: mac,
                unknown: &known,
                text: &|path| mac.get(path).cloned(),
                known: &[],
            },
            &|path| base.get(path).cloned(),
        )
        .into_iter()
        .map(|item| {
            (
                shown(item.base),
                shown(item.phone),
                shown(item.mac),
                item.unclear,
            )
        })
        .collect()
    }

    fn row(base: &str, phone: &str, mac: &str, unclear: bool) -> (String, String, String, bool) {
        (base.to_owned(), phone.to_owned(), mac.to_owned(), unclear)
    }

    #[test]
    fn a_part_that_moved_is_found_by_its_bytes_and_a_changed_one_by_its_text() {
        let base = files(&[("w/a.md", LONG), ("w/b.md", OTHER)]);
        let phone = files(&[("w/arc/a.md", LONG), ("w/b.md", OTHER)]);
        let mac = files(&[("w/a.md", EDITED), ("w/b.md", OTHER)]);
        let expected = [
            row("w/a.md", "w/arc/a.md", "w/a.md", false),
            row("w/b.md", "w/b.md", "w/b.md", false),
        ];
        assert_eq!(places(&base, &phone, &mac), expected);
        let phone = files(&[("w/arc/a.md", EDITED), ("w/b.md", OTHER)]);
        assert_eq!(places(&base, &phone, &mac), expected);
    }

    #[test]
    fn two_that_could_be_it_are_not_paired_and_it_is_said() {
        let base = files(&[("w/a.md", LONG)]);
        let phone = files(&[("w/b.md", LONG), ("w/c.md", LONG)]);
        let mac = files(&[("w/a.md", EDITED)]);
        assert_eq!(
            places(&base, &phone, &mac),
            [
                row("w/a.md", "-", "w/a.md", true),
                row("-", "w/b.md", "-", false),
                row("-", "w/c.md", "-", false),
            ]
        );
    }

    #[test]
    fn across_works_only_the_same_bytes_are_the_same_file() {
        let base = files(&[("w/a.md", LONG), ("w/z.md", "z"), ("v/z.md", "y")]);
        let rest = [("w/z.md", "z"), ("v/z.md", "y")];
        let moved = |text| files(&[&[("v/a.md", text)], &rest[..]].concat());
        assert_eq!(
            places(&base, &moved(LONG), &base)[1],
            row("w/a.md", "v/a.md", "w/a.md", false)
        );
        assert_eq!(
            places(&base, &moved(EDITED), &base)[1],
            row("w/a.md", "-", "w/a.md", false)
        );
    }

    #[test]
    fn a_work_whose_folder_was_renamed_is_found_by_what_it_holds_or_by_its_name() {
        let base = files(&[("w/index.md", "title"), ("w/a.md", LONG), ("w/b.md", "")]);
        let renamed = |now: Files| {
            renamed_works(
                &base,
                &Side {
                    files: &now,
                    unknown: &|_| false,
                    text: &|_| None,
                    known: &[],
                },
            )
        };
        let pair = |to: &str| vec![("w".to_owned(), to.to_owned())];
        let faro = files(&[("faro/index.md", "title"), ("faro/a.md", EDITED)]);
        assert_eq!(renamed(faro), pair("faro"));
        assert_eq!(renamed(files(&[("W/a.md", EDITED)])), pair("W"));
        assert_eq!(renamed(files(&[("faro/a.md", EDITED)])), []);
        let two = files(&[
            ("faro/index.md", "title"),
            ("faro/a.md", LONG),
            ("isla/index.md", "title"),
            ("isla/a.md", LONG),
        ]);
        assert_eq!(renamed(two), [], "either could be it");
    }

    #[test]
    fn a_name_written_with_other_case_or_accents_is_the_same_file() {
        let base = files(&[("w/Marea.md", ""), ("w/cap\u{ed}tulo.md", "")]);
        let mac = files(&[("w/marea.md", ""), ("w/capi\u{301}tulo.md", "x")]);
        assert_eq!(
            places(&base, &base, &mac),
            [
                row("w/Marea.md", "w/Marea.md", "w/marea.md", false),
                row(
                    "w/cap\u{ed}tulo.md",
                    "w/cap\u{ed}tulo.md",
                    "w/capi\u{301}tulo.md",
                    false
                ),
            ]
        );
    }

    #[test]
    fn a_place_the_other_side_gave_to_another_file_is_not_taken() {
        let base = files(&[("w/a.md", LONG)]);
        let phone = files(&[("w/b.md", LONG)]);
        let mac = files(&[("w/a.md", EDITED), ("w/b.md", OTHER)]);
        assert_eq!(
            places(&base, &phone, &mac),
            [
                row("w/a.md", "-", "w/a.md", true),
                row("-", "w/b.md", "w/b.md", false),
            ]
        );
    }
}
