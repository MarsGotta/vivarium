//! The inventory, the plan and the proposal's groups: everything the first three steps show, read from
//! the folder and from what Vivarium kept of it.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{
    Kit, Marker, Node, PartState, Row, Section, Span, StatusRow, after_heading, front_field,
    heading, is_iso_date, numbered, read_part, rows_of as table_rows, section_marker, sections,
    slug, split_manuscript, status_table, type_of, work_title,
};

use super::record::Record;
use super::scan::{Extra, ExtraKind, Found, Role, Scan, graph_root};
use super::view::{
    BibleKind, DraftFrom, GroupDecision, GroupKind, Inventory, ItemField, ItemFieldKind,
    MigrationGroup, MigrationItem, PlaceLevel, PlanHow, PlanKind, PlanRow,
};

pub(crate) fn inventory(scan: &Scan) -> Inventory {
    let count = |roles: &[Role]| {
        let found = scan
            .files
            .iter()
            .filter(|found| roles.contains(&found.role))
            .count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    Inventory {
        bible: count(&[
            Role::Character,
            Role::Relationships,
            Role::Secrets,
            Role::Graph,
        ]),
        manuscript: count(&[Role::Part, Role::Guide]),
        tone_and_skills: count(&[Role::Tone, Role::Skill]),
        unrecognized: scan
            .files
            .iter()
            .filter(|found| matches!(found.role, Role::Unrecognized | Role::Unreadable))
            .map(|found| found.rel.clone())
            .collect(),
    }
}

/// The title of the work: what the author chose, else the title the folder's own index gives, else the
/// folder's name.
pub(crate) fn title_of(scan: &Scan, record: &Record, folder: &str) -> String {
    record
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            scan.find("index.md")
                .and_then(|found| found.text.as_deref())
                .and_then(|text| front_field(text, "title"))
        })
        .unwrap_or_else(|| work_title(folder))
}

