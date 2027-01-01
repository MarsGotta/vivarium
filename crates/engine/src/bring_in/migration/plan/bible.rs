//! What a file of the bible is: each file, and each section of a cast file, with what it becomes and why.

use vivarium_core::{
    Kit, Marker, Row, Section, Span, front_field, heading, rows_of as table_rows, section_marker,
    sections, type_of,
};

use super::graph::root_kind;
use super::relations::{guess_pair, known_characters, name_listed, relation_sections};
use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::scan::{Found, Role, Scan};
use crate::bring_in::migration::view::BibleKind;
use crate::kit;

fn stem(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let name = name.strip_suffix(".md").unwrap_or(name);
    name.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '_')
        .to_owned()
}

fn kind_named(word: &str) -> BibleKind {
    match word {
        "cast" => BibleKind::Cast,
        "place" => BibleKind::Place,
        "reference" => BibleKind::Reference,
        "seed" => BibleKind::Seed,
        "outline" => BibleKind::Outline,
        "archive" => BibleKind::Archive,
        _ => BibleKind::Character,
    }
}

/// What a file of the bible is before the author says: by its role, then by the words of the kit in its
/// name and in the type its front matter gives it, and else a profile.
pub(crate) fn default_kind(found: &Found, kit: &Kit) -> BibleKind {
    if let Some(kind) = found
        .labels
        .kind
        .as_deref()
        .and_then(|word| kind_of_word(word, kit))
    {
        return kind;
    }
    match found.role {
        Role::Relationships => return BibleKind::Relationship,
        Role::Secrets => return BibleKind::Secret,
        _ => {}
    }
    let name = stem(&found.rel).to_lowercase();
    let kind = found
        .text
        .as_deref()
        .and_then(type_of)
        .unwrap_or_default()
        .to_lowercase();
    kit.bring_in
        .bible_hints
        .iter()
        .find(|hint| {
            hint.words.iter().any(|word| {
                let word = word.to_lowercase();
                name.contains(&word) || kind.contains(&word)
            })
        })
        .map_or(BibleKind::Character, |hint| kind_named(&hint.kind))
}

fn is_bible(found: &Found) -> bool {
    matches!(
        found.role,
        Role::Character | Role::Relationships | Role::Secrets | Role::Labelled
    )
}

/// A word without accents or case, which is how the author's words are compared.
pub(crate) fn fold(word: &str) -> String {
    vivarium_core::keeping_enye(word)
}

/// What the author's `tipo` word says a file is, in the words of the kit: `personaje`, `lugar`,
/// `relación`... A word the kit does not know says nothing.
pub(crate) fn kind_of_word(word: &str, kit: &Kit) -> Option<BibleKind> {
    let word = fold(word);
    kit.bring_in
        .graph_types
        .iter()
        .find(|graph| graph.words.iter().any(|known| fold(known) == word))
        .and_then(|graph| graph.root.as_deref())
        .map(root_kind)
}

/// What a file of the bible is, by the author's word or else by default.
pub(crate) fn kind_of(found: &Found, record: &Record, kit: &Kit) -> BibleKind {
    record
        .kind(&format!("bible:{}", found.rel))
        .unwrap_or_else(|| default_kind(found, kit))
}

/// The sections of a cast file: one level-two heading each, and then each section below them that the
/// author labelled herself. A labelled section inside another is its own, and is not part of the one it is
/// in: the section that holds it ends where it begins.
pub(super) fn cast_sections(found: &Found) -> Vec<Section> {
    let Some(text) = found.text.as_deref() else {
        return Vec::new();
    };
    let all = sections(text, 0);
    let labelled = |section: &Section| section_marker(text, section).is_some();
    let nested_in = |outer: &Section| -> Vec<&Section> {
        all.iter()
            .filter(|inner| {
                inner.depth > outer.depth
                    && inner.heading.0 >= outer.body.0
                    && inner.heading.1 <= outer.body.1
                    && labelled(inner)
            })
            .collect()
    };
    let cut = |section: &Section| {
        let end = nested_in(section)
            .iter()
            .map(|inner| inner.heading.0)
            .min()
            .unwrap_or(section.body.1);
        Section {
            body: (section.body.0, end),
            ..section.clone()
        }
    };
    let top = all.iter().filter(|section| section.depth == 2).map(cut);
    let below = all
        .iter()
        .filter(|section| {
            section.depth > 2
                && labelled(section)
                && all
                    .iter()
                    .any(|outer| outer.depth == 2 && nested_in(outer).contains(section))
        })
        .map(cut);
    top.chain(below).collect()
}

