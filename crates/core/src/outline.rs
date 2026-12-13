//! Reading an outline against the work's tree: which words of the outline name a branch, and what a
//! branch's own plan says in a few lines. Nothing here is written back: the links it finds are for
//! showing only, and the outline's text stays as the author wrote it.
//!
//! A reference is found by rule, never by guess:
//!
//! - a type's noun and a number («capítulo 12», «Episodio 4», «parte II», «parte (II)»);
//! - a number and its parts in parentheses («7 (II)», «10 (I y II)»), or a noun and a number with the
//!   part («capítulo 7 (II)»);
//! - a part said with what it sits in («Parte (II) del capítulo 7»);
//! - a branch's exact title, between quotes, or of two words or more when it stands alone.
//!
//! A reference that names no branch, or more than one, is left alone.

use unicode_segmentation::UnicodeSegmentation;

/// What the outline's reader needs to know of a branch to recognize it in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineNode {
    /// The noun of its type, as the author says it: «capítulo».
    pub noun: String,
    /// Its number, when its type numbers its nodes.
    pub number: Option<u32>,
    /// Whether its number counts the nodes beside it: a part is «II» only inside its chapter.
    pub by_siblings: bool,
    /// The title the author gave it.
    pub title: Option<String>,
    /// The index of the branch it sits in.
    pub parent: Option<usize>,
}

/// A stretch of the outline's text that names a branch, in UTF-16 code units of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutlineLink {
    /// Where the stretch starts.
    pub start: usize,
    /// Where it ends.
    pub end: usize,
    /// The index of the branch it names.
    pub target: usize,
}

/// The references in `text` that name one branch of `nodes`, in order and never overlapping.
#[must_use]
pub fn outline_links(text: &str, nodes: &[OutlineNode]) -> Vec<OutlineLink> {
    let reader = Reader::new(text, nodes);
    let mut links = Vec::new();
    let mut at = 0;
    while at < reader.chars.len() {
        match reader.hit(at) {
            Some(hit) => {
                links.push(OutlineLink {
                    start: reader.units[hit.start],
                    end: reader.units[hit.end],
                    target: hit.target,
                });
                at = hit.end;
            }
            None => at += 1,
        }
    }
    links
}

/// A reference found, in characters of the text.
struct Hit {
    start: usize,
    end: usize,
    target: usize,
}

struct Reader<'a> {
    chars: Vec<char>,
    /// Where each character starts in UTF-16 code units, and where the text ends.
    units: Vec<usize>,
    nodes: &'a [OutlineNode],
    /// The nouns of the nodes, longest first.
    nouns: Vec<String>,
}