// ---------------------------------------------------------------------------------------------
// The bible: what each file is.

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
    word.to_lowercase()
        .replace(['á', 'à'], "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace(['ú', 'ü'], "u")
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
fn cast_sections(found: &Found) -> Vec<Section> {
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
const LABEL_ROOTS: [(&str, &str, &str); 3] = [
    ("arco", "Arc", "Arco"),
    ("grupo", "Group", "Grupo"),
    ("motivo", "Motif", "Motivo"),
];

/// The root type a label word asks for, and the word when the work's kit has no such type.
fn label_root(word: &str, kit: &Kit) -> (Option<String>, Option<String>) {
    let word = fold(word);
    let Some((_, root, shown)) = LABEL_ROOTS.iter().find(|(known, _, _)| *known == word) else {
        return (None, None);
    };
    let declared = crate::kit::kit_data(&kit.id)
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

fn trimmed(text: &str, (from, to): Span) -> Span {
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

/// The names the characters of the folder answer to, each one lower case: what the bible and the notes of
/// its graph call them, and what their labels add.
fn known_characters(
    scan: &Scan,
    record: &Record,
    kit: &Kit,
    items: &[BibleItem],
) -> Vec<Vec<String>> {
    let mut known: Vec<Vec<String>> = items
        .iter()
        .filter(|item| item.kind == BibleKind::Character && list_names(&item.title).len() < 2)
        .map(|item| {
            std::iter::once(character_name(item, record))
                .chain(item.aliases.iter().cloned())
                .map(|name| name.to_lowercase())
                .collect()
        })
        .collect();
    known.extend(
        graph_notes(scan, record, kit)
            .iter()
            .filter(|note| note.kind == BibleKind::Character)
            .map(|note| {
                std::iter::once(note.title.clone())
                    .chain(note.aliases.clone())
                    .map(|name| name.to_lowercase())
                    .collect()
            }),
    );
    // The same person in the bible and in a note of the graph is one character.
    let mut merged: Vec<Vec<String>> = Vec::new();
    for names in known {
        match merged
            .iter_mut()
            .find(|held| held.iter().any(|name| names.contains(name)))
        {
            Some(held) => held.extend(names),
            None => merged.push(names),
        }
    }
    merged
}

/// Whether a name stands for exactly one of the characters: it is one of the names of that character,
/// or the first name of it and of no other.
pub(crate) fn one_character(name: &str, known: &[Vec<String>]) -> Option<usize> {
    let name = name.trim().to_lowercase();
    let exact: Vec<usize> = (0..known.len())
        .filter(|&n| known[n].contains(&name))
        .collect();
    if let [one] = exact.as_slice() {
        return Some(*one);
    }
    if !exact.is_empty() {
        return None;
    }
    let first: Vec<usize> = (0..known.len())
        .filter(|&n| {
            known[n]
                .iter()
                .any(|full| full.split_whitespace().next() == Some(name.as_str()))
        })
        .collect();
    match first.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The names a text lists: separated by commas, semicolons, « y » or « e ». One name is a list of one.
pub(crate) fn list_names(text: &str) -> Vec<String> {
    text.split([',', ';'])
        .flat_map(|part| part.split(" y "))
        .flat_map(|part| part.split(" e "))
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty())
        .collect()
}

/// What a name that lists characters stands for.
pub(crate) enum Listed {
    /// Exactly two known characters, each named as written.
    Pair(String, String),
    /// Several names, at least two of them known characters.
    Group,
}

/// What a list of names stands for when it names known characters: the relationship between two, or a
/// group. `None` when it is one name, or names fewer than two characters the folder knows.
pub(crate) fn listed_characters(name: &str, known: &[Vec<String>]) -> Option<Listed> {
    let parts = list_names(name);
    if parts.len() < 2 {
        return None;
    }
    let found: Vec<Option<usize>> = parts
        .iter()
        .map(|part| one_character(part, known))
        .collect();
    let people: BTreeSet<usize> = found.iter().flatten().copied().collect();
    if people.len() < 2 {
        return None;
    }
    match (parts.as_slice(), found.as_slice()) {
        ([first, second], [Some(a), Some(b)]) if a != b => {
            Some(Listed::Pair(first.clone(), second.clone()))
        }
        _ => Some(Listed::Group),
    }
}

/// A profile or a section named «A y B» whose two names are known characters is the relationship between
/// them, unless the author or a label said otherwise.
fn guess_pair(item: &mut BibleItem, record: &Record, known: &[Vec<String>]) {
    if item.kind != BibleKind::Character
        || item.said != Said::Default
        || item.row.is_some()
        || record.kind(&item.id).is_some()
    {
        return;
    }
    if let Some(Listed::Pair(a, b)) = listed_characters(&item.title, known) {
        item.kind = BibleKind::Relationship;
        item.between = vec![a, b];
        item.said = Said::Guess;
    }
}

/// A row of a table the author marked as characters, or a section, that lists known characters is not a
/// person: two of them are the relationship between them (linked to the one that is already there), more
/// are not a person either, and the text stays in the file that is archived whole.
fn name_listed(item: &mut BibleItem, record: &Record, known: &[Vec<String>]) {
    if item.kind != BibleKind::Character || record.kind(&item.id).is_some() {
        return;
    }
    match listed_characters(&item.title, known) {
        Some(Listed::Pair(a, b)) => {
            item.kind = BibleKind::Relationship;
            item.between = vec![a, b];
            item.said = Said::Listed;
        }
        Some(Listed::Group) => {
            item.kind = if item.row.is_some() {
                BibleKind::Archive
            } else {
                BibleKind::Reference
            };
            item.said = Said::Listed;
        }
        None => {}
    }
}

/// The sections, below its level-two headings, of a file of relationships that name known characters, each one the relationship between
/// two of them, or a reference when there are more. A file with such sections is a cast from now on: its
/// sections become roots and the file is archived whole.
fn relation_sections(
    scan: &Scan,
    record: &Record,
    kit: &Kit,
    items: &mut [BibleItem],
    known: &[Vec<String>],
) -> Vec<BibleItem> {
    let mut made = Vec::new();
    for item in items.iter_mut() {
        let Some(found) = scan.find(&item.file) else {
            continue;
        };
        if item.section || item.kind != BibleKind::Relationship || item.makes_its_own() {
            continue;
        }
        let text = found.text.as_deref().unwrap_or_default();
        let all = sections(text, 0);
        // A file that keeps a relationship under each of its own level-two headings is the kind the author's
        // list of relationships is proposed from. One with pairs below its level-two headings is structured:
        // every section of it that says something becomes a root.
        let structured = all.iter().any(|section| {
            section.depth >= 3 && listed_characters(&section.title, known).is_some()
        });
        if !structured {
            continue;
        }
        let made_here: Vec<BibleItem> = all
            .iter()
            .enumerate()
            .filter(|(_, section)| section.depth >= 2)
            .filter(|(_, section)| !is_knowledge_section(&section.title, kit))
            .filter(|(_, section)| !is_document_section(&section.title, kit))
            .filter_map(|(n, section)| listed_section(found, n, &all, section, record, known))
            .collect();
        if !made_here.is_empty() {
            item.kind = BibleKind::Cast;
            made.extend(made_here);
        }
    }
    made
}

/// What a section is: the relationship between two known characters, or else a reference. A section whose own
/// text says nothing, because it only holds other sections, makes nothing.
fn listed_section(
    found: &Found,
    n: usize,
    all: &[Section],
    section: &Section,
    record: &Record,
    known: &[Vec<String>],
) -> Option<BibleItem> {
    let text = found.text.as_deref().unwrap_or_default();
    let own = own_body(section, all);
    if text[own.0..own.1].trim().is_empty() {
        return None;
    }
    let id = format!("bible:{}#{n}", found.rel);
    let (kind, between) = match listed_characters(&section.title, known) {
        Some(Listed::Pair(first, second)) => (BibleKind::Relationship, vec![first, second]),
        _ => (BibleKind::Reference, Vec::new()),
    };
    Some(BibleItem {
        kind: record.kind(&id).unwrap_or(kind),
        id,
        file: found.rel.clone(),
        title: section.title.clone(),
        body: Some(trimmed(text, own)),
        section: true,
        between,
        know: Vec::new(),
        not_know: Vec::new(),
        aliases: Vec::new(),
        bonds: Vec::new(),
        row: None,
        said: Said::Listed,
        root: None,
        fallback: None,
    })
}

/// What a section says itself: its text up to the first section inside it.
fn own_body(section: &Section, all: &[Section]) -> Span {
    let end = all
        .iter()
        .filter(|inner| inner.depth > section.depth && inner.heading.0 >= section.body.0)
        .filter(|inner| inner.heading.1 <= section.body.1)
        .map(|inner| inner.heading.0)
        .min()
        .unwrap_or(section.body.1);
    (section.body.0, end)
}

/// Whether a section is about the document itself, as the kit says: it stays in the archived file.
fn is_document_section(title: &str, kit: &Kit) -> bool {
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

// ---------------------------------------------------------------------------------------------
// The generated graph: typed notes.

/// A typed note of a graph generated from the work.
#[derive(Debug, Clone)]
pub(crate) struct GraphNote {
    pub(crate) rel: String,
    pub(crate) title: String,
    pub(crate) description: String,
    /// The type its front matter gives it, which is what the author decides by.
    pub(crate) bucket: String,
    pub(crate) kind: BibleKind,
    /// The other names it answers to: the name its file has, when it is another name of the same thing,
    /// and the `alias` the author gave it.
    pub(crate) aliases: Vec<String>,
    /// The links it declares to other roots, each one «Name: label».
    pub(crate) bonds: Vec<String>,
    /// The notes it links to, relative to the folder.
    pub(crate) links: Vec<String>,
    /// Whether it is typed as an arc or sits in a folder of arcs: it is a character's arc when its title
    /// names one character.
    pub(crate) arc: bool,
}

pub(crate) fn bucket_id(bucket: &str) -> String {
    format!("graph:{}", bucket.to_lowercase())
}

fn root_kind(root: &str) -> BibleKind {
    match root {
        "Character" => BibleKind::Character,
        "Place" => BibleKind::Place,
        "Object" => BibleKind::Object,
        "Relationship" => BibleKind::Relationship,
        "Secret" => BibleKind::Secret,
        _ => BibleKind::Reference,
    }
}

fn links_of(text: &str, rel: &str) -> Vec<String> {
    let dir: Vec<&str> = rel.split('/').collect();
    let dir = &dir[..dir.len() - 1];
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let Some(end) = after.find(')') else { break };
        let target = after[..end].split('#').next().unwrap_or_default();
        rest = &after[end..];
        if target.is_empty() || target.contains("://") {
            continue;
        }
        let mut parts: Vec<&str> = dir.to_vec();
        for part in target.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    parts.pop();
                }
                other => parts.push(other),
            }
        }
        out.push(parts.join("/"));
    }
    out
}

/// The names a note answers to: its file's name and the aliases the author gave it, each once and none
/// that is its own title.
fn aliases_of(stem: Option<String>, labelled: &[String], title: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in stem.iter().chain(labelled) {
        let said = name.to_lowercase();
        if said != title.to_lowercase() && !out.iter().any(|held| held.to_lowercase() == said) {
            out.push(name.clone());
        }
    }
    out
}

/// The notes of a generated graph the kit maps to roots, with what the author chose for each type.
pub(crate) fn graph_notes(scan: &Scan, record: &Record, kit: &Kit) -> Vec<GraphNote> {
    scan.of(Role::Graph)
        .filter_map(|found| {
            let text = found.text.as_deref()?;
            let bucket = type_of(text)?;
            let root = graph_root(text, kit)?;
            let kind = record
                .kind(&bucket_id(&bucket))
                .unwrap_or_else(|| root_kind(&root));
            let file_stem = found
                .rel
                .rsplit('/')
                .next()
                .and_then(|name| name.strip_suffix(".md"))
                .unwrap_or_default()
                .to_owned();
            let title = front_field(text, "title")
                .or_else(|| heading(text))
                .unwrap_or_else(|| file_stem.clone());
            let stem_alias =
                (slug(&file_stem) != slug(&title) && !file_stem.is_empty()).then(|| {
                    let mut chars = file_stem
                        .replace(['-', '_'], " ")
                        .chars()
                        .collect::<Vec<_>>()
                        .into_iter();
                    chars.next().map_or_else(String::new, |first| {
                        first.to_uppercase().chain(chars).collect()
                    })
                });
            let aliases = aliases_of(stem_alias, &found.labels.aliases, &title);
            Some(GraphNote {
                rel: found.rel.clone(),
                title,
                description: front_field(text, "description").unwrap_or_default(),
                bucket,
                kind,
                aliases,
                bonds: found.labels.bonds_with(&kit.bring_in.link_labels),
                links: links_of(text, &found.rel),
                arc: root == "Arc"
                    || found
                        .rel
                        .split('/')
                        .any(|part| matches!(part, "arcos" | "arcs")),
            })
        })
        .collect()
}

/// The kinds a type of graph note can be chosen to be.
const GRAPH_KINDS: [BibleKind; 6] = [
    BibleKind::Character,
    BibleKind::Place,
    BibleKind::Object,
    BibleKind::Relationship,
    BibleKind::Reference,
    BibleKind::Archive,
];

/// The kinds a file of the bible can be chosen to be.
const BIBLE_KINDS: [BibleKind; 9] = [
    BibleKind::Character,
    BibleKind::Cast,
    BibleKind::Place,
    BibleKind::Relationship,
    BibleKind::Secret,
    BibleKind::Reference,
    BibleKind::Seed,
    BibleKind::Outline,
    BibleKind::Archive,
];

/// The kinds a section of a cast can be chosen to be.
const SECTION_KINDS: [BibleKind; 5] = [
    BibleKind::Character,
    BibleKind::Relationship,
    BibleKind::Place,
    BibleKind::Reference,
    BibleKind::Archive,
];

// ---------------------------------------------------------------------------------------------
// The guides: where the work stands and the state of each chapter.

/// The documents the conversion makes of guides and skills, which the author accepts or not.
#[derive(Debug, Clone)]
pub(crate) struct Document {
    pub(crate) id: &'static str,
    pub(crate) summary: String,
    pub(crate) plan: PlanKind,
    pub(crate) from: String,
    pub(crate) to: String,
}

/// The first line that says something, to show what a document is made of.
fn summary(text: &str) -> String {
    after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("---"))
        .unwrap_or_default()
        .chars()
        .take(180)
        .collect()
}

/// The rows of every status table the folder holds, found by their header and not by the name of the
/// file: the rows that name their piece («Capítulo 3 (I)», «Víspera 1») come first, since they say more
/// than a row about a whole chapter.
pub(crate) fn guide_rows(scan: &Scan, kit: &Kit) -> Vec<StatusRow> {
    let mut rows: Vec<StatusRow> = scan
        .files
        .iter()
        .filter(|found| !matches!(found.role, Role::Skill | Role::Unreadable | Role::Ignored))
        .filter_map(|found| found.text.as_deref())
        .flat_map(|text| status_table(text, kit))
        .collect();
    rows.sort_by_key(|row| !row.labelled);
    rows
}

