//! The author's style caps and the work's dialogue dialect, read from `voice/caps.md` in the author
//! space and checked against a part without a model. The same report feeds Comprobar and the tool
//! the agents read.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Caps, Dialect, DialectKind, Document, Kit, MentionNames, PartText, StyleKind, caps_in,
    dialect_slips, field, repeated_motifs, split, style_findings, trait_hits,
};

use crate::error::EngineError;
use crate::kit::for_form;
use crate::store::Directory;
use crate::tree;

/// Where the caps live, relative to the author space.
pub(crate) const CAPS_FILE: &str = "voice/caps.md";

/// A phrase has to be told in this many parts to count as a repeated resource.
const MOTIF_PARTS: usize = 3;
/// The most repeated phrases one report lists.
const MOTIFS: usize = 12;

/// The caps of one work as the author wrote them.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StyleWork {
    /// The work's folder name.
    pub id: String,
    /// The work's title.
    pub title: String,
    /// The lines under the work's section.
    pub text: String,
    /// The dialect that applies to its dialogue, with the author's lines under it: `neutro`,
    /// `peninsular` or `rioplatense`, or none when nothing says.
    pub dialect: Option<String>,
}

/// The caps file as the screens edit it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StyleCapsView {
    /// The lines under «Todas mis obras».
    pub everywhere: String,
    /// One entry per work of the space.
    pub works: Vec<StyleWork>,
}

/// One place where a part goes past a cap.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StyleCard {
    /// `meanSentence`, `comparison`, `chained`, `forbidden` or `limit`.
    pub kind: String,
    /// The block of the part (counting every block, from 0).
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
    /// The sentence.
    pub quote: String,
    /// The word or phrase, when the cap is about one.
    pub term: Option<String>,
    /// How much the part has.
    pub count: usize,
    /// How much the cap allows.
    pub limit: usize,
}

/// A form in the dialogue that the work's dialect does not use.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DialectCard {
    /// The block of the part.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
    /// The dialogue line.
    pub quote: String,
    /// The form as written.
    pub form: String,
    /// `voseo`, `vosotros` or `both`.
    pub kind: String,
    /// The neutral form, when it is known.
    pub suggestion: Option<String>,
}

/// A part that tells a repeated phrase.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ResourcePart {
    /// The part's file.
    pub branch_id: String,
    /// The part's label.
    pub label: String,
    /// How often it tells the phrase.
    pub count: usize,
}

/// A character a trait is given to.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ResourceHolder {
    /// The root.
    pub root_id: String,
    /// Its name as the root declares it.
    pub name: String,
    /// The sentence that gives it the trait.
    pub quote: String,
    /// The part's file.
    pub branch_id: String,
    /// The part's label.
    pub label: String,
}

/// Something the work does again and again: a phrase told in several parts, or a trait given to
/// several characters.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ResourceCard {
    /// `phrase` or `trait`.
    pub kind: String,
    /// The phrase, or the trait's name.
    pub name: String,
    /// The parts that tell the phrase.
    pub parts: Vec<ResourcePart>,
    /// The characters that have the trait.
    pub holders: Vec<ResourceHolder>,
}

/// What a part says against the author's caps, its dialect and the work's repeated resources.
#[derive(Clone, Debug, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StyleReport {
    /// The caps the part goes past.
    pub cards: Vec<StyleCard>,
    /// The dialect of the work's dialogue, when one is set.
    pub dialect: Option<String>,
    /// The dialogue forms the dialect does not use.
    pub dialect_slips: Vec<DialectCard>,
    /// What the work repeats across parts, among the parts this one is.
    pub resources: Vec<ResourceCard>,
}

/// The caps file's text, or nothing when the author has none yet.
pub(crate) fn read_caps(space: &Path) -> String {
    std::fs::read_to_string(space.join(CAPS_FILE)).unwrap_or_default()
}

/// The names a work's folder answers to in the caps file: its title, then its folder name.
pub(crate) fn scopes(work: &Path) -> (String, String) {
    let folder = crate::space::folder_name(work);
    let source = std::fs::read_to_string(work.join("index.md")).unwrap_or_default();
    let title = field(split(&source).front, "title").unwrap_or_else(|| folder.clone());
    (title, folder)
}

/// The caps that apply to a work: the shared ones with the work's own over them.
pub(crate) fn caps_of(space: &Path, work: &Path) -> Caps {
    let file = read_caps(space);
    let (title, folder) = scopes(work);
    caps_in(&file, None).with(&caps_in(&file, Some(&[title.as_str(), folder.as_str()])))
}

fn kind_name(kind: StyleKind) -> &'static str {
    match kind {
        StyleKind::MeanSentence => "meanSentence",
        StyleKind::Comparison => "comparison",
        StyleKind::Chained => "chained",
        StyleKind::Forbidden => "forbidden",
        StyleKind::Limit => "limit",
    }
}

fn family(kind: DialectKind) -> &'static str {
    match kind {
        DialectKind::Voseo => "voseo",
        DialectKind::Vosotros => "vosotros",
        DialectKind::Both => "both",
    }
}

fn read_in(work: &Directory, relative: &str) -> Option<String> {
    String::from_utf8(work.read(Path::new(relative)).ok()?).ok()
}

fn scan_for(work: &Path, kit: &Kit) -> (Cow<'static, Kit>, Vec<tree::Node>) {
    let source = std::fs::read_to_string(work.join("index.md")).unwrap_or_default();
    let form = field(split(&source).front, "x-vivarium-form");
    let kit = for_form(kit, form.as_deref().unwrap_or_default()).into_owned();
    let nodes = tree::scan(work, &kit);
    (Cow::Owned(kit), nodes)
}

