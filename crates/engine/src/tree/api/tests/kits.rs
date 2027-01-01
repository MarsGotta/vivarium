//! The kits Vivarium ships: «Narrativa larga», «Poemario» and «Texto breve». Each loads as data, each
//! starts a work of its own, and what a kind of writing has no use for (a plan, a timeline, scenes) is
//! left out and read as empty, never as an error. A poem is read line by line and its bytes stay.

mod norm;
mod unused_screens;
mod verse;

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::names;
use crate::engine::Engine;
use crate::kit::payload::TypeInfo;
use crate::kit::{self, KitData};
use crate::language::SpellingEdit;
use crate::language::api::norm::NormReport;
use crate::publishing::payload::BookChoice;
use crate::store::Directory;
use crate::story::presence::{PresenceProposal, PresenceScope};
use crate::team::proposals::{Presence, PresenceOutcome as Outcome};
use crate::text::payload::{Block, BlockEdit, NormKind, Run};
use crate::text::scenes::SceneAction;
use crate::tree::draft::{RootDecision, RootIdea, RootIdeaCard, TreeDetails, TreeDraft, Zeed};

type Test = Result<(), Box<dyn Error>>;

const POEM: &str = "---\ntype: Branch\nx-vivarium-level: poema\nstatus: draft\ntitle: La orilla\n---\n\nEl agua vuelve  \nsin pedir permiso  \n    a la arena.\n\nSola.\n\nOtra estrofa,\ncon su eco.\n";

fn space() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-12T12:00:00Z".to_owned())?;
    engine.open_space(dir.path());
    Ok((dir, engine))
}

fn draft(kit: &str, form: &str, name: &str, roots: &[(&str, &str)]) -> TreeDraft {
    TreeDraft {
        id: format!("draft-{kit}"),
        details: TreeDetails {
            name: name.to_owned(),
            kit_id: kit.to_owned(),
            form: form.to_owned(),
            levels: None,
        },
        zeed: Zeed {
            premise: "Una premisa.".to_owned(),
            central_problem: String::new(),
            intention: String::new(),
        },
        turns: Vec::new(),
        authored: Vec::new(),
        roots: roots
            .iter()
            .map(|(type_id, root)| RootIdeaCard {
                idea: RootIdea {
                    by: None,
                    type_id: (*type_id).to_owned(),
                    name: (*root).to_owned(),
                    description: "Una descripción.".to_owned(),
                },
                decision: RootDecision::Accepted,
            })
            .collect(),
        saved: None,
    }
}

fn created(
    kit: &str,
    form: &str,
    name: &str,
    roots: &[(&str, &str)],
) -> Result<(tempfile::TempDir, Engine, String), Box<dyn Error>> {
    let (dir, engine) = space()?;
    engine.create_tree(&draft(kit, form, name, roots))?;
    let id = names::folder_slug(name);
    Ok((dir, engine, id))
}

fn lines(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { runs, .. } => runs.iter().map(|run| run.text.as_str()).collect(),
            Block::Rich { .. } => "<rich>".to_owned(),
            Block::Media { text, .. } => text.clone(),
            Block::Fixed { text, .. } => text.clone(),
        })
        .collect()
}

fn paragraph(id: &str, text: &str) -> BlockEdit {
    BlockEdit::Paragraph {
        id: Some(id.to_owned()),
        runs: vec![Run {
            text: text.to_owned(),
            ..Run::default()
        }],
    }
}

fn root_labels(data: &KitData) -> Vec<&str> {
    data.root_types
        .iter()
        .map(|kind| kind.label.as_str())
        .collect()
}

fn lens_ids(data: &KitData) -> Vec<&str> {
    data.review_lenses
        .iter()
        .map(|criterion| criterion.lens.id.as_str())
        .collect()
}

#[test]
fn e149_the_app_ships_free_beside_the_other_kits_and_each_loads() -> Test {
    let kits = kit::registry();
    let ids: Vec<&str> = kits.iter().map(|data| data.kit.id.as_str()).collect();
    assert_eq!(
        ids,
        ["long-form-narrative", "poetry", "short-prose", "free"]
    );
    let names: Vec<&str> = kits.iter().map(|data| data.kit.name.as_str()).collect();
    assert_eq!(
        names,
        ["Narrativa larga", "Poemario", "Texto breve", "Libre"]
    );
    assert_eq!(kit::default_kit()?.kit.id, "long-form-narrative");
    Ok(())
}

