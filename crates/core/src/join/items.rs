//! A key of the front matter that lists named things (properties, connections, sources), joined thing by thing: two changes to two of
//! them join, and only the one both changed is for the author to choose.

use super::{Piece, both, lines_of, pick};

/// The keys an item of a list is known by, the first it has.
const NAMES: [&str; 3] = ["name", "with", "id"];

/// The list under a key: the key's own line and each item with its name.
struct List<'a> {
    head: &'a str,
    items: Vec<(String, String)>,
}

/// Joins the three texts of one key when each is a list of named items; none when one is something else.
pub(super) fn join([base, ours, theirs]: [&str; 3]) -> Option<Vec<Piece>> {
    let (base, ours, theirs) = (read(base)?, read(ours)?, read(theirs)?);
    let head = pick(base.head, ours.head, theirs.head)?;
    let mut out = vec![Piece::Same(head.to_owned())];
    for name in super::front::order(&base.names(), &ours.names(), &theirs.names()) {
        let (b, o, t) = (base.item(name), ours.item(name), theirs.item(name));
        out.push(match pick(b, o, t) {
            Some(text) => Piece::Same(text.to_owned()),
            None => both(b.to_owned(), o.to_owned(), t.to_owned()),
        });
    }
    Some(out)
}

impl List<'_> {
    fn names(&self) -> Vec<&str> {
        self.items.iter().map(|(name, _)| name.as_str()).collect()
    }

    fn item(&self, name: &str) -> &str {
        self.items
            .iter()
            .find(|(known, _)| known == name)
            .map_or("", |(_, text)| text)
    }
}

/// The list a key holds; none when the key holds a value of its own, or an item has no name or shares it.
fn read(text: &str) -> Option<List<'_>> {
    let lines = lines_of(text);
    let (head, rest) = lines.split_first()?;
    if !head.trim_end().ends_with(':') {
        return None;
    }
    let dash = indent(rest.first()?);
    let mut items: Vec<String> = Vec::new();
    for line in rest {
        if indent(line) == dash && line.trim_start().starts_with("- ") {
            items.push((*line).to_owned());
        } else if indent(line) > dash || line.trim().is_empty() {
            items.last_mut()?.push_str(line);
        } else {
            return None;
        }
    }
    named(head, items)
}

fn named(head: &str, items: Vec<String>) -> Option<List<'_>> {
    let mut named: Vec<(String, String)> = Vec::new();
    for item in items {
        let name = name_of(&item)?;
        if named.iter().any(|(known, _)| *known == name) {
            return None;
        }
        named.push((name, item));
    }
    Some(List { head, items: named })
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// What an item is called: the value of the first naming key among its own, not those nested below.
fn name_of(item: &str) -> Option<String> {
    let own = indent(item) + 2;
    let keys: Vec<(&str, &str)> = item
        .lines()
        .enumerate()
        .filter(|(at, line)| *at == 0 || indent(line) == own)
        .filter_map(|(_, line)| line.trim_start().trim_start_matches("- ").split_once(':'))
        .collect();
    NAMES.iter().find_map(|wanted| {
        let found = keys.iter().find(|(key, _)| key.trim() == *wanted)?;
        let value = found.1.trim().trim_matches(['"', '\'']);
        (!value.is_empty()).then(|| format!("{wanted}:{}", value.to_lowercase()))
    })
}