/// The parts of a work in its order: the file, the label and what the file holds.
fn parts_of(work: &Directory, kit: &Kit, nodes: &[tree::Node]) -> Vec<(String, String, Document)> {
    let Some(level) = kit.publishable_level.clone() else {
        return Vec::new();
    };
    nodes
        .iter()
        .filter(|node| node.level.id == level)
        .filter_map(|node| {
            let text = read_in(work, &node.id)?;
            Some((node.id.clone(), node.label.clone(), Document::parse(text)))
        })
        .collect()
}

/// What a part says against the caps that apply to its work. `names` are the work's root ids and
/// the names and aliases that stand for them.
pub(crate) fn report(
    space: &Path,
    work: &Path,
    kit: &Kit,
    names: &[(String, String)],
    branch: &str,
) -> Result<StyleReport, EngineError> {
    let caps = caps_of(space, work);
    // The id is only ever one of the branches the work holds: never a path the caller made up.
    let (kit, nodes) = scan_for(work, kit);
    if !nodes.iter().any(|node| node.id == branch) {
        return Err(EngineError::NotFound(branch.to_owned()));
    }
    let directory = Directory::open(work)?;
    let source =
        read_in(&directory, branch).ok_or_else(|| EngineError::NotFound(branch.to_owned()))?;
    let document = Document::parse(source);
    let mut out = StyleReport {
        cards: style_findings(&document, &caps)
            .into_iter()
            .map(card_of)
            .collect(),
        dialect: dialect_id(caps.dialect),
        ..StyleReport::default()
    };
    if let Some(dialect) = caps.dialect {
        out.dialect_slips = dialect_slips(&document, dialect)
            .into_iter()
            .map(slip_of)
            .collect();
    }
    let parts = parts_of(&directory, &kit, &nodes);
    if parts.iter().any(|(id, _, _)| id == branch) {
        out.resources = resources_of(&parts, &caps, names, branch);
    }
    Ok(out)
}

fn card_of(finding: vivarium_core::StyleFinding) -> StyleCard {
    StyleCard {
        kind: kind_name(finding.kind).to_owned(),
        block: finding.block,
        paragraph: finding.paragraph,
        quote: finding.quote,
        term: finding.term,
        count: finding.count,
        limit: finding.limit,
    }
}

fn slip_of(slip: vivarium_core::DialectSlip) -> DialectCard {
    DialectCard {
        block: slip.block,
        paragraph: slip.paragraph,
        quote: slip.quote,
        form: slip.form,
        kind: family(slip.kind).to_owned(),
        suggestion: slip.suggestion,
    }
}

/// The phrases the part tells again in other parts, and the traits it gives to a character when the work gives them to others.
fn resources_of(
    parts: &[(String, String, Document)],
    caps: &Caps,
    names: &[(String, String)],
    branch: &str,
) -> Vec<ResourceCard> {
    let labels: BTreeMap<&str, &str> = parts
        .iter()
        .map(|(id, label, _)| (id.as_str(), label.as_str()))
        .collect();
    let label_of = |id: &str| labels.get(id).copied().unwrap_or(id).to_owned();
    let texts: Vec<PartText> = parts
        .iter()
        .map(|(id, _, document)| PartText::of(id, document))
        .collect();
    let mut out: Vec<ResourceCard> = repeated_motifs(&texts, MOTIF_PARTS, MOTIFS)
        .into_iter()
        .filter(|motif| motif.parts.iter().any(|(id, _)| id == branch))
        .map(|motif| ResourceCard {
            kind: "phrase".to_owned(),
            name: motif.phrase,
            parts: motif
                .parts
                .into_iter()
                .map(|(id, count)| ResourcePart {
                    label: label_of(&id),
                    branch_id: id,
                    count,
                })
                .collect(),
            holders: Vec::new(),
        })
        .collect();
    if !caps.traits.is_empty() {
        out.extend(trait_cards(parts, caps, names, branch, &label_of));
    }
    out
}

fn trait_cards(
    parts: &[(String, String, Document)],
    caps: &Caps,
    names: &[(String, String)],
    branch: &str,
    label_of: &dyn Fn(&str) -> String,
) -> Vec<ResourceCard> {
    let matcher = MentionNames::new(names.iter().map(|(id, name)| (id.as_str(), name.as_str())));
    let shown = |root: &str| {
        names
            .iter()
            .find(|(id, _)| id == root)
            .map_or_else(|| root.to_owned(), |(_, name)| name.clone())
    };
    let mut by_trait: BTreeMap<String, BTreeMap<String, ResourceHolder>> = BTreeMap::new();
    let mut here: Vec<String> = Vec::new();
    for (id, _, document) in parts {
        for hit in trait_hits(document, &caps.traits, &matcher) {
            if id == branch && !here.contains(&hit.name) {
                here.push(hit.name.clone());
            }
            by_trait
                .entry(hit.name)
                .or_default()
                .entry(hit.root.clone())
                .or_insert_with(|| ResourceHolder {
                    name: shown(&hit.root),
                    root_id: hit.root,
                    quote: hit.quote,
                    label: label_of(id),
                    branch_id: id.clone(),
                });
        }
    }
    by_trait
        .into_iter()
        .filter(|(name, holders)| holders.len() >= 2 && here.contains(name))
        .map(|(name, holders)| ResourceCard {
            kind: "trait".to_owned(),
            name,
            parts: Vec::new(),
            holders: holders.into_values().collect(),
        })
        .collect()
}

/// The id of a dialect, for the screens.
pub(crate) fn dialect_id(dialect: Option<Dialect>) -> Option<String> {
    dialect.map(|dialect| dialect.id().to_owned())
}
