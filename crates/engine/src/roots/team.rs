//! What a root that goes to the team says of one that does not is left out of what the assistants
//! read: any entry of its header that refers to one, at any depth and under any key. A reference is
//! a link or a wikilink to its file, or a value that is as a whole its name, an alias or its file's
//! name. The file keeps it all, and in doubt an entry does not go.
//!
//! What the author writes in an open root is theirs and goes as it is, in its text and in a property
//! of free text: the mark keeps back a root, what refers to it and what was copied from it, not every
//! mention of its name.

use std::borrow::{Borrow, Cow};
use std::collections::BTreeSet;

use vivarium_core::{Data, RootHeader, read_front, split, write_front};

use super::{kept_back, kept_from_team, reference_path};
use crate::store::Directory;

/// The file of the root `id` without what its header says of roots kept from the team. A header that
/// cannot be read does not go at all.
pub(crate) fn for_the_team<'s>(work: &Directory, id: &str, source: &'s str) -> Cow<'s, str> {
    told_to_the_team(source, || Kept::read(work, id))
}

/// [`for_the_team`] of each of `files`, a file's id and its text, in their order: the roots kept back are read
/// once for all of them.
pub(crate) fn each_for_the_team<'a>(
    work: &'a Directory,
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<Cow<'a, str>> {
    let mut kept = Kept::read(work, "");
    let told = files.into_iter().map(|(id, source)| {
        kept.id = id;
        told_to_the_team(source, || &kept)
    });
    told.collect()
}

/// `source` as it goes to the team. `kept` is asked for only when there is a header to hold against it.
fn told_to_the_team<'s, 'k, K: Borrow<Kept<'k>>>(
    source: &'s str,
    kept: impl FnOnce() -> K,
) -> Cow<'s, str> {
    let parts = split(source);
    if parts.front.is_empty() {
        return Cow::Borrowed(source);
    }
    let Some(Data::Map(entries)) = read_front(parts.front) else {
        return Cow::Owned(format!("{}{}", parts.bom, parts.body));
    };
    let kept = kept();
    let kept = kept.borrow();
    let told = kept.entries(&entries);
    // A comment is not an entry: one that names them goes with the header written again.
    if told == entries && !kept.mentioned(parts.front) {
        return Cow::Borrowed(source);
    }
    Cow::Owned(format!("{}{}{}", parts.bom, write_front(&told), parts.body))
}

/// Whether `text`, said by the file `id`, is a reference to a root kept from the team.
pub(crate) fn speaks_of_kept(work: &Directory, id: &str, text: &str) -> bool {
    Kept::read(work, id).says(text)
}

/// Of `said`, each a file's id and words it says, the ids of the files whose words refer to a root
/// kept from the team. The roots are read once for all of them.
pub(crate) fn speaking_of_kept<'a>(
    work: &'a Directory,
    said: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> BTreeSet<String> {
    let mut kept = Kept::read(work, "");
    let mut found = BTreeSet::new();
    for (id, words) in said {
        kept.id = id;
        if kept.says(words) {
            found.insert(id.to_owned());
        }
    }
    found
}

/// Of `files`, each a file's id and its text, the ids of the ones whose header says anything of a
/// root kept from the team: what [`for_the_team`] would leave out, under any key.
pub(crate) fn headers_speaking_of_kept<'a>(
    work: &'a Directory,
    files: impl IntoIterator<Item = (&'a str, String)>,
) -> BTreeSet<String> {
    let mut kept = Kept::read(work, "");
    let mut found = BTreeSet::new();
    for (id, source) in files {
        kept.id = id;
        if let Some(Data::Map(entries)) = read_front(split(&source).front)
            && kept.entries(&entries) != entries
        {
            found.insert(id.to_owned());
        }
    }
    found
}

/// The roots kept from the team, seen from the root that is read.
struct Kept<'a> {
    work: &'a Directory,
    id: &'a str,
    /// Their names, their aliases and the names of their files without `.md`, lower case.
    names: Vec<String>,
}

impl<'a> Kept<'a> {
    fn read(work: &'a Directory, id: &'a str) -> Self {
        let mut names = Vec::new();
        for (path, name) in kept_back(work) {
            names.extend(called(work, &path));
            names.push(name);
        }
        names.retain(|name| !name.trim().is_empty());
        Self {
            work,
            id,
            names: names.iter().map(|name| name.to_lowercase()).collect(),
        }
    }

