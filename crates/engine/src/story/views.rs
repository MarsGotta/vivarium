//! The views of a work, «Vistas» in the Árbol (P28, «Las vistas salen solas»): each one shows only when it has something to
//! show. Everything here is read from the author's files; nothing of them is written.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::{Config, TS};
use vivarium_core::{Kit, RootHeader, split};

use crate::base::error::EngineError;
use crate::kit::species::read_species;
use crate::kit::{self, StoryConfig};
use crate::roots::{RootSource, root_sources};
use crate::store::{Directory, Store, read_setting, write_setting};
use crate::story::index::{first_dated, moment_of, placed};
use crate::tree;

/// A view of the work, in the order «Vistas» lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ViewKind {
    Chronology,
    Discoveries,
    Material,
    Calendar,
}

/// The first view that appears in a work, said once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewNews {
    pub view: ViewKind,
    /// What has the date that brought Cronología.
    pub dated: Option<String>,
}

/// What «Vistas» holds in a work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkViews {
    /// The views that have something to show, in their order.
    pub shown: Vec<ViewKind>,
    /// What the work calls its material.
    pub material_name: String,
    /// How much it keeps, in the work's words: «8 episodios», or the number alone.
    pub material_count: Option<String>,
    /// How many roots have a date of their own, and how many say who knows them.
    pub dated_roots: u32,
    pub knowing_roots: u32,
    /// Whether the line stands open.
    pub open: bool,
    /// Whether Descubrimientos was last looked at as «Recorrido».
    pub route: bool,
    /// The view to tell her about, when one has just appeared for the first time.
    pub news: Option<ViewNews>,
}

/// The declarations of the views' payloads, for the UI's bindings.
pub(crate) fn declarations(cfg: &Config) -> [String; 3] {
    [
        ViewKind::decl(cfg),
        ViewNews::decl(cfg),
        WorkViews::decl(cfg),
    ]
}

/// What the files of a work say of its views.
pub(crate) struct Found {
    pub(crate) dated: Option<String>,
    /// Whether some root says who knows it.
    pub(crate) knowers: bool,
    /// How many roots have a date, and how many say who knows them.
    pub(crate) counts: (u32, u32),
    /// How many things the work keeps as material.
    pub(crate) material: usize,
    pub(crate) installments: bool,
}

impl Found {
    pub(crate) fn shown(&self) -> Vec<ViewKind> {
        [
            (self.dated.is_some(), ViewKind::Chronology),
            (self.knowers, ViewKind::Discoveries),
            (self.material > 0, ViewKind::Material),
            (self.installments, ViewKind::Calendar),
        ]
        .into_iter()
        .filter_map(|(has, view)| has.then_some(view))
        .collect()
    }
}

/// Reads the work once: the roots' headers, and its parts only when no root has a date.
pub(crate) fn read(work: &Directory, kit: &Kit) -> Found {
    let sources = root_sources(work);
    let story = kit::story(kit);
    let (dated, counts) = roots(&sources, story.as_ref(), &kit::date_reader(kit));
    let dated = dated.or_else(|| {
        story.as_ref()?;
        let nodes = tree::scan_open(work, kit);
        first_dated(work, &nodes, &kit::view_words(kit))
    });
    Found {
        dated,
        knowers: counts.1 > 0,
        counts,
        material: files(work, vivarium_core::CANON_FOLDER) + files(work, "material"),
        installments: kit::installments(kit, work.path()),
    }
}

/// The name of the first root the Cronología would hold, and whether any says who knows it.
fn roots(
    sources: &[RootSource],
    story: Option<&StoryConfig>,
    reads: &dyn Fn(&str) -> bool,
) -> (Option<String>, (u32, u32)) {
    let mut dated = None;
    let mut counts = (0_u32, 0_u32);
    for source in sources {
        let Some(header) = RootHeader::read(split(&source.source).front) else {
            continue;
        };
        let summary = source.summary(&header);
        if summary.deprecated || summary.malformed {
            continue;
        }
        counts.1 += u32::from(header.says_who_knows());
        if is_dated(source, &header, (story, &summary.type_id), reads) {
            counts.0 += 1;
            dated.get_or_insert(summary.name);
        }
    }
    (dated, counts)
}

/// An event of the kit counts with any words for its moment; any other root only with a moment
/// that is understood or arranged.
fn is_dated(
    source: &RootSource,
    header: &RootHeader<'_>,
    (story, type_id): (Option<&StoryConfig>, &str),
    reads: &dyn Fn(&str) -> bool,
) -> bool {
    let arranged = story.is_some_and(|story| header.integer(&story.arranged).is_some());
    match story.filter(|story| story.event_type == type_id) {
        Some(story) => {
            let says = header.text(&story.when);
            moment_of(&source.source).is_some()
                || says.is_some_and(|words| !words.trim().is_empty())
        }
        None => placed(&source.source, arranged, reads),
    }
}

/// How many Markdown files a folder of the work holds.
fn files(work: &Directory, folder: &str) -> usize {
    work.entries(Path::new(folder))
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, is_directory)| {
            let name = name.to_string_lossy();
            !is_directory && !name.starts_with('.') && name.ends_with(".md")
        })
        .count()
}

/// What the work calls its material and how it counts it: its species' word; else, for a work that already keeps a canon, the
/// word of its kit; else the base one.
pub(crate) fn material_words(work: &Directory, kit: &Kit, kept: usize) -> (String, Option<String>) {
    let earlier = (files(work, vivarium_core::CANON_FOLDER) > 0)
        .then(|| kit::material_words(kit))
        .flatten();
    // What was added since is not one of the canon's episodes: the two together are counted bare.
    let nouns = earlier.filter(|_| files(work, "material") == 0);
    let name = kit::species_word(work.path(), "x-vivarium-material-name")
        .or_else(|| earlier.map(|words| words.name.clone()))
        .unwrap_or_else(|| read_species("").material_name);
    let count = (kept > 0).then(|| {
        nouns.map_or_else(
            || kept.to_string(),
            |words| {
                let noun = if kept == 1 { &words.one } else { &words.many };
                format!("{kept} {noun}")
            },
        )
    });
    (name, count)
}

/// What a work remembers of its «Vistas»: whether the line stands open, which views it has had and whether the one notice of a
/// view that appears was said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ViewsMemory {
    pub(crate) open: bool,
    pub(crate) told: bool,
    pub(crate) seen: Vec<ViewKind>,
    /// Whether Descubrimientos was last looked at as «Recorrido».
    pub(crate) route: bool,
}

/// The key of the space's settings: what each work remembers, by its id.
const VIEWS: &str = "views";

/// What the space keeps of the views of a work.
pub(crate) fn memory(root: &Path, work_id: &str) -> Result<Option<ViewsMemory>, EngineError> {
    let works: Option<Value> = read_setting(root, VIEWS)?;
    Ok(works
        .as_ref()
        .and_then(|works| works.get(work_id))
        .and_then(|value| serde_json::from_value(value.clone()).ok()))
}

/// Keeps what a work remembers of its views, once the author did something that is worth remembering.
pub(crate) fn keep_memory(
    root: &Path,
    store: &mut Store,
    work_id: &str,
    memory: &ViewsMemory,
) -> Result<(), EngineError> {
    let mut works: Map<String, Value> = read_setting(root, VIEWS)?.unwrap_or_default();
    let kept = serde_json::to_value(memory).map_err(std::io::Error::other)?;
    works.insert(work_id.to_owned(), kept);
    write_setting(root, store, VIEWS, Some(&works))?;
    Ok(())
}
