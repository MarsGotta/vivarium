//! The kits Vivarium ships: «Narrativa larga», «Poemario» and «Texto breve». Each loads as data, each
//! starts a work of its own, and what a kind of writing has no use for (a plan, a timeline, scenes) is
//! left out and read as empty, never as an error. A poem is read line by line and its bytes stay.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use super::{Engine, lock};
use crate::engine::new_tree::{RootDecision, RootIdea, RootIdeaCard, TreeDetails, TreeDraft, Zeed};
use crate::payload::{Block, BlockEdit, Run};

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
    let id = crate::roots::folder_slug(name);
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

fn root_labels(data: &crate::kit::KitData) -> Vec<&str> {
    data.root_types
        .iter()
        .map(|kind| kind.label.as_str())
        .collect()
}

fn lens_ids(data: &crate::kit::KitData) -> Vec<&str> {
    data.review_lenses
        .iter()
        .map(|criterion| criterion.lens.id.as_str())
        .collect()
}

#[test]
fn e149_the_app_ships_free_beside_the_other_kits_and_each_loads() -> Test {
    let kits = crate::kit::registry();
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
    assert_eq!(crate::kit::default_kit()?.kit.id, "long-form-narrative");
    Ok(())
}

#[test]
fn the_poemario_has_collections_series_and_poems_that_are_verse() -> Test {
    let data = crate::kit::kit_data("poetry").ok_or("no poetry kit")?;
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
    let data = crate::kit::kit_data("poetry").ok_or("no poetry kit")?;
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
    let data = crate::kit::kit_data("short-prose").ok_or("no short-prose kit")?;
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
    let data = crate::kit::kit_data("long-form-narrative").ok_or("no long-form kit")?;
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
    let data = crate::kit::kit_data("short-prose").ok_or("no short-prose kit")?;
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
        let kit = &crate::kit::kit_data(id).ok_or("no kit")?.kit;
        assert!(crate::kit::story(kit).is_none(), "{id} has no story time");
        assert!(crate::kit::publish_facts(kit).is_none(), "{id}");
        let scenes = crate::kit::scenes(kit);
        assert!(scenes.timeline.after_cues.is_empty(), "{id}");
        assert!(crate::kit::functions(kit).arc_type.is_empty(), "{id}");
        let practice = crate::kit::preparation(kit).ok_or("no practice")?;
        assert!(
            practice.plan_label.is_empty() && practice.knowledge.is_empty(),
            "{id}"
        );
        assert!(
            !practice.practice_guide.is_empty(),
            "{id}: the practice is the author's"
        );
        assert!(
            crate::kit::decisions(kit).is_some(),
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

#[test]
fn a_poem_opens_line_by_line_with_its_indentation() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    let view = engine.open_branch(&id, &file)?;
    assert!(view.level.verse && view.level.publishable);
    assert_eq!(
        lines(&view.blocks),
        [
            "El agua vuelve\nsin pedir permiso\n    a la arena.",
            "Sola.",
            "Otra estrofa,\ncon su eco."
        ]
    );
    Ok(())
}

#[test]
fn saving_a_poem_with_no_edit_leaves_its_bytes_and_one_edited_line_changes_only_that_line() -> Test
{
    let (dir, engine, id, file) = poem_work()?;
    let path = dir.path().join(&id).join(&file);
    let view = engine.open_branch(&id, &file)?;
    let same: Vec<BlockEdit> = view
        .blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => BlockEdit::Paragraph {
                id: Some(id.clone()),
                runs: runs.clone(),
            },
            _ => unreachable!("a poem holds only paragraphs"),
        })
        .collect();
    let receipt = engine.save_branch(&id, &file, same, &view.revision, false, None)?;
    assert_eq!(fs::read_to_string(&path)?, POEM);
    let Block::Paragraph { id: first, .. } = &view.blocks[0] else {
        return Err("no first stanza".into());
    };
    let edits = vec![
        paragraph(first, "El agua vuelve\nsin pedir perdón\n    a la arena."),
        paragraph("b1", "Sola."),
        paragraph("b2", "Otra estrofa,\ncon su eco."),
    ];
    let again = engine.open_branch(&id, &file)?;
    engine.save_branch(&id, &file, edits, &receipt.revision, false, None)?;
    assert_eq!(
        fs::read_to_string(&path)?,
        POEM.replace("sin pedir permiso  ", "sin pedir perdón  ")
    );
    assert_eq!(again.revision, receipt.revision);
    Ok(())
}