/// The document an extra source makes, when it has anything to make one of.
fn extra_document(extra: &Extra, kit: &Kit) -> Option<Document> {
    let (id, plan, to) = match extra.kind {
        ExtraKind::Voice => ("documents:voice", PlanKind::Voice, "voice/"),
        ExtraKind::Practice => (
            "documents:practice",
            PlanKind::Practice,
            kit.bring_in.practice_path.as_str(),
        ),
        ExtraKind::Learnings => (
            "documents:learnings",
            PlanKind::Preferences,
            "voice/preferences.md",
        ),
        ExtraKind::Retired => ("documents:decisions", PlanKind::Decisions, "notebook/"),
    };
    let what = if extra.kind == ExtraKind::Retired {
        let phrases = vivarium_core::read_retired_list(&extra.text, &kit.bring_in.retired).len();
        if phrases == 0 {
            return None;
        }
        format!("{phrases} frases retiradas")
    } else {
        summary(&extra.text)
    };
    Some(Document {
        id,
        summary: what,
        plan,
        from: extra.rel.clone(),
        to: to.to_owned(),
    })
}

/// The documents the folder, the guides and the skills can make.
pub(crate) fn documents(scan: &Scan, kit: &Kit) -> Vec<Document> {
    let mut out = Vec::new();
    for found in scan.of(Role::Guide) {
        let Some(text) = found.text.as_deref() else {
            continue;
        };
        if let Some(section) = vivarium_core::section_named(text, &kit.bring_in.where_we_are) {
            out.push(Document {
                id: "documents:where-we-are",
                summary: summary(&text[section.body.0..section.body.1]),
                plan: PlanKind::State,
                from: found.rel.clone(),
                to: "where-we-are.md".to_owned(),
            });
            break;
        }
    }
    out.extend(
        scan.extras
            .iter()
            .filter_map(|extra| extra_document(extra, kit)),
    );
    out
}

/// The groups the author has to go through for this folder, in the order they are shown.
pub(crate) fn required_groups(scan: &Scan, kit: &Kit) -> Vec<GroupKind> {
    let mut groups = Vec::new();
    if bible_needed(scan, kit) {
        groups.push(GroupKind::Bible);
    }
    if scan.of(Role::Graph).next().is_some() {
        groups.push(GroupKind::Graph);
    }
    groups.extend([
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ]);
    if !documents(scan, kit).is_empty() {
        groups.push(GroupKind::Documents);
    }
    groups
}

// ---------------------------------------------------------------------------------------------
// The manuscript: branches.

/// How the file of a branch gets its text.
#[derive(Debug, Clone)]
pub(crate) enum BranchMade {
    /// A folder of the author's manuscript: the branch has no text of its own.
    Level,
    /// A part kept in a file of its own, with its front matter.
    Part(String),
    /// Ranges of a file that holds many branches.
    Slice { source: String, spans: Vec<Span> },
}

/// A branch of the migrated work: an episode, a chapter or a part.
#[derive(Debug, Clone)]
pub(crate) struct Branch {
    /// What it is called in decisions: the folder or file it comes from, or a place in a file.
    pub(crate) legacy: String,
    pub(crate) level: String,
    pub(crate) title: String,
    /// What the kit's label for it says: «Episodio 1», or the word that opened it.
    pub(crate) label: String,
    pub(crate) order: u32,
    /// Whether a word of its own opened it, such as «Víspera»: its label is that word and its title.
    pub(crate) opening: bool,
    /// The file it becomes, relative to the folder.
    pub(crate) target: String,
    pub(crate) made: BranchMade,
    pub(crate) parent: Option<String>,
    pub(crate) published: Option<String>,
    /// Where it stands: a draft unless the author, its own front matter or the guide say more.
    pub(crate) state: PartState,
    /// The day it is scheduled for, when it is.
    pub(crate) planned: Option<String>,
    /// Who tells it, when the author said so under its heading.
    pub(crate) narrator: Option<String>,
    /// What the guide says of the state of its chapter.
    pub(crate) hint: Option<String>,
}

/// The editorial notes of one file: the notes file they go to and what each part gave.
#[derive(Debug, Clone)]
pub(crate) struct NotesFile {
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) title: String,
    /// The place each was found in, and its ranges in the file.
    pub(crate) found: Vec<(String, Vec<Span>)>,
}

/// The branches the manuscript becomes, and the notes it gave up.
#[derive(Debug, Clone, Default)]
pub(crate) struct Manuscript {
    pub(crate) branches: Vec<Branch>,
    pub(crate) notes: Vec<NotesFile>,
}

/// What is gathered while the headings of one file are walked: how many branches of each level each one
/// holds, and the editorial notes found.
#[derive(Default)]
struct Walk {
    siblings: BTreeMap<String, u32>,
    notes: Vec<(String, Vec<Span>)>,
}

/// What the heading of a branch of a file that holds many says of it.
struct Facts {
    id: String,
    level: String,
    order: u32,
    label: String,
    title: String,
    chapter: Option<u32>,
    chain: Vec<String>,
    published: Option<String>,
    state: PartState,
    planned: Option<String>,
    narrator: Option<String>,
    hint: Option<String>,
    base: String,
    parent: Option<String>,
}

/// The place in the file of a branch of a file that holds many.
#[derive(Clone)]
struct Place {
    id: String,
    dir: String,
    chain: Vec<String>,
    chapter: Option<u32>,
    label: String,
}

struct Layout<'a> {
    record: &'a Record,
    kit: &'a Kit,
    rows: &'a [StatusRow],
    out: Vec<Branch>,
    notes: Vec<NotesFile>,
    episodes: BTreeMap<String, String>,
    chapters: BTreeMap<String, String>,
    by_parent: BTreeMap<String, u32>,
    /// The folders of branches made so far, so that two headings with one number keep two folders.
    dirs: BTreeSet<String>,
    /// How many pieces of each type that opens with a word of its own («Víspera») the files hold so far.
    openings: BTreeMap<String, u32>,
    /// The chapters made, by number: where they are and the file they come from, for the parts the guide
    /// lists and the manuscript does not have.
    chapters_made: BTreeMap<u32, (Place, String)>,
}

/// The piece of the work a heading opens, as the rows of the guide name it.
fn slot_of(node: &Node, chapter: Option<u32>, order: u32, ordinal: u32) -> Slot {
    match &node.heading.opening {
        Some(opening) => Slot {
            opening: Some(opening.clone()),
            chapter: Some(ordinal),
            part: None,
        },
        None => Slot {
            opening: None,
            chapter,
            part: (node.heading.level == "part").then_some(order),
        },
    }
}

/// Which piece of the work a row of the guide can be about.
#[derive(Debug, Clone, Default)]
struct Slot {
    /// The type of a piece that opens with a word of its own, such as the eve.
    opening: Option<String>,
    /// The chapter's number, or how many of the pieces of its type came before, counting it.
    chapter: Option<u32>,
    /// The part of the chapter.
    part: Option<u32>,
}

fn part_label(kit: &Kit, order: u32) -> String {
    kit.node_type("part")
        .map_or_else(String::new, |level| level.label_for(order))
}