/// Whether some file of the bible needs the author's word on what it is.
pub(crate) fn bible_needed(scan: &Scan, kit: &Kit) -> bool {
    bible_items(scan, &Record::default(), kit)
        .iter()
        .any(|item| {
            !matches!(
                item.kind,
                BibleKind::Character | BibleKind::Relationship | BibleKind::Secret
            )
        })
}

/// Where the kind of an item came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Said {
    /// Nothing says it but the files' own shape, or the author's word in the proposal.
    Default,
    /// The author's label.
    Label,
    /// A rule that reads the names: a pair of known characters is a relationship.
    Guess,
    /// A name that lists known characters («Mollie y Lev», «Celine, Kelly y Bella»): it is never a person.
    Listed,
}

/// A file of the bible, or a section of a cast file, with what it becomes.
#[derive(Debug, Clone)]
pub(crate) struct BibleItem {
    /// Identifies it, for the author's choice and correction.
    pub(crate) id: String,
    /// The file, relative to the folder.
    pub(crate) file: String,
    /// Its name: the heading of the file, or the title of the section.
    pub(crate) title: String,
    pub(crate) kind: BibleKind,
    /// For a section, its body in the file.
    pub(crate) body: Option<Span>,
    pub(crate) section: bool,
    /// For a relationship, the two names it is between.
    pub(crate) between: Vec<String>,
    /// For a secret, who knows it and who does not, as the author named them.
    pub(crate) know: Vec<String>,
    pub(crate) not_know: Vec<String>,
    /// The other names it answers to.
    pub(crate) aliases: Vec<String>,
    /// The links it declares to other roots, each one «Name: label».
    pub(crate) bonds: Vec<String>,
    /// For a character made of a row of a table or a bullet, what the row says.
    pub(crate) row: Option<Row>,
    pub(crate) said: Said,
    /// The root type the author's label asks for when the kit declares it («Arc»), instead of a reference.
    pub(crate) root: Option<String>,
    /// The word of the label whose type the kit does not declare: it comes in as a reference.
    pub(crate) fallback: Option<String>,
}

/// The types some labels ask for, by word: the root type, and the word as the author sees it.
pub(super) const LABEL_ROOTS: [(&str, &str, &str); 3] = [
    ("arco", "Arc", "Arco"),
    ("grupo", "Group", "Grupo"),
    ("motivo", "Motif", "Motivo"),
];

/// The root type a label word asks for, and the word when the work's kit has no such type.
pub(super) fn label_root(word: &str, kit: &Kit) -> (Option<String>, Option<String>) {
    let word = fold(word);
    let Some((_, root, shown)) = LABEL_ROOTS.iter().find(|(known, _, _)| *known == word) else {
        return (None, None);
    };
    let declared = kit::kit_data(&kit.id)
        .is_some_and(|data| data.root_types.iter().any(|kind| kind.id == *root));
    if declared {
        (Some((*root).to_owned()), None)
    } else {
        (None, Some((*shown).to_owned()))
    }
}

impl BibleItem {
    /// The id its name is corrected by.
    pub(crate) fn name_id(&self) -> String {
        if self.kind == BibleKind::Character {
            self.id.replacen("bible:", "characters:", 1)
        } else {
            self.id.clone()
        }
    }

    /// Whether the relationship or secret is made here, from what the files say, and not proposed by
    /// the AI from a file that holds many.
    pub(crate) fn makes_its_own(&self) -> bool {
        matches!(self.kind, BibleKind::Relationship | BibleKind::Secret)
            && (self.said != Said::Default || !self.between.is_empty() || !self.know.is_empty())
    }
}

pub(super) fn trimmed(text: &str, (from, to): Span) -> Span {
    let slice = &text[from..to];
    let start = from + (slice.len() - slice.trim_start().len());
    let end = (start + slice.trim().len()).max(start);
    (start, end)
}

fn file_item(found: &Found, kind: BibleKind, kit: &Kit) -> BibleItem {
    let (root, fallback) = found
        .labels
        .kind
        .as_deref()
        .map_or((None, None), |word| label_root(word, kit));
    let text = found.text.as_deref().unwrap_or_default();
    BibleItem {
        id: format!("bible:{}", found.rel),
        file: found.rel.clone(),
        // The name the file gives itself: its `title:`, else its first heading, else its file name.
        title: front_field(text, "title")
            .or_else(|| heading(text))
            .unwrap_or_else(|| stem(&found.rel)),
        kind,
        body: None,
        section: false,
        between: found.labels.between.clone(),
        know: found.labels.know.clone(),
        not_know: found.labels.not_know.clone(),
        aliases: found.labels.aliases.clone(),
        bonds: found.labels.bonds_with(&kit.bring_in.link_labels),
        row: None,
        said: if found.labels.kind.is_some() {
            Said::Label
        } else {
            Said::Default
        },
        root,
        fallback,
    }
}