impl<'a> Reader<'a> {
    fn new(text: &str, nodes: &'a [OutlineNode]) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut units = Vec::with_capacity(chars.len() + 1);
        let mut total = 0;
        for ch in &chars {
            units.push(total);
            total += ch.len_utf16();
        }
        units.push(total);
        let mut nouns: Vec<String> = nodes
            .iter()
            .filter(|node| node.number.is_some() && !node.noun.is_empty())
            .map(|node| node.noun.to_lowercase())
            .collect();
        nouns.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()).then(a.cmp(b)));
        nouns.dedup();
        Self {
            chars,
            units,
            nodes,
            nouns,
        }
    }

    fn hit(&self, at: usize) -> Option<Hit> {
        if at > 0 && self.chars[at - 1].is_alphanumeric() {
            return None;
        }
        self.by_noun(at)
            .or_else(|| self.by_number(at))
            .or_else(|| self.by_title(at))
    }

    fn is_word_at(&self, at: usize) -> bool {
        self.chars.get(at).is_some_and(|ch| ch.is_alphanumeric())
    }

    /// The end of `word` written at `at`, whatever its case.
    fn word(&self, at: usize, word: &str) -> Option<usize> {
        let mut end = at;
        for expected in word.chars() {
            let found = *self.chars.get(end)?;
            if !found.to_lowercase().eq(expected.to_lowercase()) {
                return None;
            }
            end += 1;
        }
        Some(end)
    }

    /// The end of the blanks at `at`, when there is at least one.
    fn blanks(&self, at: usize) -> Option<usize> {
        let end = (at..self.chars.len())
            .find(|&index| !self.chars[index].is_whitespace())
            .unwrap_or(self.chars.len());
        (end > at).then_some(end)
    }

    /// A number in digits or Roman numerals, with or without parentheses, and where it ends.
    fn numeral(&self, at: usize) -> Option<(u32, usize)> {
        let open = self.chars.get(at) == Some(&'(');
        let start = at + usize::from(open);
        let (number, end) = self.digits(start).or_else(|| self.roman(start))?;
        if open {
            return (self.chars.get(end) == Some(&')')).then_some((number, end + 1));
        }
        (!self.is_word_at(end)).then_some((number, end))
    }

    fn digits(&self, at: usize) -> Option<(u32, usize)> {
        let end = (at..self.chars.len())
            .find(|&index| !self.chars[index].is_ascii_digit())
            .unwrap_or(self.chars.len());
        let text: String = self.chars.get(at..end)?.iter().collect();
        (end > at).then_some((text.parse().ok()?, end))
    }

    fn roman(&self, at: usize) -> Option<(u32, usize)> {
        let end = (at..self.chars.len())
            .find(|&index| !matches!(self.chars[index], 'I' | 'V' | 'X' | 'L' | 'C'))
            .unwrap_or(self.chars.len());
        let text: String = self.chars.get(at..end)?.iter().collect();
        let number = roman_value(&text)?;
        (end > at).then_some((number, end))
    }

    fn matching(&self, noun: &str, number: u32) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&index| {
                let node = &self.nodes[index];
                node.number == Some(number) && node.noun.to_lowercase() == noun
            })
            .collect()
    }

    fn inside(&self, index: usize, outer: &[usize]) -> bool {
        let mut at = self.nodes[index].parent;
        while let Some(parent) = at {
            if outer.contains(&parent) {
                return true;
            }
            at = self.nodes[parent].parent;
        }
        false
    }

    /// The part of a chapter the numeral says, when the chapter is `head`.
    fn part_of(&self, head: usize, number: u32) -> Option<usize> {
        let found: Vec<usize> = (0..self.nodes.len())
            .filter(|&index| {
                let node = &self.nodes[index];
                node.parent == Some(head) && node.by_siblings && node.number == Some(number)
            })
            .collect();
        one(&found)
    }

    /// «capítulo 12», «parte (II)», «Parte (II) del capítulo 7», «capítulo 7 (II)».
    fn by_noun(&self, at: usize) -> Option<Hit> {
        self.nouns.iter().find_map(|noun| self.noun_at(at, noun))
    }

    fn noun_at(&self, at: usize, noun: &str) -> Option<Hit> {
        let after = self.word(at, noun)?;
        let (number, end) = self.numeral(self.blanks(after)?)?;
        let heads = self.matching(noun, number);
        if let Some((outer, outer_end)) = self.qualifier(end) {
            let inside: Vec<usize> = heads
                .into_iter()
                .filter(|&head| self.inside(head, &outer))
                .collect();
            return Some(Hit {
                start: at,
                end: outer_end,
                target: one(&inside)?,
            });
        }
        Some(self.with_part(at, end, one(&heads)?))
    }

    /// The reference to `head`, which goes on to the one part «(II)» names, or over the title that follows it.
    fn with_part(&self, at: usize, end: usize, head: usize) -> Hit {
        if let Some((parts, after)) = self.parts(end)
            && let [part] = parts.as_slice()
            && let Some(target) = self.part_of(head, *part)
        {
            return Hit {
                start: at,
                end: after,
                target,
            };
        }
        Hit {
            start: at,
            end: self.with_title(end, head),
            target: head,
        }
    }

    /// «del capítulo 7» or «de la parte (II)»: the branches the reference sits inside.
    fn qualifier(&self, at: usize) -> Option<(Vec<usize>, usize)> {
        let start = self.blanks(at)?;
        let after = self.word(start, "del").or_else(|| {
            self.word(start, "de la")
                .or_else(|| self.word(start, "de el"))
        })?;
        let from = self.blanks(after)?;
        self.nouns.iter().find_map(|noun| {
            let end = self.word(from, noun)?;
            let (number, end) = self.numeral(self.blanks(end)?)?;
            let found = self.matching(noun, number);
            (!found.is_empty()).then_some((found, end))
        })
    }

    /// «(II)» or «(I y II)», written after a chapter and beside its blank.
    fn parts(&self, at: usize) -> Option<(Vec<u32>, usize)> {
        let open = self.blanks(at)?;
        if self.chars.get(open) != Some(&'(') {
            return None;
        }
        let mut numbers = Vec::new();
        let mut cursor = open + 1;
        loop {
            let (number, end) = self.roman(cursor)?;
            numbers.push(number);
            cursor = end;
            if self.chars.get(cursor) == Some(&')') {
                return Some((numbers, cursor + 1));
            }
            cursor = self
                .word(self.blanks(cursor)?, "y")
                .and_then(|end| self.blanks(end))?;
        }
    }

    /// «7 (II)», «10 (I y II)»: a number that counts a chapter, and its parts.
    fn by_number(&self, at: usize) -> Option<Hit> {
        let (number, end) = self.digits(at)?;
        if self.is_word_at(end) {
            return None;
        }
        let (parts, last) = self.parts(end)?;
        let heads: Vec<usize> = (0..self.nodes.len())
            .filter(|&index| {
                let node = &self.nodes[index];
                node.number == Some(number)
                    && !node.by_siblings
                    && parts
                        .iter()
                        .all(|&part| self.part_of(index, part).is_some())
            })
            .collect();
        let head = one(&heads)?;
        let target = match parts.as_slice() {
            [part] => self.part_of(head, *part)?,
            _ => head,
        };
        Some(Hit {
            start: at,
            end: last,
            target,
        })
    }

    /// The end of what follows a reference to `target` when it goes on with its title: «Capítulo 4 · Santa Cecilia».
    fn with_title(&self, end: usize, target: usize) -> usize {
        let Some(title) = self.nodes[target].title.as_deref() else {
            return end;
        };
        let mut at = self.blanks(end).unwrap_or(end);
        if !matches!(self.chars.get(at), Some('·' | ':' | '–' | '—' | '-')) {
            return end;
        }
        at += 1;
        at = self.blanks(at).unwrap_or(at);
        match self.exact(at, title) {
            Some(after) if !self.is_word_at(after) => after,
            _ => end,
        }
    }

    fn exact(&self, at: usize, text: &str) -> Option<usize> {
        let mut end = at;
        for expected in text.chars() {
            if *self.chars.get(end)? != expected {
                return None;
            }
            end += 1;
        }
        Some(end)
    }

    /// A title between quotes, or one of two words or more standing alone.
    fn by_title(&self, at: usize) -> Option<Hit> {
        let quoted = match self.chars.get(at)? {
            '«' => Some('»'),
            '“' => Some('”'),
            '"' => Some('"'),
            _ => None,
        };
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(index, node)| self.titled(at, quoted, index, node))
            .max_by_key(|hit| hit.end - hit.start)
    }

    /// The reference at `at` to the branch `node` by its title, when only that branch has it.
    fn titled(
        &self,
        at: usize,
        quoted: Option<char>,
        index: usize,
        node: &OutlineNode,
    ) -> Option<Hit> {
        let title = node.title.as_deref().filter(|title| !title.is_empty())?;
        let (start, end) = match quoted {
            Some(close) => self.quoted(at, title, close)?,
            None => self.alone(at, title)?,
        };
        (self.same_title(title) == Some(index)).then_some(Hit {
            start,
            end,
            target: index,
        })
    }

    /// The branch that has `title`, when only one has it.
    fn same_title(&self, title: &str) -> Option<usize> {
        let found: Vec<usize> = (0..self.nodes.len())
            .filter(|&index| {
                self.nodes[index]
                    .title
                    .as_deref()
                    .is_some_and(|other| other.to_lowercase() == title.to_lowercase())
            })
            .collect();
        one(&found)
    }

    fn quoted(&self, at: usize, title: &str, close: char) -> Option<(usize, usize)> {
        let start = at + 1;
        let end = self.word(start, title)?;
        (self.chars.get(end) == Some(&close)).then_some((start, end))
    }

    fn alone(&self, at: usize, title: &str) -> Option<(usize, usize)> {
        if title.split_whitespace().count() < 2 {
            return None;
        }
        let end = self.exact(at, title)?;
        (!self.is_word_at(end)).then_some((at, end))
    }
}