impl Layout<'_> {
    /// The row of the guide that is about a piece: a chapter, one of its parts, or the nth piece that
    /// opens with a word of its own («Víspera 2»).
    fn row_of(&self, slot: &Slot) -> Option<&StatusRow> {
        let number = slot.chapter?;
        if slot.opening.is_some() {
            return self
                .rows
                .iter()
                .find(|row| row.opening == slot.opening && row.chapter == number);
        }
        self.rows
            .iter()
            .filter(|row| row.opening.is_none() && row.chapter == number)
            .find(|row| slot.part.is_some() && row.part == slot.part)
            .or_else(|| {
                self.rows.iter().find(|row| {
                    row.opening.is_none() && row.chapter == number && row.part.is_none()
                })
            })
    }

    /// The day a branch was published and what the guide says of it: the author's word first, then
    /// what the manuscript says of itself, then the guide's table.
    fn published(
        &self,
        chain: &[String],
        own: Option<String>,
        slot: &Slot,
    ) -> (Option<String>, Option<String>) {
        let row = self.row_of(slot);
        let hint = row.map(|row| row.text.clone());
        for id in chain {
            if let Some(said) = self.record.said_published(id) {
                return (said.clone().filter(|day| is_iso_date(day)), hint);
            }
        }
        let day = own.or_else(|| {
            row.filter(|row| row.published)
                .and_then(|row| row.date.clone())
        });
        (day, hint)
    }

    /// Where a branch stands and the day it is scheduled for. A published one is published; one the
    /// author said is not published is a draft; else the guide's word counts, and a scheduled row with
    /// no day is only approved, since a scheduled part always has its day.
    fn standing(
        &self,
        chain: &[String],
        published: &Option<String>,
        slot: &Slot,
    ) -> (PartState, Option<String>) {
        if published.is_some() {
            return (PartState::Published, None);
        }
        if chain
            .iter()
            .any(|id| self.record.said_published(id).is_some())
        {
            return (PartState::Draft, None);
        }
        match self.row_of(slot) {
            Some(row) if row.state == PartState::Scheduled && row.date.is_some() => {
                (PartState::Scheduled, row.date.clone())
            }
            Some(row) if matches!(row.state, PartState::Scheduled | PartState::Approved) => {
                (PartState::Approved, None)
            }
            // A draft keeps the day it is due: it is not scheduled for that.
            Some(row) => (PartState::Draft, row.date.clone()),
            None => (PartState::Draft, None),
        }
    }

    /// Who the guide says tells a piece.
    fn teller(&self, slot: &Slot) -> Option<String> {
        self.row_of(slot).and_then(|row| row.point_of_view.clone())
    }

    /// The folder of the episode a part is in, made when it is the first part of it.
    fn episode(&mut self, parts: &[&str]) -> String {
        let at = format!("{}/{}", parts[0], parts[1]);
        if !self.episodes.contains_key(&at) {
            let (number, name) = numbered(parts[1]);
            let order = number.unwrap_or_else(|| next_among(&self.episodes));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("ep{order}-{}", slug(&title));
            let (published, hint) =
                self.published(std::slice::from_ref(&at), None, &Slot::default());
            self.out.push(Branch {
                state: if published.is_some() {
                    PartState::Published
                } else {
                    PartState::Draft
                },
                planned: None,
                narrator: None,
                opening: false,
                legacy: at.clone(),
                level: "episode".to_owned(),
                label: self.label("episode", order),
                title,
                order,
                target: format!("branches/{dir}/branch.md"),
                made: BranchMade::Level,
                parent: None,
                published,
                hint,
            });
            self.episodes.insert(at.clone(), format!("branches/{dir}"));
        }
        self.episodes[&at].clone()
    }

    fn label(&self, level: &str, order: u32) -> String {
        self.kit
            .node_type(level)
            .map_or_else(String::new, |level| level.label_for(order))
    }

    /// The folder of the chapter a part is in, inside `folder`.
    fn chapter(&mut self, parts: &[&str], folder: &str) -> String {
        let at = format!("{}/{}/{}", parts[0], parts[1], parts[2]);
        if !self.chapters.contains_key(&at) {
            let (number, name) = numbered(parts[2]);
            let order = number.unwrap_or_else(|| next_among(&self.chapters));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("{folder}/ch-{order:02}-{}", slug(&title));
            let parent = format!("{}/{}", parts[0], parts[1]);
            let (published, hint) =
                self.published(&[at.clone(), parent.clone()], None, &Slot::default());
            self.out.push(Branch {
                state: if published.is_some() {
                    PartState::Published
                } else {
                    PartState::Draft
                },
                planned: None,
                narrator: None,
                opening: false,
                legacy: at.clone(),
                level: "chapter".to_owned(),
                label: self.label("chapter", order),
                title,
                order,
                target: format!("{dir}/branch.md"),
                made: BranchMade::Level,
                parent: Some(parent),
                published,
                hint,
            });
            self.chapters.insert(at.clone(), dir);
        }
        self.chapters[&at].clone()
    }

    fn part(&mut self, part: &Found, folder: &str, parent: Option<String>, chain: Vec<String>) {
        let position = self.by_parent.entry(folder.to_owned()).or_insert(0);
        *position += 1;
        let name = part.rel.rsplit('/').next().unwrap_or_default();
        let order = numbered(name).0.unwrap_or(*position);
        let read = part.text.as_deref().map(read_part);
        let title = self.record.name_of(
            &format!("branches:{}", part.rel),
            &read
                .as_ref()
                .and_then(|read| read.title.clone())
                .unwrap_or_else(|| part_label(self.kit, order)),
        );
        let mut ids = vec![part.rel.clone()];
        ids.extend(chain);
        let (published, hint) =
            self.published(&ids, read.and_then(|read| read.published), &Slot::default());
        self.out.push(Branch {
            state: if published.is_some() {
                PartState::Published
            } else {
                PartState::Draft
            },
            planned: None,
            narrator: None,
            opening: false,
            legacy: part.rel.clone(),
            level: "part".to_owned(),
            label: self.label("part", order),
            title,
            order,
            target: format!("{folder}/part-{order}.md"),
            made: BranchMade::Part(part.rel.clone()),
            parent,
            published,
            hint,
        });
    }

    /// A file that holds episodes, chapters and parts, split by its headings.
    fn split(&mut self, found: &Found, nodes: &[Node]) {
        let mut walk = Walk::default();
        for (n, node) in nodes.iter().enumerate() {
            walk.notes.clear();
            let place = self.node(found, node, &n.to_string(), None, &mut walk);
            let notes = std::mem::take(&mut walk.notes);
            if !notes.is_empty() {
                self.notes.push(NotesFile {
                    source: found.rel.clone(),
                    target: format!("{}/{}", place.dir, crate::tree::NOTES),
                    title: self
                        .out
                        .iter()
                        .find(|branch| branch.legacy == place.id)
                        .map(|branch| branch.title.clone())
                        .unwrap_or_default(),
                    found: notes,
                });
            }
        }
    }

    /// What a heading of a file that holds many branches says of the branch it opens.
    fn facts(
        &self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        position: u32,
        ordinal: u32,
    ) -> Facts {
        let id = format!("{}#{path}", found.rel);
        let level = node.heading.level.clone();
        let order = match (&node.heading.opening, node.heading.number) {
            (Some(_), _) => 0,
            (None, Some(number)) => number,
            (None, None) => position,
        };
        let label = match &node.heading.opening {
            Some(_) => node.heading.title.clone().unwrap_or_default(),
            None => self.label(&level, order),
        };
        let title = self.record.name_of(
            &format!("branches:{id}"),
            &node.heading.title.clone().unwrap_or_else(|| label.clone()),
        );
        let chapter = match (level.as_str(), node.heading.number) {
            ("chapter", Some(number)) => Some(number),
            _ => parent.and_then(|parent| parent.chapter),
        };
        let mut chain = vec![id.clone()];
        chain.extend(
            parent
                .map(|parent| parent.chain.clone())
                .unwrap_or_default(),
        );
        let slot = slot_of(node, chapter, order, ordinal);
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        Facts {
            state,
            planned,
            narrator: node.point_of_view.clone().or_else(|| self.teller(&slot)),
            id,
            level,
            order,
            label,
            title,
            chapter,
            chain,
            published,
            hint,
            base: parent.map_or_else(|| "branches".to_owned(), |parent| parent.dir.clone()),
            parent: parent.map(|parent| parent.id.clone()),
        }
    }

    fn node(
        &mut self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let key = format!(
            "{}|{}",
            parent.map_or("", |parent| parent.id.as_str()),
            node.heading.level
        );
        let position = walk.siblings.entry(key).or_insert(0);
        *position += 1;
        let position = *position;
        let ordinal = match &node.heading.opening {
            Some(opening) => {
                let seen = self.openings.entry(opening.clone()).or_insert(0);
                *seen += 1;
                *seen
            }
            None => 0,
        };
        let facts = self.facts(found, node, path, parent, position, ordinal);
        let is_part = self
            .kit
            .node_type(&facts.level)
            .is_some_and(|kind| kind.has_scenes);
        if is_part {
            return self.part_branch(found, node, facts, parent, walk);
        }
        let place = self.container_branch(found, node, facts, walk);
        for (n, child) in node.children.iter().enumerate() {
            self.node(found, child, &format!("{path}.{n}"), Some(&place), walk);
        }
        place
    }

    /// A branch of the deepest level: a part, kept in a file of its own.
    fn part_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let target = match &node.heading.opening {
            Some(file) => {
                let name = facts
                    .title
                    .rsplit_once('·')
                    .map_or(facts.title.as_str(), |(_, rest)| rest);
                format!("{}/{file}-{}.md", facts.base, slug(name))
            }
            None => format!("{}/part-{}.md", facts.base, facts.order),
        };
        self.out.push(Branch {
            opening: node.heading.opening.is_some(),
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target,
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            state: facts.state,
            planned: facts.planned.clone(),
            narrator: facts.narrator.clone(),
            hint: facts.hint.clone(),
        });
        if !node.notes.is_empty() {
            let place = parent.map_or_else(String::new, |parent| format!("{} · ", parent.label));
            walk.notes
                .push((format!("{place}{}", facts.label), node.notes.clone()));
        }
        Place {
            id: facts.id,
            dir: facts.base,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        }
    }

    /// A branch that holds others: an episode or a chapter, a folder with its own `branch.md`.
    fn container_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        walk: &mut Walk,
    ) -> Place {
        let dir = match facts.level.as_str() {
            "episode" => format!("{}/ep{}-{}", facts.base, facts.order, slug(&facts.title)),
            _ => format!(
                "{}/ch-{:02}-{}",
                facts.base,
                facts.order,
                slug(&facts.title)
            ),
        };
        let dir = self.free_dir(dir);
        let lone = self.is_whole_chapter(node);
        self.out.push(Branch {
            opening: false,
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target: format!("{dir}/branch.md"),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: if lone { Vec::new() } else { node.body.clone() },
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            state: facts.state,
            planned: facts.planned.clone(),
            narrator: facts.narrator.clone(),
            hint: facts.hint.clone(),
        });
        let place = Place {
            id: facts.id,
            dir,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        };
        if let Some(number) = place.chapter.filter(|_| self.holds_parts(&facts.level)) {
            self.chapters_made
                .insert(number, (place.clone(), found.rel.clone()));
        }
        if lone {
            self.implicit_part(found, node, &place, &mut walk.notes);
        } else if !node.notes.is_empty() {
            walk.notes.push((place.label.clone(), node.notes.clone()));
        }
        place
    }

    /// A folder no other branch of the file has: a number after the name when it is taken.
    fn free_dir(&mut self, dir: String) -> String {
        let key = |dir: &str| dir.to_lowercase();
        let mut chosen = dir.clone();
        let mut n = 2;
        while !self.dirs.insert(key(&chosen)) {
            chosen = format!("{dir}-{n}");
            n += 1;
        }
        chosen
    }

    /// Whether a level is the one that holds parts of the text, such as a chapter.
    fn holds_parts(&self, level: &str) -> bool {
        self.kit.node_type(level).is_some_and(|kind| kind.groups)
            && self
                .kit
                .suggested_inside(level)
                .iter()
                .any(|below| below.has_scenes)
    }

    /// The parts the guide lists for a chapter that the manuscript does not have, as empty drafts in their
    /// place, with the day they are due and who tells them.
    fn fill_parts(&mut self) {
        let wanted: Vec<(u32, u32)> = self
            .rows
            .iter()
            .filter(|row| row.labelled && row.opening.is_none())
            .filter_map(|row| Some((row.chapter, row.part?)))
            .collect();
        for (number, part) in wanted {
            let Some((place, source)) = self.chapters_made.get(&number).cloned() else {
                continue;
            };
            let there = self.has_part(&place, part);
            let implicit_first = part == 1
                && self
                    .out
                    .iter()
                    .any(|branch| branch.legacy == format!("{}.0", place.id));
            if !there && !implicit_first {
                self.empty_part(&place, &source, part);
            }
        }
    }

    /// Whether a chapter has the part already, from a heading or as the whole of a chapter without parts.
    fn has_part(&self, place: &Place, part: u32) -> bool {
        self.out.iter().any(|branch| {
            (branch.level == "part"
                && branch.order == part
                && branch.parent.as_deref() == Some(place.id.as_str()))
                || branch.legacy == format!("{}.{part}", place.id)
        })
    }

    /// One empty draft part of a chapter.
    fn empty_part(&mut self, place: &Place, source: &str, part: u32) {
        let id = format!("{}.{part}", place.id);
        let label = part_label(self.kit, part);
        let title = self.record.name_of(&format!("branches:{id}"), &label);
        let mut chain = vec![id.clone()];
        chain.extend(place.chain.clone());
        let slot = Slot {
            opening: None,
            chapter: place.chapter,
            part: Some(part),
        };
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        self.out.push(Branch {
            state,
            planned,
            narrator: self.teller(&slot),
            opening: false,
            legacy: id,
            level: "part".to_owned(),
            title,
            label,
            order: part,
            target: format!("{}/part-{part}.md", place.dir),
            made: BranchMade::Slice {
                source: source.to_owned(),
                spans: Vec::new(),
            },
            parent: Some(place.id.clone()),
            published,
            hint,
        });
    }

    /// A chapter that holds no parts is one part: its text is the part's.
    fn is_whole_chapter(&self, node: &Node) -> bool {
        node.children.is_empty()
            && self
                .kit
                .node_type(&node.heading.level)
                .is_some_and(|kind| kind.groups)
            && self
                .kit
                .suggested_inside(&node.heading.level)
                .iter()
                .any(|below| below.has_scenes)
    }

    fn implicit_part(
        &mut self,
        found: &Found,
        node: &Node,
        place: &Place,
        notes: &mut Vec<(String, Vec<Span>)>,
    ) {
        let id = format!("{}.0", place.id);
        let label = part_label(self.kit, 1);
        let title = self.record.name_of(&format!("branches:{id}"), &label);
        let mut chain = vec![id.clone()];
        chain.extend(place.chain.clone());
        let slot = Slot {
            opening: None,
            chapter: place.chapter,
            part: Some(1),
        };
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        self.out.push(Branch {
            state,
            planned,
            narrator: self.teller(&slot),
            opening: false,
            legacy: id,
            level: "part".to_owned(),
            title,
            label: label.clone(),
            order: 1,
            target: format!("{}/part-1.md", place.dir),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: Some(place.id.clone()),
            published,
            hint,
        });
        if !node.notes.is_empty() {
            notes.push((format!("{} · {label}", place.label), node.notes.clone()));
        }
    }
}