/// The items a section of a cast file makes: one, or one for each row when the author marked it as
/// characters.
fn section_items(found: &Found, n: usize, section: &Section, record: &Record) -> Vec<BibleItem> {
    let text = found.text.as_deref().unwrap_or_default();
    let id = format!("bible:{}#{n}", found.rel);
    let item = |kind, said, between: Vec<String>| BibleItem {
        id: id.clone(),
        file: found.rel.clone(),
        title: section.title.clone(),
        kind,
        body: Some(trimmed(text, section.body)),
        section: true,
        between,
        know: Vec::new(),
        not_know: Vec::new(),
        aliases: Vec::new(),
        bonds: Vec::new(),
        row: None,
        said,
        root: None,
        fallback: None,
    };
    let marker = section_marker(text, section);
    if let Some(chosen) = record.kind(&id) {
        return vec![item(chosen, Said::Default, Vec::new())];
    }
    match marker {
        Some(Marker::Characters) => table_rows(text, section.body.0, section.body.1)
            .into_iter()
            .enumerate()
            .map(|(r, row)| {
                let id = format!("{id}.{r}");
                BibleItem {
                    kind: record.kind(&id).unwrap_or(BibleKind::Character),
                    id,
                    title: row.name.clone(),
                    body: None,
                    row: Some(row),
                    said: Said::Label,
                    ..item(BibleKind::Character, Said::Label, Vec::new())
                }
            })
            .collect(),
        Some(Marker::Reference) => vec![item(BibleKind::Reference, Said::Label, Vec::new())],
        Some(Marker::Ignore) => vec![item(BibleKind::Archive, Said::Label, Vec::new())],
        Some(Marker::Relation(members)) => {
            vec![item(BibleKind::Relationship, Said::Label, members)]
        }
        _ => vec![item(BibleKind::Character, Said::Default, Vec::new())],
    }
}

/// Every file of the bible and every section of a cast file, with what the author chose each to be.
/// What a label says wins over what the names guess, and the author's choice in the proposal wins over both.
pub(crate) fn bible_items(scan: &Scan, record: &Record, kit: &Kit) -> Vec<BibleItem> {
    let mut out = Vec::new();
    for found in scan.files.iter().filter(|found| is_bible(found)) {
        let chosen = record.kind(&format!("bible:{}", found.rel));
        let kind = chosen.unwrap_or_else(|| default_kind(found, kit));
        let mut item = file_item(found, kind, kit);
        if chosen.is_some() {
            item.said = Said::Default;
        }
        out.push(item);
        if kind != BibleKind::Cast {
            continue;
        }
        let text = found.text.as_deref().unwrap_or_default();
        for (n, section) in cast_sections(found).into_iter().enumerate() {
            let _ = text;
            out.extend(section_items(found, n, &section, record));
        }
    }
    let known = known_characters(scan, record, kit, &out);
    for item in &mut out {
        guess_pair(item, record, &known);
        name_listed(item, record, &known);
    }
    let more = relation_sections(scan, record, kit, &mut out, &known);
    out.extend(more);
    out
}

/// Whether a section is about the document itself, as the kit says: it stays in the archived file.
pub(super) fn is_document_section(title: &str, kit: &Kit) -> bool {
    let title = fold(title);
    kit.bring_in
        .document_sections
        .iter()
        .any(|word| title.starts_with(&fold(word)))
}

/// Whether a section says who knows what: its table is made of notebook entries, one for each row.
pub(crate) fn is_knowledge_section(title: &str, kit: &Kit) -> bool {
    let title = fold(title);
    kit.bring_in
        .knowledge_sections
        .iter()
        .any(|word| title.starts_with(&fold(word)))
}

/// The profiles that become character roots: a file that is one profile, or a section of a cast.
pub(crate) fn profiles(scan: &Scan, record: &Record, kit: &Kit) -> Vec<BibleItem> {
    bible_items(scan, record, kit)
        .into_iter()
        .filter(|item| item.kind == BibleKind::Character)
        .collect()
}

/// What a row of a table says of a character, as the text of its root: each column with its name.
pub(crate) fn row_text(row: &Row) -> String {
    row.fields
        .iter()
        .map(|(column, value)| format!("**{column}.** {value}"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(crate) fn character_name(item: &BibleItem, record: &Record) -> String {
    record.name_of(&item.name_id(), &record.name_of(&item.id, &item.title))
}
