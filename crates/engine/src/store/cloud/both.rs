//! What two versions of one file come to when nobody is asked: the same rule for a join and for a name spelled two ways, one for
//! each kind of file. Where no one file can say both, the two stay, the second under a free name beside the first.

use unicode_segmentation::UnicodeSegmentation as _;
use vivarium_core::{compare_texts, split};

use super::free::NAME_MOST;
use super::questions::QuestionKind;
use super::{questions, union};

/// What both come to.
pub(super) enum Both {
    One(Vec<u8>),
    /// No one file says what both say.
    Apart,
}

/// The join of a file that holds records, a log or a JSON; none when the file holds none. A JSON that cannot be read is joined as
/// the text it is where a question may be asked about it, and keeps this device's where it may not.
pub(super) fn records(
    path: &str,
    [base, ours, theirs]: [Option<&[u8]>; 3],
    at: u32,
) -> Option<Option<Vec<u8>>> {
    let (ours, theirs) = (ours?, theirs?);
    if path.ends_with(".jsonl") {
        return Some(Some(union::lines(base, ours, theirs)));
    }
    if !path.ends_with(".json") {
        return None;
    }
    let joined = union::json(base, ours, theirs, at);
    let ask = joined.is_none() && questions::askable(path, QuestionKind::Passages);
    (!ask).then(|| Some(joined.unwrap_or_else(|| ours.to_vec())))
}

fn prose(bytes: &[u8]) -> Option<&str> {
    std::str::from_utf8(bytes)
        .ok()
        .filter(|text| !text.contains('\0'))
}

/// One file that says what both say, with nobody asked.
pub(super) fn said_by_both(path: &str, [ours, theirs]: [&[u8]; 2], at: u32) -> Both {
    if ours == theirs {
        return Both::One(ours.to_vec());
    }
    if let Some(joined) = records(path, [None, Some(ours), Some(theirs)], at) {
        // One that was left as this device's because it could not be read says nothing of the other.
        let read = path.ends_with(".jsonl") || union::json(None, ours, theirs, at).is_some();
        return joined.filter(|_| read).map_or(Both::Apart, Both::One);
    }
    let (Some(one), Some(other)) = (prose(ours), prose(theirs)) else {
        return Both::Apart;
    };
    if one.contains(other) {
        return Both::One(ours.to_vec());
    }
    if other.contains(one) {
        return Both::One(theirs.to_vec());
    }
    // The front matter holds one value of each key: two that differ would leave one out.
    if split(one).front != split(other).front {
        return Both::Apart;
    }
    Both::One(compare_texts(one, other).settled_both().into_bytes())
}

/// The start of `text` that fits in `most` bytes, cut between characters as she reads them.
pub(crate) fn fit(text: &str, most: usize) -> &str {
    let mut end = 0;
    for (at, grapheme) in text.grapheme_indices(true) {
        if at + grapheme.len() > most {
            break;
        }
        end = at + grapheme.len();
    }
    &text[..end]
}

/// The names to try for a second file beside the one at `path`, as the app numbers them: `name-2.ext`, `name-3.ext`.
pub(super) fn beside(path: &str) -> impl Iterator<Item = String> {
    let (folder, name) = path.rsplit_once('/').map_or(("", path), |(f, n)| (f, n));
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name, String::new()),
    };
    let folder = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    let extension = fit(&extension, NAME_MOST - "x-999".len()).to_owned();
    let stem = stem.to_owned();
    (2..1_000).map(move |number| {
        let end = format!("-{number}{extension}");
        format!("{folder}{}{end}", fit(&stem, NAME_MOST - end.len()))
    })
}