/// The branches the manuscript becomes, in tree order, and the editorial notes it gave up.
pub(crate) fn manuscript(scan: &Scan, record: &Record, kit: &Kit) -> Manuscript {
    let rows = guide_rows(scan, kit);
    let mut layout = Layout {
        record,
        kit,
        rows: &rows,
        out: Vec::new(),
        notes: Vec::new(),
        episodes: BTreeMap::new(),
        chapters: BTreeMap::new(),
        by_parent: BTreeMap::new(),
        dirs: BTreeSet::new(),
        openings: BTreeMap::new(),
        chapters_made: BTreeMap::new(),
    };
    for part in scan.of(Role::Part) {
        let parts: Vec<&str> = part.rel.split('/').collect();
        if parts.len() == 2
            && let Some(text) = part.text.as_deref()
            && let Some(nodes) = split_manuscript(text, kit)
        {
            layout.split(part, &nodes);
            continue;
        }
        let mut folder = "branches".to_owned();
        let mut parent = None;
        let mut chain = Vec::new();
        if parts.len() >= 3 {
            folder = layout.episode(&parts);
            parent = Some(format!("{}/{}", parts[0], parts[1]));
            chain.push(format!("{}/{}", parts[0], parts[1]));
        }
        if parts.len() == 4 {
            folder = layout.chapter(&parts, &folder);
            parent = Some(format!("{}/{}/{}", parts[0], parts[1], parts[2]));
            chain.insert(0, format!("{}/{}/{}", parts[0], parts[1], parts[2]));
        }
        layout.part(part, &folder, parent, chain);
    }
    layout.fill_parts();
    let mut branches = layout.out;
    containers_follow_their_parts(&mut branches);
    Manuscript {
        branches,
        notes: layout.notes,
    }
}

/// A chapter or an episode whose parts are all published is published, on the day of the last one. The
/// engine reads a container's state from what it holds when it shows it; this makes the file say the same.
fn containers_follow_their_parts(branches: &mut [Branch]) {
    // The deepest first: a chapter is settled before the episode that holds it.
    let mut order: Vec<usize> = (0..branches.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(depth_of_branch(branches, at)));
    for at in order {
        let own = branches[at].legacy.clone();
        let below: Vec<&Branch> = branches
            .iter()
            .filter(|branch| branch.parent.as_deref() == Some(own.as_str()))
            .collect();
        let all_published = !below.is_empty()
            && below
                .iter()
                .all(|branch| branch.state == PartState::Published);
        if !all_published || branches[at].state == PartState::Published {
            continue;
        }
        let last = below
            .iter()
            .filter_map(|branch| branch.published.clone())
            .max();
        branches[at].state = PartState::Published;
        branches[at].published = last;
        branches[at].planned = None;
    }
}

/// How many branches sit above this one.
fn depth_of_branch(branches: &[Branch], at: usize) -> usize {
    let mut depth = 0;
    let mut parent = branches[at].parent.clone();
    while let Some(id) = parent {
        depth += 1;
        parent = branches
            .iter()
            .find(|branch| branch.legacy == id)
            .and_then(|branch| branch.parent.clone());
    }
    depth
}