    fn mentioned(&self, front: &str) -> bool {
        let front = front.to_lowercase();
        self.names.iter().any(|name| front.contains(name.as_str()))
    }

    /// The entries of a header without the ones that refer to a kept root.
    fn entries(&self, entries: &[(String, Data)]) -> Vec<(String, Data)> {
        entries
            .iter()
            .filter_map(|(key, value)| {
                // Its own name and kind stay, even when a kept root has the same ones.
                if key == "title" || key == "type" {
                    let text = value.word().unwrap_or_default();
                    return (!self.links(&text)).then(|| (key.clone(), value.clone()));
                }
                let value = self.told(value)?;
                (!self.says(key)).then(|| (key.clone(), value))
            })
            .collect()
    }

    /// A value without its references: none when the whole of it goes. A list loses the items that
    /// refer, and goes when none is left; a mapping goes as soon as one of its parts does.
    fn told(&self, data: &Data) -> Option<Data> {
        match data {
            Data::Text(text) => (!self.says(text)).then(|| data.clone()),
            Data::List(items) => {
                let told: Vec<Data> = items.iter().filter_map(|item| self.told(item)).collect();
                (items.is_empty() || !told.is_empty()).then_some(Data::List(told))
            }
            Data::Map(entries) => entries
                .iter()
                .map(|(key, value)| {
                    let value = self.part(value)?;
                    (!self.says(key)).then(|| (key.clone(), value))
                })
                .collect::<Option<Vec<_>>>()
                .map(Data::Map),
            _ => Some(data.clone()),
        }
    }

    /// A value inside a mapping. A list of plain references that loses one takes the mapping with
    /// it, whose other words may speak of it; a list of mappings only loses the ones that refer.
    fn part(&self, data: &Data) -> Option<Data> {
        let told = self.told(data)?;
        let Data::List(items) = data else {
            return Some(told);
        };
        let plain = !items.iter().any(|item| matches!(item, Data::Map(_)));
        (!plain || told == *data).then_some(told)
    }

    /// Whether a value refers to a kept root.
    fn says(&self, text: &str) -> bool {
        self.is_called(text) || self.links(text) || self.wikilinks(text)
    }

    fn is_called(&self, text: &str) -> bool {
        let bare = text.trim().trim_matches(['[', ']', '"', '\'']);
        self.names.contains(&bare.to_lowercase())
    }

    /// `[[target]]` or `[[target|label]]`, where the target is what it is called or a path to it.
    fn wikilinks(&self, text: &str) -> bool {
        let inside = text.split("[[").skip(1);
        let mut links = inside.filter_map(|rest| rest.split_once("]]"));
        links.any(|(link, _)| {
            let target = link.split(['|', '#']).next().unwrap_or(link).trim();
            let path = target.contains('/') && !target.to_lowercase().ends_with(".md");
            self.is_called(target) || (path && self.refers(&format!("{target}.md")))
        })
    }

    fn links(&self, text: &str) -> bool {
        let edge = |c: char| c.is_whitespace() || "()[]<>\"',;|".contains(c);
        text.split(edge).any(|word| self.refers(word))
    }

    /// Whether a word is a reference to a root kept back, or to a file that cannot be told apart
    /// from one: a path that leaves the work.
    fn refers(&self, word: &str) -> bool {
        let path = word.split('#').next().unwrap_or(word);
        let path = path.trim_end_matches(['.', ':']);
        if path.contains("://") || !path.to_lowercase().ends_with(".md") {
            return false;
        }
        reference_path(self.id, path).is_none_or(|target| {
            target.to_str().is_none_or(|target| {
                target.starts_with("roots/") && kept_from_team(self.work, target)
            })
        })
    }
}

/// The other ways a root is written: its aliases and the name of its file.
fn called(work: &Directory, path: &str) -> Vec<String> {
    let file = path.rsplit('/').next().unwrap_or(path);
    let mut called = vec![file.trim_end_matches(".md").to_owned()];
    let source = work.read(std::path::Path::new(path)).ok();
    let source = source.and_then(|bytes| String::from_utf8(bytes).ok());
    let header = source
        .as_deref()
        .and_then(|source| RootHeader::read(split(source).front));
    called.extend(header.map(|header| header.aliases()).unwrap_or_default());
    called
}