#[test]
fn the_poemario_has_collections_series_and_poems_that_are_verse() -> Test {
    let data = kit::kit_data("poetry").ok_or("no poetry kit")?;
    let types = &data.kit.types;
    let collection = data.kit.node_type("coleccion").ok_or("no collection")?;
    assert!(collection.groups);
    assert!(!collection.publishable);
    assert!(!collection.verse);
    assert_eq!(collection.label, "Colección");
    let series = data.kit.node_type("serie").ok_or("no series")?;
    assert!(!series.publishable);
    assert!(!series.groups);
    assert_eq!(series.children, ["poema"]);
    let poem = data.kit.node_type("poema").ok_or("no poem")?;
    assert!(poem.publishable);
    assert!(poem.verse);
    assert!(!poem.has_scenes);
    assert!(!poem.holds_plan);
    assert!(!poem.spans_days);
    assert!(!poem.numbered());
    assert_eq!(types.iter().filter(|kind| kind.verse).count(), 1);
    Ok(())
}

#[test]
fn the_poemario_keeps_the_roots_and_the_lenses_of_a_poem() -> Test {
    let data = kit::kit_data("poetry").ok_or("no poetry kit")?;
    assert_eq!(
        root_labels(data),
        ["Motivo", "Imagen", "Lugar", "Persona", "Decisión"],
        "the roots a poem keeps, and the decisions of every work"
    );
    assert_eq!(
        lens_ids(data),
        ["rhythm", "image", "voice", "polish", "norm"]
    );
    assert_eq!(data.voice.id, "poetry");
    Ok(())
}

#[test]
fn the_texto_breve_has_texts_with_scenes_and_optional_sections() -> Test {
    let data = kit::kit_data("short-prose").ok_or("no short-prose kit")?;
    let text = data.kit.node_type("texto").ok_or("no text")?;
    assert!(text.publishable && text.has_scenes && !text.verse);
    let section = data.kit.node_type("seccion").ok_or("no section")?;
    assert!(section.groups && !section.publishable);
    assert_eq!(section.children, ["texto", "texto-en-lineas"]);
    // The text in lines is the same text with its line breaks shown as the author wrote them.
    let lined = data
        .kit
        .node_type("texto-en-lineas")
        .ok_or("no text in lines")?;
    assert!(lined.publishable && lined.has_scenes && lined.verse);
    Ok(())
}

#[test]
fn the_novel_gathers_threads_and_arcs_under_one_heading_of_the_navigator_and_the_others_stand_alone()
-> Test {
    let data = kit::kit_data("long-form-narrative").ok_or("no long-form kit")?;
    let heading = |id: &str| {
        data.root_types
            .iter()
            .find(|kind| kind.id == id)
            .and_then(|kind| kind.navigator_group.as_deref())
    };
    assert_eq!(heading("Thread"), Some("Hilos y arcos"));
    assert_eq!(heading("Arc"), Some("Hilos y arcos"));
    assert_eq!(heading("Character"), None);
    Ok(())
}

#[test]
fn the_texto_breve_keeps_the_roots_and_the_lenses_of_a_short_text() -> Test {
    let data = kit::kit_data("short-prose").ok_or("no short-prose kit")?;
    assert_eq!(
        root_labels(data),
        ["Personaje", "Lugar", "Objeto", "Relación", "Decisión"]
    );
    assert!(data.root_types.iter().any(|kind| kind.relation));
    assert!(data.root_types.iter().any(|kind| kind.relation_member));
    assert_eq!(
        lens_ids(data),
        ["craft", "voice", "polish", "continuity", "norm"]
    );
    assert!(
        data.review_lenses
            .iter()
            .any(|criterion| criterion.lens.at_check)
    );
    Ok(())
}

#[test]
fn what_a_kit_has_no_use_for_reads_as_nothing() -> Test {
    for id in ["poetry", "short-prose"] {
        let kit = &kit::kit_data(id).ok_or("no kit")?.kit;
        assert!(kit::story(kit).is_none(), "{id} has no story time");
        assert!(kit::publish_facts(kit).is_none(), "{id}");
        let scenes = kit::scenes(kit);
        assert!(scenes.timeline.after_cues.is_empty(), "{id}");
        assert!(kit::functions(kit).arc_type.is_empty(), "{id}");
        let practice = kit::preparation(kit).ok_or("no practice")?;
        assert!(
            practice.plan_label.is_empty() && practice.knowledge.is_empty(),
            "{id}"
        );
        assert!(
            !practice.practice_guide.is_empty(),
            "{id}: the practice is the author's"
        );
        assert!(
            kit::decisions(kit).is_some(),
            "{id}: every work has a notebook"
        );
        assert!(
            !kit.types
                .iter()
                .any(|kind| kind.holds_plan || kind.spans_days),
            "{id}"
        );
    }
    Ok(())
}