/// The branches the manuscript becomes, in tree order.
pub(crate) fn branches(scan: &Scan, record: &Record, kit: &Kit) -> Vec<Branch> {
    manuscript(scan, record, kit).branches
}

fn next_among(known: &BTreeMap<String, String>) -> u32 {
    u32::try_from(known.len() + 1).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------------------------
// The plan.

fn row(from: &str, to: String, kind: PlanKind, how: PlanHow) -> PlanRow {
    PlanRow {
        from: from.to_owned(),
        to,
        kind,
        how,
        detail: String::new(),
    }
}

/// One row for each file of `role`, all of them going to the same place.
fn rows_of(scan: &Scan, role: Role, to: &str, kind: PlanKind, how: PlanHow) -> Vec<PlanRow> {
    scan.of(role)
        .map(|found| row(&found.rel, to.to_owned(), kind, how))
        .collect()
}

/// The row of a file of the bible that is a document of the work or is left alone.
fn document_row(found: &Found, kind: BibleKind) -> Option<PlanRow> {
    let (to, plan, how) = match kind {
        BibleKind::Seed => ("zeed.md", PlanKind::Seed, PlanHow::NoAi),
        BibleKind::Outline => ("outline.md", PlanKind::Outline, PlanHow::NoAi),
        BibleKind::Archive => ("Sin reconocer", PlanKind::Archived, PlanHow::ByHand),
        _ => return None,
    };
    Some(row(&found.rel, to.to_owned(), plan, how))
}

/// The row of a file of the bible that becomes a root: of the kind it is, with the name it will have.
fn root_row(found: &Found, item: &BibleItem, record: &Record) -> Option<PlanRow> {
    let title = found.text.as_deref().and_then(heading).unwrap_or_default();
    let name = record.name_of(&format!("bible:{}", found.rel), &title);
    let own = || record.name_of(&item.id, &item.title);
    let (to, plan) = match item.kind {
        BibleKind::Character => (title, PlanKind::Character),
        BibleKind::Cast => (
            format!("{} secciones", cast_sections(found).len()),
            PlanKind::Cast,
        ),
        BibleKind::Place => (name, PlanKind::Place),
        BibleKind::Object => (name, PlanKind::Object),
        BibleKind::Reference => (name, PlanKind::Reference),
        BibleKind::Relationship if item.makes_its_own() => (own(), PlanKind::Relationships),
        BibleKind::Secret if item.makes_its_own() => (own(), PlanKind::Secrets),
        _ => return None,
    };
    Some(row(&found.rel, to, plan, PlanHow::NoAi))
}

/// The row of a file of the bible, by what it is. The AI's own files are listed by their role.
fn bible_row(found: &Found, item: &BibleItem, record: &Record) -> Option<PlanRow> {
    document_row(found, item.kind).or_else(|| root_row(found, item, record))
}

pub(crate) fn plan(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut rows: Vec<PlanRow> = bible_items(scan, record, kit)
        .iter()
        .filter(|item| !item.section)
        .filter_map(|item| bible_row(scan.find(&item.file)?, item, record))
        .collect();
    rows.extend(rows_of(
        scan,
        Role::Relationships,
        &kit_name(kit, "Relationship"),
        PlanKind::Relationships,
        PlanHow::AiSplits,
    ));
    rows.extend(rows_of(
        scan,
        Role::Secrets,
        &kit_name(kit, "Secret"),
        PlanKind::Secrets,
        PlanHow::AiExtracts,
    ));
    rows.extend(graph_rows(scan, record, kit));
    rows.extend(manuscript_rows(scan, kit, record));
    rows.extend(rows_of(
        scan,
        Role::Tone,
        "Tono",
        PlanKind::Document,
        PlanHow::NoAi,
    ));
    let skills: BTreeSet<&str> = scan
        .of(Role::Skill)
        .map(|found| found.rel.split('/').nth(1).unwrap_or_default())
        .collect();
    rows.extend(skills.into_iter().map(|name| {
        row(
            &format!("skills/{name}/"),
            numbered(name).1,
            PlanKind::Skill,
            PlanHow::NoAi,
        )
    }));
    rows.extend(
        documents(scan, kit)
            .into_iter()
            .map(|document| row(&document.from, document.to, document.plan, PlanHow::NoAi)),
    );
    rows.extend(by_hand_rows(scan));
    rows
}

/// One row for each type of the notes of a graph.
fn graph_rows(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut buckets: BTreeMap<String, (BibleKind, usize)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets.entry(note.bucket).or_insert((note.kind, 0)).1 += 1;
    }
    buckets
        .into_iter()
        .map(|(bucket, (kind, count))| {
            row(
                &format!("{bucket} · {count}"),
                match kind {
                    BibleKind::Archive => "Sin reconocer".to_owned(),
                    _ => format!("{count} raíces, con la descripción de cada nota; la nota entera queda archivada"),
                },
                PlanKind::Graph,
                PlanHow::NoAi,
            )
        })
        .collect()
}

/// The files nothing recognizes and the files that cannot be read: each is archived as it is, or
/// left where it is, by the author's hand.
fn by_hand_rows(scan: &Scan) -> Vec<PlanRow> {
    let mut rows = rows_of(
        scan,
        Role::Unrecognized,
        "Sin reconocer",
        PlanKind::Archived,
        PlanHow::ByHand,
    );
    rows.extend(rows_of(
        scan,
        Role::Unreadable,
        "No se puede leer",
        PlanKind::Archived,
        PlanHow::ByHand,
    ));
    rows.extend(rows_of(
        scan,
        Role::Ignored,
        "Se queda donde está",
        PlanKind::Archived,
        PlanHow::ByHand,
    ));
    rows
}

/// "Relaciones" and "Secretos": the plural the kit gives the type, which is what the AI's roots are called.
fn kit_name(_kit: &Kit, kind: &str) -> String {
    match kind {
        "Relationship" => "Relaciones",
        _ => "Secretos",
    }
    .to_owned()
}

/// One row for each folder of the manuscript that holds parts, one for each part kept on its own, one for
/// each file that holds episodes and one for each guide.
fn manuscript_rows(scan: &Scan, kit: &Kit, record: &Record) -> Vec<PlanRow> {
    let mut folders: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    let mut rows = Vec::new();
    let all = manuscript(scan, record, kit);
    for part in scan.of(Role::Part) {
        let split = all
            .branches
            .iter()
            .any(|branch| branch.legacy.starts_with(&format!("{}#", part.rel)));
        if split {
            let notes = notes_in(&all, &part.rel);
            rows.push(split_row(&part.rel, &all.branches, kit, notes));
            continue;
        }
        let parent = part.rel.rsplit_once('/').map_or("", |(parent, _)| parent);
        folders.entry(parent.to_owned()).or_default().push(part);
    }
    rows.extend(
        folders
            .into_iter()
            .map(|(folder, parts)| folder_row(kit, &folder, parts.len())),
    );
    for guide in scan.of(Role::Guide) {
        rows.push(row(
            &guide.rel,
            "Guía del manuscrito".to_owned(),
            PlanKind::Guide,
            PlanHow::NoAi,
        ));
    }
    rows
}

/// How many editorial notes come out of the prose of a file.
fn notes_in(all: &Manuscript, file: &str) -> usize {
    all.notes
        .iter()
        .filter(|notes| notes.source == file)
        .flat_map(|notes| &notes.found)
        .map(|(_, spans)| spans.len())
        .sum()
}

/// The row of a folder of the manuscript that holds `count` parts, in the kit's words.
fn folder_row(kit: &Kit, folder: &str, count: usize) -> PlanRow {
    let depth = folder.split('/').count();
    let name = folder.rsplit('/').next().unwrap_or_default();
    let (number, _) = numbered(name);
    let part = kit.node_type("part");
    let noun = part.map_or("parte", |p| if count == 1 { &p.noun } else { &p.plural });
    let to = match (depth, number) {
        (3, Some(n)) => kit.node_type("chapter").map(|l| l.label_for(n)),
        (2, Some(n)) => kit.node_type("episode").map(|l| l.label_for(n)),
        _ => None,
    }
    .map_or_else(
        || format!("{count} {noun}"),
        |label| format!("{label} · {count} {noun}"),
    );
    PlanRow {
        from: format!("{folder}/"),
        to,
        kind: PlanKind::Branches,
        how: PlanHow::NoAi,
        detail: String::new(),
    }
}

