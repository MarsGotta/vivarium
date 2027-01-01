//! The caps the author writes: the Markdown file that holds them, read and rewritten by sections.

use crate::base::letters::bare;
use crate::language::style::Dialect;

/// The heading of the section that holds the caps every work shares.
pub const EVERYWHERE: &str = "Todas mis obras";

/// A trait the author wants to see who it is given to, and the words that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitSpec {
    /// How the author names it.
    pub name: String,
    /// The words and phrases that attribute it.
    pub terms: Vec<String>,
}

/// The caps of one scope. Anything the author did not write is `None` or empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Caps {
    /// The most words a sentence has on average in one part.
    pub sentence_mean: Option<usize>,
    /// The most uses of «como» in one part.
    pub comparisons: Option<usize>,
    /// The most «y» in one sentence.
    pub chained: Option<usize>,
    /// Words and phrases that should not appear at all.
    pub forbidden: Vec<String>,
    /// Words and phrases with the most uses each in one part.
    pub limits: Vec<(String, usize)>,
    /// Traits to follow across the characters.
    pub traits: Vec<TraitSpec>,
    /// The dialect of the dialogue.
    pub dialect: Option<Dialect>,
}

impl Caps {
    /// The caps that apply when `over` is the work's own and `self` is the author's.
    #[must_use]
    pub fn with(&self, over: &Caps) -> Caps {
        let mut merged = self.clone();
        merged.sentence_mean = over.sentence_mean.or(merged.sentence_mean);
        merged.comparisons = over.comparisons.or(merged.comparisons);
        merged.chained = over.chained.or(merged.chained);
        merged.dialect = over.dialect.or(merged.dialect);
        for word in &over.forbidden {
            if !merged.forbidden.contains(word) {
                merged.forbidden.push(word.clone());
            }
        }
        for (word, most) in &over.limits {
            merged.limits.retain(|(known, _)| known != word);
            merged.limits.push((word.clone(), *most));
        }
        for item in &over.traits {
            merged.traits.retain(|known| known.name != item.name);
            merged.traits.push(item.clone());
        }
        merged
    }

    /// Whether nothing is capped, forbidden or followed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Caps::default()
    }
}

/// Reads the lines of one scope, `- Frase media: 18` and the like: the caps they say, and the lines
/// that say none, so that one of them does not turn the others off and is never silently dropped.
#[must_use]
pub fn parse_caps(body: &str) -> (Caps, Vec<String>) {
    let mut caps = Caps::default();
    let mut unread = Vec::new();
    for raw in uncommented(body).lines() {
        let line = raw.trim().trim_start_matches(['-', '*']).trim();
        if line.is_empty() || line.starts_with("<!--") {
            continue;
        }
        if apply_line(&mut caps, line).is_none() {
            unread.push(line.to_owned());
        }
    }
    (caps, unread)
}

/// The text without its comments, which may run over several lines. One left open takes only its line.
fn uncommented(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some((before, after)) = rest.split_once("<!--") {
        let Some((_, tail)) = after.split_once("-->") else {
            break;
        };
        out.push_str(before);
        rest = tail;
    }
    out + rest
}

/// Reads one `key: value` line into the caps; `None` when it is not a cap or its value is not readable.
fn apply_line(caps: &mut Caps, line: &str) -> Option<()> {
    let (key, value) = line.split_once(':')?;
    let value = value.trim();
    let key = bare(key.trim());
    match key.as_str() {
        "frase media" | "comparaciones" | "y encadenadas" => {
            return apply_number(caps, &key, value);
        }
        "prohibido" => caps.forbidden.extend(list(value)),
        "limite" => caps.limits.push(limit_of(value)?),
        "rasgo" => caps.traits.push(trait_of(value)?),
        "dialecto" => caps.dialect = Some(Dialect::parse(value)?),
        _ => return None,
    }
    Some(())
}