#[test]
fn a_line_added_while_writing_is_a_single_newline_and_a_stanza_is_a_blank_line() -> Test {
    let (dir, engine, id, file) = poem_work()?;
    let path = dir.path().join(&id).join(&file);
    let view = engine.open_branch(&id, &file)?;
    let ids: Vec<String> = view
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    let edits = vec![
        paragraph(
            &ids[0],
            "El agua vuelve\nsin pedir permiso\n    a la arena.",
        ),
        paragraph(&ids[1], "Sola.\nMuy sola."),
        paragraph(&ids[2], "Otra estrofa,\ncon su eco."),
        paragraph("nueva", "Una estrofa nueva,\n  con sangría\ny cierre"),
    ];
    engine.save_branch(&id, &file, edits, &view.revision, false, None)?;
    let written = fs::read_to_string(&path)?;
    assert_eq!(
        written,
        POEM.replace("Sola.\n", "Sola.\nMuy sola.\n")
            + "\nUna estrofa nueva,\n  con sangría\ny cierre\n"
    );
    assert!(!written.contains("sola.  \n") && !written.contains("\\\n"));
    let reopened = engine.open_branch(&id, &file)?;
    assert_eq!(lines(&reopened.blocks)[1], "Sola.\nMuy sola.");
    assert_eq!(
        lines(&reopened.blocks)[3],
        "Una estrofa nueva,\n  con sangría\ny cierre"
    );
    Ok(())
}

#[test]
fn the_norm_leaves_the_two_spaces_that_end_a_verse_alone() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    engine.open_branch(&id, &file)?;
    let report = engine.check_norm(&id, &file, "2026-12-12")?;
    assert!(report.slips.is_empty(), "{:?}", report.slips);
    Ok(())
}

fn assert_calm(engine: &Engine, id: &str, first: &str) -> Test {
    let timeline = engine.work_timeline(id, None, None)?;
    assert!(!timeline.supported, "the timeline says so, calmly");
    assert!(timeline.events.is_empty() && timeline.threads.is_empty());
    assert_other_screens_calm(engine, id, first)
}

fn assert_other_screens_calm(engine: &Engine, id: &str, first: &str) -> Test {
    engine.work_map(id, None, None)?;
    assert!(engine.work_calendar(id)?.entries.is_empty());
    assert!(engine.story_setups(id)?.items.is_empty());
    engine.story_functions(id)?;
    assert!(
        engine
            .story_warnings(id, first)
            .map_or(true, |found| found.is_empty())
    );
    engine.work_metrics(id, None)?;
    engine.project_health(id)?;
    engine.notebook(id)?;
    assert!(engine.plot_decisions(id)?.is_empty());
    Ok(())
}

#[test]
fn the_screens_a_poem_has_nothing_for_stay_calm() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    engine.open_branch(&id, &file)?;
    assert_calm(&engine, &id, &file)?;
    if let Some(prepared) = engine.branch_preparation(&id, &file)? {
        assert!(prepared.plan.is_none(), "a poem has no plan to read");
    }
    let close = engine.cycle_close(&id, &file)?;
    assert!(close.plan_label.is_none(), "a poem has no plan to close");
    let notebook = engine.notebook(&id)?;
    let kinds: Vec<&str> = notebook
        .sections
        .iter()
        .map(|section| section.kind.as_str())
        .collect();
    assert_eq!(
        kinds,
        ["decision", "revision", "note"],
        "no ledger of who knows what"
    );
    Ok(())
}