fn one(found: &[usize]) -> Option<usize> {
    match found {
        [only] => Some(*only),
        _ => None,
    }
}

fn roman_value(text: &str) -> Option<u32> {
    let value = |ch: char| -> i64 {
        match ch {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            _ => 100,
        }
    };
    let digits: Vec<i64> = text.chars().map(value).collect();
    let mut total = 0_i64;
    for (at, &digit) in digits.iter().enumerate() {
        if digits.get(at + 1).is_some_and(|&next| next > digit) {
            total -= digit;
        } else {
            total += digit;
        }
    }
    let total = u32::try_from(total).ok().filter(|&total| total > 0)?;
    (crate::numerals::roman(total) == text).then_some(total)
}

/// How many characters of a plan a row of the outline's view quotes.
const EXCERPT: usize = 240;

/// The first lines of what a branch says about its plan, with Markdown's marks taken off: the text
/// under its first heading that names a plan when it has one, and its first lines when it has none.
#[must_use]
pub fn plan_excerpt(body: &str) -> Option<String> {
    let lines: Vec<&str> = body.lines().collect();
    let planned = lines.iter().position(|line| {
        heading_text(line).is_some_and(|text| text.to_lowercase().contains("plan"))
    });
    let from = planned.map_or(0, |at| at + 1);
    let mut excerpt = String::new();
    for line in &lines[from..] {
        let clean = plain(line);
        if clean.is_empty() {
            continue;
        }
        if !excerpt.is_empty() {
            excerpt.push(' ');
        }
        excerpt.push_str(&clean);
        if excerpt.chars().count() >= EXCERPT {
            break;
        }
    }
    let shortened = shorten(&excerpt, EXCERPT);
    (!shortened.is_empty()).then_some(shortened)
}