/// The row of a file that holds an episode: what it holds, in the kit's words.
fn split_row(file: &str, branches: &[Branch], kit: &Kit, notes: usize) -> PlanRow {
    let inside: Vec<&Branch> = branches
        .iter()
        .filter(|branch| branch.legacy.starts_with(&format!("{file}#")))
        .collect();
    let count = |level: &str| inside.iter().filter(|branch| branch.level == level).count();
    let words: Vec<String> = kit
        .types
        .iter()
        .skip(1)
        .filter_map(|level| {
            let number = count(&level.id);
            (number > 0).then(|| {
                format!(
                    "{number} {}",
                    if number == 1 {
                        &level.noun
                    } else {
                        &level.plural
                    }
                )
            })
        })
        .collect();
    let first = inside
        .iter()
        .find(|branch| {
            kit.types
                .first()
                .is_some_and(|level| level.id == branch.level)
        })
        .or(inside.first());
    let head = first.map_or_else(String::new, |branch| {
        if branch.label.is_empty() {
            branch.title.clone()
        } else {
            format!("{} · {}", branch.label, branch.title)
        }
    });
    let mut to = if words.is_empty() {
        head
    } else {
        format!("{head} · {}", words.join(", "))
    };
    if notes > 0 {
        to.push_str(&format!(" · {notes} notas editoriales aparte, en notes.md"));
    }
    row(file, to, PlanKind::Branches, PlanHow::NoAi)
}

// ---------------------------------------------------------------------------------------------
// The groups of the proposal.

fn first_line(text: &str) -> String {
    let line = after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('-'))
        .or_else(|| {
            after_heading(text)
                .lines()
                .map(|line| line.trim().trim_start_matches("- "))
                .find(|line| !line.is_empty())
        })
        .unwrap_or_default();
    line.chars().take(180).collect()
}

fn plain_item(id: String, name: String, fields: Vec<ItemField>) -> MigrationItem {
    MigrationItem {
        id,
        name,
        draft: false,
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: false,
        published: None,
    }
}

/// The few words that show what a file or a section of the bible says, in the proposal.
fn quote_of(scan: &Scan, item: &BibleItem) -> String {
    if let Some(row) = &item.row {
        return row_text(row).chars().take(180).collect();
    }
    let found = scan.find(&item.file);
    match (item.body, found.and_then(|found| found.text.as_deref())) {
        (Some(body), Some(text)) => text[body.0..body.1].chars().take(180).collect(),
        (None, Some(text)) => first_line(text),
        _ => String::new(),
    }
}

fn characters_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Characters,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Characters),
        items: profiles(scan, record, kit)
            .iter()
            .map(|item| {
                let quote = quote_of(scan, item);
                plain_item(
                    item.name_id(),
                    character_name(item, record),
                    vec![ItemField {
                        kind: ItemFieldKind::FromBible,
                        value: quote,
                    }],
                )
            })
            .collect(),
    }
}

/// The relationships or the secrets the files make themselves, by a label or by their names: each one
/// with who it is between, or who knows it.
fn own_items(scan: &Scan, record: &Record, kit: &Kit, kind: GroupKind) -> Vec<MigrationItem> {
    let wanted = if kind == GroupKind::Relationships {
        BibleKind::Relationship
    } else {
        BibleKind::Secret
    };
    bible_items(scan, record, kit)
        .iter()
        .filter(|item| item.kind == wanted && item.makes_its_own())
        .map(|item| {
            let who = if wanted == BibleKind::Relationship {
                (ItemFieldKind::Between, item.between.join(" · "))
            } else {
                (ItemFieldKind::KnownBy, item.know.join(" · "))
            };
            plain_item(
                item.id.clone(),
                record.name_of(&item.id, &item.title),
                vec![
                    ItemField {
                        kind: who.0,
                        value: who.1,
                    },
                    ItemField {
                        kind: ItemFieldKind::FromBible,
                        value: quote_of(scan, item),
                    },
                ],
            )
        })
        .collect()
}

fn bible_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Bible,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Bible),
        items: bible_items(scan, record, kit)
            .into_iter()
            .map(|item| {
                let quote = quote_of(scan, &item);
                let name = if item.kind == BibleKind::Character {
                    character_name(&item, record)
                } else {
                    record.name_of(&item.id, &item.title)
                };
                MigrationItem {
                    kind: Some(item.kind),
                    kinds: if item.section {
                        SECTION_KINDS.to_vec()
                    } else {
                        BIBLE_KINDS.to_vec()
                    },
                    section: item.section,
                    ..plain_item(item.id.clone(), name, bible_fields(&item, quote))
                }
            })
            .collect(),
    }
}

/// The lines of an item of the bible: where it comes from, what it says, and what its label made of it.
fn bible_fields(item: &BibleItem, quote: String) -> Vec<ItemField> {
    let mut fields = vec![
        ItemField {
            kind: ItemFieldKind::Source,
            value: item.file.clone(),
        },
        ItemField {
            kind: ItemFieldKind::FromBible,
            value: quote,
        },
    ];
    let note = match (&item.root, &item.fallback) {
        (Some(root), _) => Some(format!("Raíz · {}", root_word(root))),
        (None, Some(word)) => Some(format!(
            "Una referencia: este tipo de obra no tiene «{word}»"
        )),
        _ => None,
    };
    fields.extend(note.map(|value| ItemField {
        kind: ItemFieldKind::Note,
        value,
    }));
    fields
}

/// The word of a root type a label asked for.
fn root_word(root: &str) -> &str {
    LABEL_ROOTS
        .iter()
        .find(|(_, id, _)| id == &root)
        .map_or(root, |(_, _, shown)| shown)
}

fn graph_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    let mut buckets: BTreeMap<String, (BibleKind, Vec<GraphNote>)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets
            .entry(note.bucket.clone())
            .or_insert_with(|| (note.kind, Vec::new()))
            .1
            .push(note);
    }
    MigrationGroup {
        kind: GroupKind::Graph,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Graph),
        items: buckets
            .into_iter()
            .map(|(bucket, (kind, notes))| {
                let names: Vec<&str> = notes
                    .iter()
                    .take(6)
                    .map(|note| note.title.as_str())
                    .collect();
                MigrationItem {
                    kind: Some(kind),
                    kinds: GRAPH_KINDS.to_vec(),
                    ..plain_item(
                        bucket_id(&bucket),
                        format!("{bucket} · {}", notes.len()),
                        vec![ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: names.join(", "),
                        }],
                    )
                }
            })
            .collect(),
    }
}

fn documents_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Documents,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Documents),
        items: documents(scan, kit)
            .into_iter()
            .map(|document| {
                plain_item(
                    document.id.to_owned(),
                    document.to.clone(),
                    vec![
                        ItemField {
                            kind: ItemFieldKind::Source,
                            value: document.from.clone(),
                        },
                        ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: document.summary,
                        },
                    ],
                )
            })
            .collect(),
    }
}

fn branch_item(branch: Branch, kit: &Kit) -> MigrationItem {
    let mut fields = vec![ItemField {
        kind: ItemFieldKind::Level,
        value: if branch.label.is_empty() {
            kit.node_type(&branch.level)
                .map(|level| level.label_for(branch.order))
                .unwrap_or_default()
        } else {
            branch.label.clone()
        },
    }];
    if let Some(day) = &branch.published {
        fields.push(ItemField {
            kind: ItemFieldKind::Published,
            value: day.clone(),
        });
    }
    if let Some(hint) = &branch.hint {
        fields.push(ItemField {
            kind: ItemFieldKind::Status,
            value: hint.clone(),
        });
    }
    MigrationItem {
        id: format!("branches:{}", branch.legacy),
        name: branch.title,
        draft: branch.level == "part" && branch.state == PartState::Draft,
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: true,
        published: branch.published,
    }
}

/// The groups of the proposal, with what the AI proposed and what the author decided.
pub(crate) fn groups(scan: &Scan, record: &Record, kit: &Kit) -> Vec<MigrationGroup> {
    let all = branches(scan, record, kit);
    let mut out = Vec::new();
    let needed = required_groups(scan, kit);
    if needed.contains(&GroupKind::Bible) {
        out.push(bible_group(scan, record, kit));
    }
    if needed.contains(&GroupKind::Graph) {
        out.push(graph_group(scan, record, kit));
    }
    out.push(characters_group(scan, record, kit));
    for kind in [GroupKind::Relationships, GroupKind::Secrets] {
        let ai: Vec<_> = record
            .ai
            .iter()
            .filter(|group| group.kind == kind)
            .collect();
        out.push(MigrationGroup {
            kind,
            label: String::new(),
            source: ai.first().map(|group| group.source.clone()),
            by_ai: true,
            decision: record.decision(kind),
            items: own_items(scan, record, kit, kind)
                .into_iter()
                .chain(
                    ai.iter()
                        .flat_map(|group| &group.items)
                        .map(|item| ai_item(item, kind, record, &all, kit)),
                )
                .collect(),
        });
    }
    out.push(MigrationGroup {
        kind: GroupKind::Branches,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Branches),
        items: all
            .into_iter()
            .map(|branch| branch_item(branch, kit))
            .collect(),
    });
    if needed.contains(&GroupKind::Documents) {
        out.push(documents_group(scan, record, kit));
    }
    out
}