#[test]
fn the_screens_a_short_text_has_nothing_for_stay_calm() -> Test {
    let (dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    fs::write(
        dir.path().join(&id).join(&file),
        "---\ntype: Branch\nx-vivarium-level: texto\nstatus: draft\ntitle: Nada\n---\n\nNora esperó.\n\n* * *\n\nLlegó la noche.\n",
    )?;
    engine.open_work(&id)?;
    let view = engine.open_branch(&id, &file)?;
    assert!(!view.level.verse && view.level.has_scenes);
    assert_eq!(view.scenes.len(), 2);
    assert_calm(&engine, &id, &file)?;
    let notebook = engine.notebook(&id)?;
    assert_eq!(notebook.sections.len(), 3);
    Ok(())
}

#[test]
fn a_work_reads_the_voice_of_its_own_kind_of_writing_from_the_space() -> Test {
    let (_dir, engine, id, _file) = poem_work()?;
    let work = lock(&engine.state).work(&id)?;
    assert_eq!(engine.voice_kind_for(&work).id, "poetry");
    assert_eq!(engine.voice_kind_for(Path::new("/no/work")).id, "narrative");
    Ok(())
}

const READS: [&str; 15] = [
    "search_work",
    "list_roots",
    "query_graph",
    "list_branches",
    "read_timeline",
    "read_story_state",
    "read_setups",
    "read_character_functions",
    "read_knowledge",
    "read_scene_checks",
    "read_decisions",
    "read_voice",
    "read_craft_metrics",
    "read_notebook",
    "read_where_we_are",
];

/// Every read an agent may make of a work whose kit leaves out the story: answered, or refused in
/// words, and never a panic.
fn assert_agents_read_calmly(engine: &Engine, id: &str, branch: &str) -> Test {
    engine.serve_work(id);
    engine.open_branch(id, branch)?;
    let vivarium = lock(&engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    for name in READS {
        let answer = vivarium.try_tool(name, serde_json::Map::new());
        let said = super::tool_server_tests::text(&answer);
        assert!(
            answer.is_error != Some(true) || !said.trim().is_empty(),
            "{name} refused without a word"
        );
    }
    Ok(())
}

#[test]
fn the_agents_read_a_poem_work_without_a_panic_or_an_empty_answer() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    assert_agents_read_calmly(&engine, &id, &file)
}

#[test]
fn the_agents_read_a_short_text_work_without_a_panic_or_an_empty_answer() -> Test {
    let (_dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    assert_agents_read_calmly(&engine, &id, &file)
}

const SLIP_HEAD: &str =
    "---\ntype: Branch\nx-vivarium-level: texto\nstatus: draft\ntitle: Nada\n---\n\n";
const SLIP_BODY: &str = "Nora dijo \"vamos\" y se fue.\n\nLuego pensó \"nunca\" otra vez.\n";

/// A short text with two slips of the norm, open, and its path.
fn two_slips() -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let (dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    fs::write(
        dir.path().join(&id).join(&file),
        format!("{SLIP_HEAD}{SLIP_BODY}"),
    )?;
    engine.open_work(&id)?;
    engine.open_branch(&id, &file)?;
    Ok((dir, engine, id, file))
}

#[test]
fn fixing_one_norm_slip_leaves_the_others_as_the_author_wrote_them() -> Test {
    let (dir, engine, id, file) = two_slips()?;
    let report = engine.check_norm(&id, &file, "2026-12-12")?;
    assert_eq!(report.slips.len(), 2, "{:?}", report.slips);
    engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[1..=1]),
    )?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    let expected = SLIP_BODY.replace("\"nunca\"", "«nunca»");
    assert_eq!(written, format!("{SLIP_HEAD}{expected}"));
    Ok(())
}

const DASH_AND_QUOTES: &str = "-Vamos, dijo Nora.\n\nLuego pensó \"nunca\" otra vez.\n";

/// A text with a dash slip and a quotes slip, checked; and then the author turns the dash rule off in Settings.
type Changed = (tempfile::TempDir, Engine, String, String, crate::NormReport);

fn after_a_rule_changed() -> Result<Changed, Box<dyn Error>> {
    let (dir, engine, id, file) = two_slips()?;
    fs::write(
        dir.path().join(&id).join(&file),
        format!("{SLIP_HEAD}{DASH_AND_QUOTES}"),
    )?;
    engine.open_work(&id)?;
    engine.open_branch(&id, &file)?;
    let report = engine.check_norm(&id, &file, "2026-12-12")?;
    assert_eq!(report.slips.len(), 2, "{:?}", report.slips);
    engine.spelling_settings(Some(crate::SpellingEdit::NormRule {
        rule: crate::payload::NormKind::Dash,
        enabled: false,
    }))?;
    Ok((dir, engine, id, file, report))
}

#[test]
fn a_slip_is_found_by_what_it_is_when_a_rule_changed_since_the_check() -> Test {
    let (dir, engine, id, file, report) = after_a_rule_changed()?;
    // Its place in the list moved from 1 to 0; the quotes are still the slip fixed, and nothing else.
    engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[1..=1]),
    )?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    assert_eq!(
        written,
        format!(
            "{SLIP_HEAD}{}",
            DASH_AND_QUOTES.replace("\"nunca\"", "«nunca»")
        )
    );
    Ok(())
}

#[test]
fn a_slip_that_is_no_longer_there_is_refused_and_no_other_is_fixed_in_its_place() -> Test {
    let (dir, engine, id, file, report) = after_a_rule_changed()?;
    let refused = engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[0..=0]),
    );
    assert!(matches!(
        refused,
        Err(crate::EngineError::ExternalEditConflict)
    ));
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    assert_eq!(written, format!("{SLIP_HEAD}{DASH_AND_QUOTES}"));
    Ok(())
}

#[test]
fn the_slip_left_is_still_fixed_by_the_fix_of_them_all() -> Test {
    let (dir, engine, id, file) = two_slips()?;
    let first = engine.check_norm(&id, &file, "2026-12-12")?;
    engine.fix_norm(&id, &file, &first.revision, None, Some(&first.slips[1..=1]))?;
    let again = engine.check_norm(&id, &file, "2026-12-12")?;
    assert_eq!(again.slips.len(), 1);
    engine.fix_norm(&id, &file, &again.revision, None, None)?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    let all = SLIP_BODY
        .replace("\"nunca\"", "«nunca»")
        .replace("\"vamos\"", "«vamos»");
    assert_eq!(written, format!("{SLIP_HEAD}{all}"));
    Ok(())
}