fn heading_text(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('#')?;
    Some(rest.trim_start_matches('#').trim())
}

/// A line of Markdown as the words it shows: no heading, no list marker, no emphasis and no link target.
fn plain(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.starts_with('#')
        || trimmed.starts_with('|')
        || trimmed
            .chars()
            .all(|ch| matches!(ch, '-' | '*' | '_' | ' '))
    {
        return String::new();
    }
    let item = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("> "))
        .unwrap_or(trimmed);
    let mut out = String::new();
    let mut rest = item;
    while let Some(open) = rest.find('[') {
        let linked = rest[open..]
            .find("](")
            .and_then(|mid| rest[open + mid..].find(')').map(|close| (mid, close)));
        let Some((mid, close)) = linked else { break };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..open + mid]);
        rest = &rest[open + mid + close + 1..];
    }
    out.push_str(rest);
    out.chars()
        .filter(|ch| !matches!(ch, '*' | '_' | '`'))
        .collect::<String>()
        .trim()
        .to_owned()
}

/// `text` cut at a word before `limit` characters, with an ellipsis when something was left out.
fn shorten(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let cut: String = text.chars().take(limit).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}…", cut[..at].trim_end_matches([',', ';', ':', '.', ' ']))
}

/// The words of a branch's prose, which the front matter does not count in.
#[must_use]
pub fn word_count(body: &str) -> u32 {
    u32::try_from(body.unicode_words().count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