fn apply_number(caps: &mut Caps, key: &str, value: &str) -> Option<()> {
    let number = Some(value.parse().ok()?);
    match key {
        "frase media" => caps.sentence_mean = number,
        "comparaciones" => caps.comparisons = number,
        _ => caps.chained = number,
    }
    Some(())
}

fn limit_of(value: &str) -> Option<(String, usize)> {
    let (word, most) = value.rsplit_once('=')?;
    let word = word.trim();
    (!word.is_empty()).then_some(())?;
    Some((word.to_owned(), most.trim().parse().ok()?))
}

fn trait_of(value: &str) -> Option<TraitSpec> {
    let (name, terms) = value.split_once('=')?;
    let terms = list(terms);
    (!name.trim().is_empty() && !terms.is_empty()).then_some(())?;
    Some(TraitSpec {
        name: name.trim().to_owned(),
        terms,
    })
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The file the caps start in: front matter, a title and the section for every work.
#[must_use]
pub fn new_caps_file() -> String {
    format!(
        "---\ntype: Style\n---\n\n# Topes\n\nLo que no quieres pasar al escribir. Una sección para todas tus obras y una por obra; la de la obra manda sobre la general.\n\n## {EVERYWHERE}\n"
    )
}

/// One `## ` section of the file: its title and the byte range of its body.
pub(crate) fn sections(file: &str) -> Vec<(String, std::ops::Range<usize>)> {
    let mut found: Vec<(String, usize, usize)> = Vec::new();
    let mut at = 0;
    for line in file.split_inclusive('\n') {
        let end = at + line.len();
        if let Some(title) = line.strip_prefix("## ") {
            if let Some(last) = found.last_mut() {
                last.2 = at;
            }
            found.push((title.trim().to_owned(), end, file.len()));
        }
        at = end;
    }
    found
        .into_iter()
        .map(|(title, start, end)| (title, start..end))
        .collect()
}

/// The lines the author wrote under the section of `scope` (`None` is every work), or nothing.
#[must_use]
pub fn scope_text(file: &str, scope: Option<&[&str]>) -> String {
    let titles = titles(scope);
    sections(file)
        .into_iter()
        .find(|(title, _)| titles.iter().any(|wanted| same(wanted, title)))
        .map(|(_, range)| file[range].trim().to_owned())
        .unwrap_or_default()
}

fn titles<'a>(scope: Option<&[&'a str]>) -> Vec<&'a str> {
    scope.map_or_else(|| vec![EVERYWHERE], <[&str]>::to_vec)
}

fn same(a: &str, b: &str) -> bool {
    bare(a) == bare(b)
}

/// The file with the section of the scope holding `body`, every other byte as it was. The section is
/// added at the end when the file has none; `title` is what a new section is called.
#[must_use]
pub fn with_scope(file: &str, scope: Option<&[&str]>, title: &str, body: &str) -> String {
    let titles = titles(scope);
    let body = body.trim();
    let Some((_, range)) = sections(file)
        .into_iter()
        .find(|(name, _)| titles.iter().any(|wanted| same(wanted, name)))
    else {
        let end = if body.is_empty() { "" } else { "\n" };
        return format!("{}\n\n## {title}\n{body}{end}", file.trim_end());
    };
    let (before, rest) = (&file[..range.start], &file[range.end..]);
    let held = &file[range];
    let next = match held.trim() {
        _ if body.is_empty() => String::new(),
        "" => {
            let start = if before.ends_with('\n') { "" } else { "\n" };
            let end = if rest.is_empty() { "\n" } else { "\n\n" };
            format!("{start}{body}{end}")
        }
        kept => held.replacen(kept, body, 1),
    };
    format!("{before}{next}{rest}")
}

/// The caps of a scope as the file holds them, ready to merge: `None` reads the shared section.
#[must_use]
pub fn caps_in(file: &str, scope: Option<&[&str]>) -> Caps {
    parse_caps(&scope_text(file, scope)).0
}