/// The branch a path of the manuscript stands for: the part or the folder it names, or the first part of the
/// file that holds many.
fn branch_of<'a>(path: &str, all: &'a [Branch]) -> Option<&'a Branch> {
    all.iter()
        .find(|branch| branch.legacy == path)
        .or_else(|| {
            all.iter().find(|branch| {
                branch.legacy.starts_with(&format!("{path}#")) && branch.level == "part"
            })
        })
        .or_else(|| {
            all.iter()
                .find(|branch| path.starts_with(&format!("{}/", branch.legacy)))
        })
}

fn draft_from(path: &str, all: &[Branch], kit: &Kit) -> DraftFrom {
    let mut chain = Vec::new();
    let mut at = branch_of(path, all);
    while let Some(branch) = at {
        chain.push(branch);
        at = branch
            .parent
            .as_deref()
            .and_then(|parent| all.iter().find(|known| known.legacy == parent));
    }
    chain.reverse();
    let mut place: Vec<PlaceLevel> = chain
        .iter()
        .filter_map(|branch| {
            let level = kit.node_type(&branch.level)?;
            let label = level.label_for(branch.order);
            Some(PlaceLevel {
                noun: level.noun.clone(),
                number: label
                    .strip_prefix(&level.label)
                    .unwrap_or(&label)
                    .trim()
                    .to_owned(),
                gender: match level.gender {
                    vivarium_core::Gender::Masculine => crate::payload::Gender::Masculine,
                    vivarium_core::Gender::Feminine => crate::payload::Gender::Feminine,
                },
            })
        })
        .collect();
    if place.len() > 2 {
        place.remove(0);
    }
    DraftFrom {
        path: path.to_owned(),
        place,
    }
}

fn ai_item(
    item: &super::record::AiItem,
    kind: GroupKind,
    record: &Record,
    all: &[Branch],
    kit: &Kit,
) -> MigrationItem {
    let mut fields = Vec::new();
    if kind == GroupKind::Relationships {
        fields.push(ItemField {
            kind: ItemFieldKind::Between,
            value: item.between.join(" · "),
        });
        if let Some(label) = record.label_of(&item.id, item.label.as_ref()) {
            fields.push(ItemField {
                kind: ItemFieldKind::Label,
                value: label,
            });
        }
    } else {
        fields.push(ItemField {
            kind: ItemFieldKind::KnownBy,
            value: item
                .known_by
                .iter()
                .map(|known| known.who.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
        });
    }
    fields.push(ItemField {
        kind: ItemFieldKind::FromBible,
        value: item.quote.clone(),
    });
    MigrationItem {
        draft: item.draft_from.is_some(),
        draft_from: item
            .draft_from
            .as_deref()
            .map(|path| draft_from(path, all, kit)),
        ..plain_item(
            item.id.clone(),
            record.name_of(&item.id, &item.name),
            fields,
        )
    }
}

/// Whether a group has been decided as accepted.
pub(crate) fn accepted(record: &Record, kind: GroupKind) -> bool {
    record.decision(kind) == GroupDecision::Accepted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> Vec<Vec<String>> {
        vec![
            vec!["aida barnes".to_owned(), "aida".to_owned()],
            vec!["edith zapater".to_owned()],
            vec!["stuart maxwell".to_owned()],
            vec!["trent flores".to_owned()],
            vec!["lev atkinson".to_owned()],
            vec!["lev vidal".to_owned()],
        ]
    }

    #[test]
    fn a_list_of_known_characters_is_a_pair_or_a_group_and_never_one_person() {
        let known = known();
        assert!(matches!(
            listed_characters("Stuart y Trent", &known),
            Some(Listed::Pair(first, second)) if first == "Stuart" && second == "Trent"
        ));
        assert!(matches!(
            listed_characters("Aida e Edith", &known),
            Some(Listed::Pair(..))
        ));
        assert!(matches!(
            listed_characters("Stuart, Trent y Aida", &known),
            Some(Listed::Group)
        ));
        // Some of the names are nobody the folder knows: still a group of the ones it knows.
        assert!(matches!(
            listed_characters("Aida, Edith, Bella y Odette", &known),
            Some(Listed::Group)
        ));
        // One character, one name, a name that means two, and a name no character answers to.
        assert!(listed_characters("Aida y Aida Barnes", &known).is_none());
        assert!(listed_characters("El pueblo", &known).is_none());
        assert!(listed_characters("Lev y Aida", &known).is_none());
        assert!(listed_characters("Edith", &known).is_none());
    }

    #[test]
    fn a_name_stands_for_a_character_by_its_whole_name_or_by_its_first_name_alone() {
        let known = known();
        assert_eq!(one_character("Edith Zapater", &known), Some(1));
        assert_eq!(one_character("Edith", &known), Some(1));
        assert_eq!(one_character("aida", &known), Some(0));
        // Two characters are called Lev: the first name alone says nobody.
        assert_eq!(one_character("Lev", &known), None);
        assert_eq!(one_character("Lev Atkinson", &known), Some(4));
        assert_eq!(one_character("Greta", &known), None);
    }

    fn item(title: &str) -> BibleItem {
        BibleItem {
            id: format!("bible:{title}"),
            file: "biblia/x.md".to_owned(),
            title: title.to_owned(),
            kind: BibleKind::Character,
            body: None,
            section: true,
            between: Vec::new(),
            know: Vec::new(),
            not_know: Vec::new(),
            aliases: Vec::new(),
            bonds: Vec::new(),
            row: None,
            said: Said::Default,
            root: None,
            fallback: None,
        }
    }

    #[test]
    fn a_pair_of_known_characters_is_a_relationship_and_nothing_else_is() {
        let known = known();
        let record = Record::default();
        let mut pair = item("Stuart Maxwell y Trent Flores");
        guess_pair(&mut pair, &record, &known);
        assert_eq!(pair.kind, BibleKind::Relationship);
        assert_eq!(pair.between, ["Stuart Maxwell", "Trent Flores"]);
        assert_eq!(pair.said, Said::Guess);
        let mut short = item("Stuart y Trent");
        guess_pair(&mut short, &record, &known);
        assert_eq!(short.kind, BibleKind::Relationship);
        // Someone the folder does not know, two people called alike, or the same person twice.
        for title in [
            "Aida y su madre",
            "Lev y Aida",
            "Aida y Aida Barnes",
            "Los adultos",
        ] {
            let mut other = item(title);
            guess_pair(&mut other, &record, &known);
            assert_eq!(other.kind, BibleKind::Character, "{title}");
        }
    }

    #[test]
    fn a_label_and_the_authors_choice_win_over_the_guess() {
        let known = known();
        let mut labelled = item("Stuart y Trent");
        labelled.said = Said::Label;
        guess_pair(&mut labelled, &Record::default(), &known);
        assert_eq!(labelled.kind, BibleKind::Character);
        let mut chosen = item("Stuart y Trent");
        let mut record = Record::default();
        record.set_kind(&chosen.id, BibleKind::Character);
        guess_pair(&mut chosen, &record, &known);
        assert_eq!(chosen.kind, BibleKind::Character);
    }

    #[test]
    fn a_label_asks_for_the_type_its_kit_declares_and_says_so_when_it_has_none() {
        let narrative = crate::kit::kit_data("long-form-narrative").map(|data| &data.kit);
        let poetry = crate::kit::kit_data("poetry").map(|data| &data.kit);
        let (Some(narrative), Some(poetry)) = (narrative, poetry) else {
            return;
        };
        assert_eq!(
            label_root("arco", narrative),
            (Some("Arc".to_owned()), None)
        );
        assert_eq!(
            label_root("motivo", narrative),
            (Some("Motif".to_owned()), None)
        );
        assert_eq!(
            label_root("grupo", narrative),
            (Some("Group".to_owned()), None)
        );
        assert_eq!(
            label_root("Motivo", poetry),
            (Some("Motif".to_owned()), None)
        );
        // A kit that declares no group says so, and the root comes in as a reference.
        assert_eq!(
            label_root("grupo", poetry),
            (None, Some("Grupo".to_owned()))
        );
        assert_eq!(label_root("personaje", poetry), (None, None));
    }
}