#[test]
fn the_new_work_screen_offers_every_kit_with_its_name_description_and_forms() -> Test {
    let (_dir, engine) = space()?;
    let options = engine.new_tree_options()?;
    let kits: Vec<(&str, &str, &str)> = options
        .kits
        .iter()
        .map(|kit| (kit.id.as_str(), kit.name.as_str(), kit.description.as_str()))
        .collect();
    assert_eq!(
        kits,
        [
            (
                "long-form-narrative",
                "Narrativa larga",
                "Novela y ficción por entregas"
            ),
            (
                "poetry",
                "Poemario",
                "Poemas sueltos y colecciones de poemas"
            ),
            (
                "short-prose",
                "Texto breve",
                "Cuentos, relatos, cartas y prosa poética"
            ),
            ("free", "Libre", "Cualquier texto, a tu manera"),
        ]
    );
    for kit in &options.kits {
        assert!(
            kit.forms.iter().any(|form| form.id == kit.default_form),
            "{}",
            kit.id
        );
        assert!(!kit.root_types.is_empty() && !kit.opening_question.is_empty());
    }
    Ok(())
}

/// A work of `kit` made as the author makes it: with the roots she accepted, then opened.
fn assert_created_and_opened(
    (kit, form, name): (&str, &str, &str),
    roots: &[(&str, &str)],
    kit_name: &str,
    types: &[&str],
) -> Test {
    let (dir, engine, id) = created(kit, form, name, roots)?;
    let work = dir.path().join(&id);
    let index = fs::read_to_string(work.join("index.md"))?;
    assert!(
        index.contains(&format!("x-vivarium-kit: \"{kit}\"")),
        "{kit}: {index}"
    );
    let story = kit == "long-form-narrative";
    assert_eq!(
        work.join("outline.md").is_file(),
        story,
        "{kit}: only a kit with a plan keeps an outline"
    );
    let view = engine.open_work(&id)?;
    assert_eq!(view.kit_name.as_deref(), Some(kit_name));
    let known: Vec<&str> = view.types.iter().map(|kind| kind.id.as_str()).collect();
    for expected in types {
        assert!(known.contains(expected), "{kit}: {known:?}");
    }
    let catalogue = engine.list_roots(&id)?;
    assert_eq!(
        catalogue.roots.len(),
        roots.len(),
        "{kit}: the roots the author accepted are kept"
    );
    assert!(!view.readings.is_empty(), "{kit}");
    assert_eq!(view.story_time, story, "{kit}: only a story has a timeline");
    assert_eq!(
        view.point_of_view,
        kit != "poetry",
        "{kit}: a poem has no point of view"
    );
    assert_eq!(
        view.readings.iter().any(|reading| reading.id == "story"),
        kit != "poetry",
        "{kit}: a poem has no facts to keep consistent"
    );
    assert!(
        story
            || view
                .documents
                .iter()
                .all(|document| format!("{:?}", document.kind) != "Outline"),
        "{kit}: no plan to read in a work that holds none"
    );
    Ok(())
}

#[test]
fn a_poemario_is_created_with_its_roots_and_opens_with_its_own_words() -> Test {
    assert_created_and_opened(
        ("poetry", "collection", "Orillas"),
        &[("Motif", "El mar"), ("Image", "Una lámpara")],
        "Poemario",
        &["coleccion", "serie", "poema"],
    )
}

#[test]
fn a_texto_breve_is_created_with_its_roots_and_opens_with_its_own_words() -> Test {
    assert_created_and_opened(
        ("short-prose", "collection", "Cuentos de casa"),
        &[("Character", "Nora"), ("Place", "La cocina")],
        "Texto breve",
        &["seccion", "texto"],
    )
}

#[test]
fn a_narrativa_larga_is_still_created_with_its_roots_and_opens() -> Test {
    assert_created_and_opened(
        ("long-form-narrative", "serial", "Mareas"),
        &[("Character", "Iris")],
        "Narrativa larga",
        &["episode", "chapter", "part"],
    )
}

#[test]
fn a_work_cannot_be_started_with_a_form_of_another_kit() -> Test {
    let (_dir, engine) = space()?;
    let bad = draft("poetry", "serial", "Mareas", &[]);
    assert!(engine.create_tree(&bad).is_err());
    let unknown = draft("sonnets", "collection", "Mareas", &[]);
    assert!(engine.create_tree(&unknown).is_err());
    Ok(())
}

fn poem_work() -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let (dir, engine, id) = created("poetry", "collection", "Orillas", &[])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("poema"))?.id;
    fs::write(dir.path().join(&id).join(&file), POEM)?;
    engine.open_work(&id)?;
    Ok((dir, engine, id, file))
}

/// The author says that the texts of type `kind` are verse.
pub(crate) fn becomes_verse(engine: &Engine, id: &str, kind: &str) -> Test {
    let types = engine.open_work(id)?.types;
    let found = types.into_iter().find(|one| one.id == kind);
    let verse = TypeInfo {
        verse: true,
        ..found.ok_or("no type")?
    };
    engine.save_work_type(id, &verse)?;
    Ok(())
}
