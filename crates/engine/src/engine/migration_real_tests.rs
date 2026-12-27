//! Bringing in a folder shaped like a real author's: one file per episode, a guide with a status table, a
//! bible of mixed kinds, a cast file, a generated graph, an index of its own, a voice skill and a narrative
//! guide beside the folder. The fixture "legacy-serial-space" holds invented text only.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::Engine;
use crate::ai::migration::{Group, Item, Proposal};
use crate::migration::{BibleKind, FileDecision, GroupDecision, GroupKind, MigrationStage};

pub(super) type Test = Result<(), Box<dyn Error>>;

pub(super) const FOLDER: &str = "faro";

pub(super) fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

pub(super) fn git(space: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .current_dir(space)
        .output()?;
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// One file of the space: its path inside it and its bytes.
fn file_of(root: &Path, path: &Path) -> Result<(String, Vec<u8>), Box<dyn Error>> {
    Ok((
        path.strip_prefix(root)?.to_string_lossy().into_owned(),
        fs::read(path)?,
    ))
}

/// What a folder holds, without git's and Vivarium's own folders: its files and its folders.
fn entries(folder: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Box<dyn Error>> {
    let (mut files, mut folders) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" || name == ".vivarium" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        } else {
            files.push(entry.path());
        }
    }
    Ok((files, folders))
}

pub(super) fn files(space: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut out = BTreeMap::new();
    let mut pending = vec![space.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let (found, inner) = entries(&folder)?;
        pending.extend(inner);
        for path in found {
            out.extend([file_of(space, &path)?]);
        }
    }
    // The `.gitignore` a bring-in adds to a space that had none is its own, and not part of what is compared.
    out.remove(".gitignore");
    Ok(out)
}

pub(super) fn started() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

pub(super) fn text(
    files: &BTreeMap<String, Vec<u8>>,
    path: &str,
) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(
        files.get(path).ok_or(format!("{path} is missing"))?.clone(),
    )?)
}

/// Fails when a file of the converted space lacks one of the words, or holds one it must not.
pub(super) fn holds(
    files: &BTreeMap<String, Vec<u8>>,
    path: &str,
    has: &[&str],
    lacks: &[&str],
) -> Test {
    let text = text(files, path)?;
    for word in has {
        assert!(text.contains(word), "{path} does not say {word:?}");
    }
    for word in lacks {
        assert!(!text.contains(word), "{path} says {word:?}");
    }
    Ok(())
}

/// A fresh space, converted as the author of the folder would convert it.
fn converted_files() -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    files(&space)
}

fn propose(engine: &Engine, space: &Path) -> Test {
    let mut state = super::lock(&engine.state);
    migration_start(&mut state, space, engine)?;
    let proposal = Proposal {
        group: Group::Relationships,
        source: "biblia/07-relaciones.md".to_owned(),
        items: vec![Item {
            name: "Inés y Teo".to_owned(),
            between: Some(vec!["Inés Moreno".to_owned(), "Teo Ramos".to_owned()]),
            label: Some("la barca hundida".to_owned()),
            known_by: None,
            quote: "Comparten un secreto de infancia: la barca que hundieron.".to_owned(),
            draft_from: Some("manuscrito/ep2-la-tormenta.md".to_owned()),
        }],
    };
    crate::migration::propose(&mut state.store, space, FOLDER, &engine.kit, proposal)?;
    crate::migration::finish_proposal(&mut state.store, space, FOLDER)?;
    Ok(())
}

fn migration_start(state: &mut super::State, space: &Path, engine: &Engine) -> Test {
    crate::migration::start_proposal(&mut state.store, space, FOLDER, &engine.kit)?;
    Ok(())
}

fn accept_all(engine: &Engine) -> Test {
    engine.decide_migration_file(
        FOLDER,
        "transcripciones/t1/e01.html",
        Some(FileDecision::Archive),
    )?;
    let view = engine.migration(FOLDER)?;
    for group in &view.groups {
        engine.decide_migration_group(FOLDER, group.kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

pub(super) fn wait_for(engine: &Engine, stage: MigrationStage) -> Test {
    let deadline = Instant::now() + Duration::from_secs(30);
    while engine.migration(FOLDER)?.stage != stage {
        assert!(
            Instant::now() < deadline,
            "the migration never reached {stage:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(300));
    Ok(())
}

/// What the author does in the proposal for this folder: the cast's last section is left out, and the
/// relationship file of one pair is not a relationship.
fn decide(engine: &Engine) -> Test {
    engine.set_migration_kind(FOLDER, "bible:biblia/08-reparto.md#3", BibleKind::Archive)?;
    engine.set_migration_kind(
        FOLDER,
        "bible:biblia/06-ines-y-teo.md",
        BibleKind::Reference,
    )?;
    Ok(())
}

#[test]
fn a_folder_whose_index_is_okf_but_not_vivariums_is_offered() -> Test {
    let (_dir, _space, engine) = started()?;
    let offers = engine.migration_offers();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].folder, FOLDER);
    assert_eq!(offers[0].title, "Las luces del muelle");
    Ok(())
}

#[test]
fn the_inventory_and_the_plan_read_the_folder_without_writing() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    let view = engine.migration(FOLDER)?;
    assert_eq!(view.title, "Las luces del muelle");
    // The nine numbered files, and six notes of the graph the kit maps to roots.
    assert_eq!(view.inventory.bible, 9 + 6);
    // Three episode files and two guides.
    assert_eq!(view.inventory.manuscript, 5);
    let to = |from: &str| {
        view.plan
            .iter()
            .find(|row| row.from == from)
            .map(|row| row.to.clone())
    };
    assert_eq!(
        to("manuscrito/ep1-la-llegada.md").as_deref(),
        Some(
            "Episodio 1 · La llegada · 1 víspera, 2 capítulos, 3 partes · 5 notas editoriales aparte, en notes.md"
        )
    );
    assert_eq!(
        to("manuscrito/00-guia-y-estado.md").as_deref(),
        Some("Guía del manuscrito")
    );
    assert_eq!(to("biblia/03-escaleta.md").as_deref(), Some("outline.md"));
    assert_eq!(to("biblia/02-temporada-2.md").as_deref(), Some("zeed.md"));
    assert_eq!(to("biblia/08-reparto.md").as_deref(), Some("4 secciones"));
    assert!(
        view.plan
            .iter()
            .any(|row| row.from == "voice/" || row.to == "voice/")
    );
    assert_eq!(files(&space)?, before);
    assert!(!space.join(".vivarium").exists());
    Ok(())
}

/// What the Bible group of the proposal says each item of it becomes.
fn bible_kind(engine: &Engine, id: &str) -> Result<Option<BibleKind>, Box<dyn Error>> {
    let view = engine.migration(FOLDER)?;
    Ok(view.groups[0]
        .items
        .iter()
        .find(|item| item.id == id)
        .and_then(|item| item.kind))
}

#[test]
fn the_proposal_asks_about_the_bible_the_graph_and_the_documents_as_well() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let view = engine.migration(FOLDER)?;
    let kinds: Vec<GroupKind> = view.groups.iter().map(|group| group.kind).collect();
    assert_eq!(
        kinds,
        [
            GroupKind::Bible,
            GroupKind::Graph,
            GroupKind::Characters,
            GroupKind::Relationships,
            GroupKind::Secrets,
            GroupKind::Branches,
            GroupKind::Documents
        ]
    );
    Ok(())
}

#[test]
fn each_file_of_the_bible_starts_as_what_the_kit_says_it_is() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let guesses = [
        ("01-punto-de-partida.md", BibleKind::Reference),
        ("02-temporada-2.md", BibleKind::Seed),
        ("03-escaleta.md", BibleKind::Outline),
        ("04-ines-moreno.md", BibleKind::Character),
        ("07-relaciones.md", BibleKind::Relationship),
        ("08-reparto.md", BibleKind::Cast),
        ("08-reparto.md#0", BibleKind::Character),
    ];
    for (file, kind) in guesses {
        let id = format!("bible:biblia/{file}");
        assert_eq!(bible_kind(&engine, &id)?, Some(kind), "{file}");
    }
    Ok(())
}

#[test]
fn the_author_chooses_another_kind_and_cannot_choose_one_the_item_does_not_offer() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let pair = "bible:biblia/06-ines-y-teo.md";
    engine.set_migration_kind(FOLDER, pair, BibleKind::Reference)?;
    assert_eq!(bible_kind(&engine, pair)?, Some(BibleKind::Reference));
    let nope = engine.set_migration_kind(FOLDER, "bible:biblia/nope.md", BibleKind::Place);
    assert!(nope.is_err());
    let section = "bible:biblia/08-reparto.md#0";
    assert!(
        engine
            .set_migration_kind(FOLDER, section, BibleKind::Seed)
            .is_err()
    );
    Ok(())
}

/// Proposes and decides, as the author of this folder would, without applying.
pub(super) fn prepare(engine: &Engine, space: &Path) -> Test {
    propose(engine, space)?;
    decide(engine)?;
    engine.set_migration_title(FOLDER, "Las luces del muelle (primera edición)")?;
    engine.set_migration_published(
        FOLDER,
        "branches:manuscrito/ep1-la-llegada.md#0",
        Some(Some("2026-11-27".to_owned())),
    )?;
    accept_all(engine)
}

/// Accepts every group, settles the dates and applies.
pub(super) fn converted(engine: &Engine, space: &Path) -> Test {
    prepare(engine, space)?;
    engine.apply_migration(FOLDER)?;
    wait_for(engine, MigrationStage::Done)
}

#[test]
fn the_conversion_finishes_with_an_index_of_its_own_beside_the_legacy_one() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    assert_eq!(
        after["faro/archive/legacy-index.md"],
        before["faro/index.md"]
    );
    holds(&after, "faro/archive/index.md", &["legacy-index.md"], &[])?;
    holds(
        &after,
        "faro/index.md",
        &[
            "x-vivarium-kit: long-form-narrative",
            "title: \"Las luces del muelle (primera edición)\"",
        ],
        &[],
    )
}

/// Where an original of the folder is after the conversion: archived, or still where it was.
fn kept<'a>(after: &'a BTreeMap<String, Vec<u8>>, path: &str) -> Option<&'a Vec<u8>> {
    let rest = path.strip_prefix("faro/")?;
    let archived = if rest == "index.md" {
        "faro/archive/legacy-index.md".to_owned()
    } else {
        format!("faro/archive/{rest}")
    };
    after.get(&archived).or_else(|| after.get(path))
}

/// The voice skill and the practice guide are moved to the archive: they have one source now.
fn moved_beside(path: &str) -> bool {
    path == "escritura/guia-narrativa.md" || path == "skills/voz-faro/SKILL.md"
}

#[test]
fn every_original_is_kept_byte_for_byte_and_nothing_outside_the_folder_changes() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    for (path, bytes) in &before {
        let now = if moved_beside(path) {
            after.get(&format!("archive/{path}"))
        } else if path.starts_with("faro/") {
            kept(&after, path)
        } else {
            after.get(path)
        };
        assert_eq!(now, Some(bytes), "{path} is not kept as it was");
    }
    Ok(())
}

const EPISODE_1: &str = "faro/branches/ep1-la-llegada";

#[test]
fn an_episode_file_becomes_an_episode_an_eve_chapters_and_parts() -> Test {
    let after = converted_files()?;
    let episode = format!("{EPISODE_1}/branch.md");
    holds(
        &after,
        &episode,
        &[
            "x-vivarium-level: episode",
            "title: \"La llegada\"",
            "x-vivarium-order: 1",
            "Inés llega al muelle; Teo ya está allí",
        ],
        &[],
    )?;
    let eve = format!("{EPISODE_1}/eve-marta.md");
    holds(
        &after,
        &eve,
        &["title: \"Víspera · Marta\"", "Marta barría"],
        &["Guía."],
    )?;
    let part = format!("{EPISODE_1}/ch-01-ines/part-1.md");
    holds(
        &after,
        &part,
        &["El agua estaba quieta.", "Nadie salió"],
        &["Propuesta"],
    )?;
    let lone = format!("{EPISODE_1}/ch-02-teo/part-1.md");
    holds(&after, &lone, &["Las gaviotas seguían"], &["Retocado"])?;
    holds(
        &after,
        "faro/branches/ep3-el-aviso/branch.md",
        &["Plan: llega un aviso"],
        &[],
    )
}

#[test]
fn a_chapter_titled_with_one_character_takes_them_as_its_point_of_view() -> Test {
    let after = converted_files()?;
    holds(
        &after,
        &format!("{EPISODE_1}/ch-01-ines/branch.md"),
        &["x-vivarium-point-of-view: \"/roots/characters/ines-moreno.md\""],
        &[],
    )?;
    holds(
        &after,
        &format!("{EPISODE_1}/ch-02-teo/branch.md"),
        &["x-vivarium-point-of-view: \"/roots/characters/teo-ramos.md\""],
        &[],
    )?;
    // The episode and its eve say nobody tells them.
    holds(
        &after,
        &format!("{EPISODE_1}/branch.md"),
        &[],
        &["x-vivarium-point-of-view"],
    )
}

#[test]
fn editorial_notes_are_kept_aside_and_a_quotation_of_the_author_stays() -> Test {
    let after = converted_files()?;
    let second = format!("{EPISODE_1}/ch-01-ines/part-2.md");
    holds(
        &after,
        &second,
        &["> Decía la carta: «Vuelve cuando quieras, pero vuelve»."],
        &[],
    )?;
    let notes = format!("{EPISODE_1}/notes.md");
    holds(
        &after,
        &notes,
        &[
            "**Guía.** Que Marta no sepa",
            "**Propuesta.** Cortar aquí",
            "**Retocado el 11 de diciembre.**",
        ],
        &[],
    )
}

#[test]
fn status_and_dates_come_from_the_table_of_the_guide_or_from_the_author() -> Test {
    let after = converted_files()?;
    let published = &["status: stable", "x-vivarium-published: 2026-11-27"];
    for part in [
        "ch-01-ines/part-1.md",
        "ch-02-teo/part-1.md",
        "eve-marta.md",
    ] {
        holds(&after, &format!("{EPISODE_1}/{part}"), published, &[])?;
    }
    let third = "faro/branches/ep2-la-tormenta/ch-03-ines/part-1.md";
    holds(
        &after,
        third,
        &["status: stable", "x-vivarium-published: 2026-11-20"],
        &[],
    )?;
    let fourth = "faro/branches/ep2-la-tormenta/ch-04-teo/part-1.md";
    holds(
        &after,
        fourth,
        &["status: draft"],
        &["x-vivarium-published"],
    )
}

#[test]
fn the_bible_is_classified_by_file() -> Test {
    let after = converted_files()?;
    holds(&after, "faro/zeed.md", &["type: Zeed"], &[])?;
    holds(&after, "faro/outline.md", &["La tormenta."], &[])?;
    assert!(after.contains_key("faro/roots/references/punto-de-partida.md"));
    assert!(after.contains_key("faro/roots/references/ines-y-teo.md"));
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &["Vuelve al muelle"],
        &[],
    )
}

#[test]
fn the_cast_is_split_by_section_and_the_section_left_out_stays_in_the_archive() -> Test {
    let before = files(&started()?.1)?;
    let after = converted_files()?;
    let diego = "faro/roots/characters/diego-y-lola.md";
    holds(
        &after,
        diego,
        &[
            "type: Character",
            "Pescadores.",
            "archive/biblia/08-reparto.md",
        ],
        &[],
    )?;
    let left_out = "faro/roots/characters/lo-que-ha-hecho-cada-uno-en-la-temporada-2.md";
    assert!(!after.contains_key(left_out));
    assert_eq!(
        after["faro/archive/biblia/08-reparto.md"],
        before["faro/biblia/08-reparto.md"]
    );
    Ok(())
}

#[test]
fn a_note_of_the_graph_gives_its_file_name_as_an_alias_to_the_root_of_the_bible() -> Test {
    let after = converted_files()?;
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &["x-vivarium-alias:", "\"Ines\""],
        &[],
    )?;
    holds(
        &after,
        "faro/roots/characters/teo-ramos.md",
        &["\"Teo\""],
        &[],
    )?;
    holds(
        &after,
        "faro/roots/characters/marta-ibanez.md",
        &["\"Marta\""],
        &[],
    )
}

#[test]
fn the_other_notes_of_the_graph_are_roots_and_the_deliveries_are_archived() -> Test {
    let after = converted_files()?;
    let muelle = "faro/roots/places/el-muelle.md";
    holds(
        &after,
        muelle,
        &["type: Place", "Madera, sal y una caseta de guardia."],
        &[],
    )?;
    let pair = "faro/roots/relationships/ines-y-teo-2.md";
    holds(
        &after,
        pair,
        &[
            "x-vivarium-between:",
            "../characters/ines-moreno.md",
            "../characters/teo-ramos.md",
        ],
        &[],
    )?;
    assert!(after.contains_key("faro/roots/references/t1e01-el-primer-aviso.md"));
    assert!(after.contains_key("faro/archive/grafo/entregas/01.md"));
    assert!(!after.keys().any(|path| path.starts_with("faro/grafo/")));
    Ok(())
}

#[test]
fn where_we_are_the_voice_and_the_practice_guide_have_their_places() -> Test {
    let after = converted_files()?;
    let here = "faro/where-we-are.md";
    holds(
        &after,
        here,
        &[
            "type: State",
            "Los tres primeros capítulos están publicados.",
        ],
        &["Cómo usar este documento"],
    )?;
    holds(&after, "voice/index.md", &["type: Voice"], &[])?;
    holds(
        &after,
        "voice/current/narrative.md",
        &["Tercera persona cercana, frases cortas"],
        &[],
    )?;
    assert!(after.contains_key("voice/log.md"));
    holds(
        &after,
        "practice/narrative-guide.md",
        &["## Ahora\n\nEl subtexto en los diálogos"],
        &[],
    )
}

/// The fixture folder with a table of what the author learned beside their guide, as a git space.
fn started_with_learnings() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    fs::write(
        space.join("escritura/aprendizajes.md"),
        "# Aprendizajes\n\n| Fecha | Escena | Aprendizaje | Antes | Después |\n|---|---|---|---|---|\n| 2026-11-20 | intimidad | Sin diálogo críptico | «Eso lo sabes» | «Ya sabes lo de Teo» |\n| 2026-11-22 | pelea | Golpes cortos |  |  |\n",
    )?;
    fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

#[test]
fn a_log_of_what_the_author_learned_becomes_proposed_rules_and_going_back_removes_them() -> Test {
    let (_dir, space, engine) = started_with_learnings()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    let made = text(&after, "voice/preferences.md")?;
    for word in [
        "type: Preferences",
        "## Sin diálogo críptico",
        "Estado: propuesta",
        "Escena: intimidad",
        "Antes: «Eso lo sabes»",
        "## Golpes cortos",
    ] {
        assert!(made.contains(word), "{word}");
    }
    let rules = vivarium_core::preferences(&made);
    assert_eq!(rules.len(), 2);
    assert!(
        rules.iter().all(|rule| rule.proposed),
        "none is a rule until the author says so"
    );
    assert!(vivarium_core::rules_for(&made, None).is_empty());
    assert_eq!(
        after.get("escritura/aprendizajes.md"),
        before.get("escritura/aprendizajes.md")
    );
    engine.undo_migration(FOLDER)?;
    assert!(!space.join("voice/preferences.md").exists());
    Ok(())
}

#[test]
fn the_voice_and_the_guide_move_to_the_archive_and_the_other_skills_and_the_social_files_stay()
-> Test {
    let before = files(&started()?.1)?;
    let after = converted_files()?;
    for kept in ["skills/oficio-faro/SKILL.md", "redes/calendario.md"] {
        assert_eq!(after.get(kept), before.get(kept), "{kept}");
    }
    // One source: the originals are in the archive, byte for byte, and no longer in `skills/` nor `escritura/`.
    for moved in ["escritura/guia-narrativa.md", "skills/voz-faro/SKILL.md"] {
        assert_eq!(after.get(&format!("archive/{moved}")), before.get(moved));
        assert!(!after.contains_key(moved), "{moved} is still offered");
    }
    Ok(())
}

#[test]
fn going_back_leaves_the_space_as_it_was_with_no_voice_or_practice_made() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    engine.undo_migration(FOLDER)?;
    assert_eq!(files(&space)?, before);
    assert!(!space.join("voice").exists() && !space.join("practice").exists());
    assert_eq!(git(&space, &["status", "--porcelain"])?.trim(), "");
    Ok(())
}

#[test]
fn nothing_converts_before_every_group_that_is_asked_has_an_answer() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    for kind in [
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ] {
        engine.decide_migration_group(FOLDER, kind, GroupDecision::Accepted)?;
    }
    // The bible, the graph and the documents are still to decide.
    assert!(engine.apply_migration(FOLDER).is_err());
    Ok(())
}

#[test]
fn a_conversion_that_was_undone_can_be_done_again_to_the_same_result() -> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let done = files(&space)?;
    engine.undo_migration(FOLDER)?;
    converted(&engine, &space)?;
    assert_eq!(files(&space)?, done);
    Ok(())
}

pub(super) fn plain_folder() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

#[test]
fn a_plain_folder_is_not_touched_until_the_author_allows_a_space_and_versions() -> Test {
    let (_dir, space, engine) = plain_folder()?;
    let before = files(&space)?;
    assert!(matches!(
        engine.space_status(),
        crate::SpaceStatus::NotASpace { .. }
    ));
    assert!(!space.join("vivarium.yml").exists() && !space.join(".git").exists());
    assert!(engine.migration_offers().is_empty());
    engine.create_space_here()?;
    assert!(matches!(
        engine.space_status(),
        crate::SpaceStatus::Space { .. }
    ));
    assert_eq!(
        fs::read_to_string(space.join("vivarium.yml"))?,
        "vivarium: 1\nkind: author-space\n"
    );
    // The first version holds the marker and nothing the author wrote.
    assert_eq!(git(&space, &["rev-list", "--count", "HEAD"])?.trim(), "1");
    assert_eq!(
        git(&space, &["ls-tree", "-r", "--name-only", "HEAD"])?.trim(),
        "vivarium.yml"
    );
    let mut now = files(&space)?;
    now.remove("vivarium.yml");
    assert_eq!(now, before, "a file the author wrote changed");
    // The folder can be brought in now, and the conversion keeps versions.
    assert_eq!(engine.migration_offers().len(), 1);
    Ok(())
}

#[test]
fn a_space_cannot_be_started_where_one_already_is() -> Test {
    let (_dir, _space, engine) = started()?;
    assert!(engine.create_space_here().is_err());
    Ok(())
}

#[test]
fn a_folder_inside_a_repository_is_not_made_a_space() -> Test {
    let (_dir, space, engine) = plain_folder()?;
    let inner = space.join("faro");
    git(&space, &["init", "-q", "-b", "main"])?;
    engine.open_space(&inner);
    assert!(engine.create_space_here().is_err());
    assert!(!inner.join("vivarium.yml").exists());
    Ok(())
}

const RETIRED_LIST: &str = "- frase: Ines le pide a Teo otra barca\n  motivo: La barca se hundió en el episodio 2\n  desde: 2026-11-20\n  ahora: Ines ya no tiene barca\n- frase: la barca roja\n  motivo: La barca se hundió en el episodio 2\n- farol apagado en la verbena\n";

/// The folder with the author's list of retired phrases in a hidden folder of its own, as the owner keeps theirs.
fn started_with_retired() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let (dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(space.join("faro/.continuidad/retirado.yml"), RETIRED_LIST)?;
    Ok((dir, space, engine))
}

#[test]
fn the_list_of_retired_phrases_is_offered_as_the_decisions_of_the_plot() -> Test {
    let (_dir, space, engine) = started_with_retired()?;
    propose(&engine, &space)?;
    let view = engine.migration(FOLDER)?;
    let row = view
        .plan
        .iter()
        .find(|row| row.kind == crate::migration::PlanKind::Decisions)
        .ok_or("the plan has no row for the list")?;
    assert_eq!(row.from, "faro/.continuidad/retirado.yml");
    assert!(row.detail.starts_with("Decisiones de la trama"));
    Ok(())
}

#[test]
fn each_decision_of_the_list_is_a_notebook_entry_with_its_phrases_and_the_list_stays_as_it_was()
-> Test {
    let (_dir, space, engine) = started_with_retired()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(
        after["faro/.continuidad/retirado.yml"], before["faro/.continuidad/retirado.yml"],
        "the author's list is not touched"
    );
    let decisions = notebook_files(&after, "decisions");
    assert_eq!(
        decisions.len(),
        2,
        "two reasons, two decisions: {decisions:?}"
    );
    let first = text(&after, "faro/notebook/decisions/ines-ya-no-tiene-barca.md")?;
    for wanted in [
        "type: Decision",
        "x-vivarium-decided-on: \"2026-11-20\"",
        "x-vivarium-decision: \"Ines ya no tiene barca\"",
        "  - \"Ines le pide a Teo otra barca\"",
        "x-vivarium-state: decidida",
    ] {
        assert!(first.contains(wanted), "{wanted} is missing from {first}");
    }
    let rest = text(&after, "faro/notebook/decisions/frases-retiradas.md")?;
    assert!(
        first.contains("  - \"la barca roja\""),
        "a shared reason is one decision"
    );
    assert!(rest.contains("farol apagado en la verbena"));
    assert!(rest.contains("x-vivarium-origin: \"faro/.continuidad/retirado.yml\""));
    assert!(
        !rest.contains("Traída"),
        "the origin is a field, not text: {rest}"
    );
    // The work reads them as its own decisions.
    // Two of the list, and the two rules the guide says are decided.
    let found = engine.plot_decisions(FOLDER)?;
    assert_eq!(found.len(), 4);
    assert!(found.iter().any(|decision| {
        decision
            .retired_phrases
            .contains(&"la barca roja".to_owned())
    }));
    Ok(())
}

const CLASSIFIED_LIST: &str = "- frase: Ines le pide a Teo otra barca\n  motivo: La barca se hundió en el episodio 2 (11 de diciembre de 2026)\n- frase: la barca roja\n  motivo: 7 (II) rehecha por densidad (11 de diciembre de 2026)\n- frase: el farol azul\n  motivo: Teo no sabe nada hasta que Ines se lo cuenta\n- frase: la verja abierta\n  motivo: Cambio sin palabras de la lista\n  tipo: saber\n- frase: el muelle sur\n  motivo: Teo no sabe del muelle\n  tipo: decisión\n  excepto: [roots/places/muelle.md]\n";

/// The files of the work's notebook folder `folder`.
fn notebook_files<'a>(
    after: &'a std::collections::BTreeMap<String, Vec<u8>>,
    folder: &str,
) -> Vec<&'a String> {
    let prefix = format!("faro/notebook/{folder}/");
    after
        .iter()
        .filter(|(path, bytes)| path.starts_with(&prefix) && !from_the_rules(bytes))
        .map(|(path, _)| path)
        .collect()
}

/// Whether a notebook entry is one of the rules the guide says are decided, and not of the retired list.
fn from_the_rules(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes).contains("manuscrito/00-guia-y-estado.md")
}

#[test]
fn each_entry_of_the_list_becomes_the_kind_of_notebook_entry_it_says_or_its_reason_tells() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(
        space.join("faro/.continuidad/retirado.yml"),
        CLASSIFIED_LIST,
    )?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(notebook_files(&after, "decisions").len(), 2);
    assert_eq!(notebook_files(&after, "revisions").len(), 1);
    assert_eq!(notebook_files(&after, "knowledge").len(), 2);
    assert!(
        after
            .keys()
            .all(|path| !path.starts_with("faro/roots/decisions/")),
        "nothing goes to the roots any more"
    );
    // Every phrase is still watched, whatever the kind of its entry.
    let watched: Vec<String> = engine
        .plot_decisions(FOLDER)?
        .into_iter()
        .flat_map(|decision| decision.retired_phrases)
        .collect();
    for phrase in [
        "Ines le pide a Teo otra barca",
        "la barca roja",
        "el farol azul",
        "la verja abierta",
        "el muelle sur",
    ] {
        assert!(
            watched.iter().any(|told| told == phrase),
            "{phrase}: {watched:?}"
        );
    }
    Ok(())
}

#[test]
fn an_entry_that_is_a_revision_keeps_its_day_and_its_phrase_and_has_no_state() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(
        space.join("faro/.continuidad/retirado.yml"),
        CLASSIFIED_LIST,
    )?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    let revision = text(&after, notebook_files(&after, "revisions")[0])?;
    assert!(revision.contains("type: Revision"), "{revision}");
    assert!(
        revision.contains("x-vivarium-date: \"2026-12-11\""),
        "{revision}"
    );
    assert!(revision.contains("  - \"la barca roja\""));
    assert!(
        !revision.contains("x-vivarium-state"),
        "only a decision has a state"
    );
    let decision = text(&after, notebook_files(&after, "decisions")[0])?;
    assert!(
        decision.contains("x-vivarium-state: decidida"),
        "{decision}"
    );
    Ok(())
}

#[test]
fn a_folder_without_a_list_gets_no_decision() -> Test {
    let after = converted_files()?;
    assert!(notebook_files(&after, "decisions").is_empty());
    Ok(())
}

#[test]
fn a_link_of_a_converted_root_to_an_archived_note_still_resolves_and_a_missing_file_stays_a_warning()
-> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &[
            "](../../archive/grafo/entregas/01.md)",
            "](../grafo/entregas/99.md)",
        ],
        &["](../grafo/entregas/01.md)"],
    )?;
    engine.open_work(FOLDER)?;
    let broken: Vec<String> = engine
        .project_health(FOLDER)?
        .iter()
        .filter_map(|finding| match finding {
            crate::HealthFinding::BrokenLink { target, .. } => Some(target.clone()),
            _ => None,
        })
        .collect();
    assert!(
        broken.iter().all(|target| target.ends_with("99.md")),
        "{broken:?}"
    );
    assert!(!broken.is_empty(), "the missing file is still a warning");
    Ok(())
}

/// Gives every file of the space its own time, later the further it is in the listing, as a
/// conversion that writes them one after another does.
fn staggered_times(space: &Path) -> Test {
    let mut files = Vec::new();
    let mut pending = vec![space.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.ends_with(".git") {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    for (index, path) in files.iter().enumerate() {
        fs::File::options().write(true).open(path)?.set_modified(
            std::time::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + index as u64),
        )?;
    }
    Ok(())
}

/// The invented work, just brought in.
fn brought_in() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let (dir, space, engine) = started()?;
    converted(&engine, &space)?;
    Ok((dir, space, engine))
}

/// The parts of the work with that state: the id and the file of each, in reading order.
fn parts(space: &Path, engine: &Engine, published: bool) -> Vec<(String, PathBuf)> {
    let work = space.join(FOLDER);
    crate::tree::scan(&work, &engine.kit)
        .into_iter()
        .filter(|node| node.level.id == "part" && node.published() == published)
        .map(|node| (node.id.clone(), work.join(&node.id)))
        .collect()
}

/// The last part still to publish: nothing but writing there leads to it.
fn last_draft(space: &Path, engine: &Engine) -> Result<(String, PathBuf), Box<dyn Error>> {
    let draft = parts(space, engine, false).pop().ok_or("no draft")?;
    assert_ne!(draft.0, AFTER_LAST_PUBLISHED);
    Ok(draft)
}

/// The first part published.
fn first_published(space: &Path, engine: &Engine) -> Result<PathBuf, Box<dyn Error>> {
    let published = parts(space, engine, true).into_iter().next();
    Ok(published.ok_or("nothing published")?.1)
}

/// A version of the author's with everything the space holds, made that many seconds from now.
fn version(space: &Path, message: &str, seconds: u64) -> Test {
    let made = std::time::SystemTime::now() + Duration::from_secs(seconds);
    let at = made.duration_since(std::time::UNIX_EPOCH)?.as_secs();
    git(space, &["add", "-A"])?;
    let done = Command::new("git")
        .current_dir(space)
        .env("GIT_COMMITTER_DATE", format!("@{at} +0000"))
        .args(["-c", "user.name=Test"])
        .args(["-c", "user.email=test@example.invalid"])
        .args(["commit", "-q", "-m", message])
        .status()?;
    assert!(done.success(), "{message}");
    Ok(())
}

/// Gives a file a time that many seconds from now.
fn changed_later(file: &Path, seconds: u64) -> Test {
    fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(seconds))?;
    Ok(())
}

/// The author writes a line in a file, that many seconds from now, and no version holds it.
fn written_later(file: &Path, seconds: u64) -> Test {
    add_a_line(file)?;
    changed_later(file, seconds)
}

/// The author writes a line in a file and a version of theirs keeps it.
fn written_in_a_version(space: &Path, file: &Path) -> Test {
    add_a_line(file)?;
    version(space, "Escribir", 0)
}

/// The branch that opening the work offers to pick up.
fn followed(engine: &Engine) -> Result<crate::payload::Follow, Box<dyn Error>> {
    Ok(engine.resume(FOLDER)?.follow.ok_or("nothing to follow")?)
}

/// Adds a line to a part's file.
fn add_a_line(file: &Path) -> Test {
    let mut text = fs::read_to_string(file)?;
    text.push_str("\nUna línea más.\n");
    fs::write(file, text)?;
    Ok(())
}

const AFTER_LAST_PUBLISHED: &str = "branches/ep2-la-tormenta/ch-04-teo/part-1.md";

#[test]
fn the_library_follows_after_the_last_published_part_whatever_times_the_files_have() -> Test {
    let (_dir, space, engine) = brought_in()?;
    staggered_times(&space)?;
    engine.open_work(FOLDER)?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    let summary = crate::space::summary(&space.join(FOLDER), &engine.kit).ok_or("no summary")?;
    assert_eq!(
        summary.following.as_deref(),
        Some("2 · La tormenta › 4 · Teo › Parte (I)")
    );
    Ok(())
}

#[test]
fn the_library_follows_the_part_the_authors_own_last_version_saved() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    staggered_times(&space)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

#[test]
fn what_was_written_until_a_cycle_was_closed_is_writing_and_what_the_close_says_of_it_is_not()
-> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, file) = last_draft(&space, &engine)?;
    add_a_line(&file)?;
    version(&space, "Ciclo cerrado: capítulo 5, parte I", 60)?;
    assert_eq!(followed(&engine)?.branch_id, id, "the close kept it");
    plan(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), "2027-01-10")?;
    version(&space, "Ciclo cerrado: capítulo 4, parte I", 3600)?;
    assert_eq!(
        followed(&engine)?.branch_id,
        id,
        "a close that wrote nothing in the text"
    );
    Ok(())
}

#[test]
fn the_library_follows_a_part_saved_after_the_bring_in_before_any_version_holds_it() -> Test {
    let (_dir, space, engine) = brought_in()?;
    staggered_times(&space)?;
    let (id, saved) = last_draft(&space, &engine)?;
    written_later(&saved, 30)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

#[test]
fn a_published_part_changed_in_a_version_is_not_followed_while_another_is_to_be_published() -> Test
{
    let (_dir, space, engine) = brought_in()?;
    written_in_a_version(&space, &first_published(&space, &engine)?)?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    Ok(())
}

#[test]
fn a_published_part_changed_last_is_not_followed_but_the_draft_written_before_it() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, draft) = last_draft(&space, &engine)?;
    written_later(&draft, 30)?;
    written_later(&first_published(&space, &engine)?, 60)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

/// An eve still to publish, in the episode that folder holds, as the bring-in would leave it.
fn an_eve_in(space: &Path, episode: &str) -> Result<(String, PathBuf), Box<dyn Error>> {
    let id = format!("branches/{episode}/eve-teo.md");
    let file = space.join(FOLDER).join(&id);
    fs::write(
        &file,
        "---\ntype: Branch\nx-vivarium-level: eve\ntitle: \"Víspera · Teo\"\nstatus: draft\nx-vivarium-order: 0\n---\n\nTeo oyó el motor.\n",
    )?;
    version(space, "La obra traído a Vivarium", 0)?;
    Ok((id, file))
}

#[test]
fn an_eve_the_author_writes_is_where_the_thread_is_picked_up() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, eve) = an_eve_in(&space, "ep3-el-aviso")?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    written_later(&eve, 30)?;
    let follow = followed(&engine)?;
    assert_eq!(follow.branch_id, id);
    assert_eq!(follow.reference, "víspera «Teo»");
    Ok(())
}

/// Publishes every part of the work.
fn all_published(space: &Path, engine: &Engine) -> Test {
    for (_, file) in parts(space, engine, false) {
        let source = fs::read_to_string(&file)?;
        fs::write(&file, source.replacen("status: draft", "status: stable", 1))?;
    }
    Ok(())
}

#[test]
fn an_eve_is_the_next_one_when_all_before_it_is_published_and_when_it_was_left_behind() -> Test {
    for episode in ["ep3-el-aviso", "ep2-la-tormenta"] {
        let (_dir, space, engine) = brought_in()?;
        all_published(&space, &engine)?;
        let (id, _) = an_eve_in(&space, episode)?;
        assert_eq!(followed(&engine)?.branch_id, id);
    }
    Ok(())
}

/// Plans a branch for that day, which changes what its file says of itself and not its text.
fn plan(file: &Path, day: &str) -> Test {
    let source = fs::read_to_string(file)?;
    let planned = format!("---\nx-day: {day}\n");
    fs::write(file, source.replacen("---\n", &planned, 1))?;
    changed_later(file, 60)
}

#[test]
fn what_a_part_says_of_itself_is_not_writing_whether_a_version_holds_it_or_not() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (written, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    plan(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), "2027-01-10")?;
    assert_eq!(followed(&engine)?.branch_id, written, "in no version");
    version(&space, "Mover la entrega", 3600)?;
    assert_eq!(followed(&engine)?.branch_id, written, "in a version");
    Ok(())
}

#[test]
fn a_copy_brought_from_elsewhere_follows_what_was_written_and_not_the_files_that_arrived() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (written, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    let when = followed(&engine)?.modified_at;
    // The files arrive later, and the one written last is not the last to arrive.
    changed_later(&file, 60)?;
    changed_later(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), 90)?;
    let follow = followed(&engine)?;
    assert_eq!((follow.branch_id, follow.modified_at), (written, when));
    Ok(())
}

/// How many parts hold the publication keys, each read as published with its day by the one reader.
fn published_parts_read_one_state(
    after: &BTreeMap<String, Vec<u8>>,
    kit: &vivarium_core::Kit,
) -> usize {
    let mut published = 0;
    for (path, bytes) in after {
        let source = String::from_utf8_lossy(bytes);
        let front = vivarium_core::split(&source).front;
        let Some(info) = vivarium_core::read_branch(front, kit) else {
            continue;
        };
        if info.level == "part" && source.contains("x-vivarium-published:") {
            published += 1;
            assert!(
                info.status.is_some_and(vivarium_core::Status::is_published),
                "{path}"
            );
            assert!(info.published_on.is_some(), "{path}");
        }
    }
    published
}

#[test]
fn an_eve_carries_its_own_label_and_every_published_part_reads_one_state() -> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    holds(
        &after,
        &format!("{EPISODE_1}/eve-marta.md"),
        &["x-vivarium-label: \"Víspera · Marta\""],
        &[],
    )?;
    let work = engine.open_work(FOLDER)?;
    let eve = work
        .nodes
        .iter()
        .find(|node| node.id.ends_with("eve-marta.md"))
        .ok_or("no eve")?;
    assert_eq!(eve.label, "Víspera · Marta");
    assert!(published_parts_read_one_state(&after, &engine.kit) >= 4);
    let calendar = engine.work_calendar(FOLDER)?;
    assert!(
        calendar
            .entries
            .iter()
            .all(|entry| !entry.label.contains("Parte (0)"))
    );
    assert!(
        calendar
            .entries
            .iter()
            .any(|entry| entry.label.contains("Víspera · Marta"))
    );
    Ok(())
}

#[test]
fn guides_at_chapter_and_episode_level_go_to_the_notes_and_the_prose_stays() -> Test {
    let after = converted_files()?;
    let notes = text(&after, &format!("{EPISODE_1}/notes.md"))?;
    for word in [
        "**Guía del episodio.** Que el faro pese",
        "**Guía.** Que Inés no llore todavía.",
    ] {
        assert!(notes.contains(word), "{word}");
    }
    holds(
        &after,
        &format!("{EPISODE_1}/branch.md"),
        &["Inés llega al muelle; Teo ya está allí."],
        &["Guía del episodio"],
    )?;
    let chapter = text(&after, &format!("{EPISODE_1}/ch-01-ines/branch.md"))?;
    assert!(!chapter.contains("Que Inés no llore"), "{chapter}");
    let lone = text(&after, &format!("{EPISODE_1}/ch-01-ines/part-1.md"))?;
    assert!(lone.contains("El agua estaba quieta."), "{lone}");
    Ok(())
}

/// Gives a file of the fixture a front matter of its own, as the author's real files have, and keeps the
/// space clean for git.
fn with_front(space: &Path, rel: &str, front: &str) -> Test {
    let path = space.join(rel);
    let text = fs::read_to_string(&path)?;
    let body = vivarium_core::split(&text).body.to_owned();
    fs::write(path, format!("{front}{body}"))?;
    Ok(())
}

/// The fixture with front matter of its own on the files the author's real folder has it on, brought in.
fn converted_with_fronts() -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    give_fronts(&space)?;
    propose(&engine, &space)?;
    decide_with_a_seed(&engine)?;
    engine.apply_migration(FOLDER)?;
    wait_for(&engine, MigrationStage::Done)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    files(&space)
}

fn decide_with_a_seed(engine: &Engine) -> Test {
    decide(engine)?;
    engine.set_migration_kind(
        FOLDER,
        "bible:biblia/01-punto-de-partida.md",
        BibleKind::Seed,
    )?;
    engine.set_migration_title(FOLDER, "Las luces del muelle")?;
    accept_all(engine)
}

fn give_fronts(space: &Path) -> Test {
    for (rel, front) in [
        (
            "faro/tono.md",
            "---\ntype: Tono\ntitle: \"Tono\"\nowner: ana\n---\n",
        ),
        (
            "faro/biblia/01-punto-de-partida.md",
            "---\ntype: Semilla\ndescription: \"Dónde empieza\"\n---\n",
        ),
        // A second front matter: the first is the skill's, the second is a file brought in before.
        (
            "skills/voz-faro/SKILL.md",
            "---\nname: voz-faro\n---\n\n---\ntype: Skill\nmood: seco\n---\n",
        ),
        (
            "escritura/guia-narrativa.md",
            "---\ntitle: Guía narrativa\n---\n\n---\nowner: ana\n---\n",
        ),
    ] {
        with_front(space, rel, front)?;
    }
    git(space, &["add", "-A"])?;
    git(space, &["commit", "-q", "-m", "Files with front matter"])?;
    Ok(())
}

/// gdd:real-16
#[test]
fn a_file_with_a_front_matter_of_its_own_makes_one_front_matter_not_two() -> Test {
    let after = converted_with_fronts()?;
    for path in [
        "faro/outline.md",
        "faro/tone.md",
        "faro/zeed.md",
        "voice/current/narrative.md",
    ] {
        let made = text(&after, path)?;
        let parts = vivarium_core::split(&made);
        assert!(!parts.front.is_empty(), "{path} has no front matter");
        assert!(
            vivarium_core::extra_front(parts.body).is_none(),
            "{path} holds a second front matter:\n{made}"
        );
        assert_eq!(made.matches("\n---\n").count(), 1, "{path}:\n{made}");
    }
    holds(
        &after,
        "practice/narrative-guide.md",
        &["## Ahora"],
        &["owner: ana", "---"],
    )
}

/// gdd:real-16
#[test]
fn vivariums_keys_come_first_and_the_sources_other_keys_follow() -> Test {
    let after = converted_with_fronts()?;
    holds(
        &after,
        "faro/outline.md",
        &["type: Outline\ntitle: \"Escaleta\"\n---\n"],
        &["Escaleta\ntitle", "type: Escaleta"],
    )?;
    holds(
        &after,
        "faro/tone.md",
        &["type: Tone\ntitle: \"Tono\"\nowner: ana\n---\n"],
        &["type: Tono"],
    )?;
    holds(
        &after,
        "faro/zeed.md",
        &["type: Zeed\ndescription: \"Dónde empieza\"\n---\n"],
        &["Semilla"],
    )?;
    holds(
        &after,
        "voice/current/narrative.md",
        &["type: Voice\n", "mood: seco\n", "Tercera persona cercana"],
        &["type: Skill"],
    )?;
    // The originals stay as they were.
    assert!(text(&after, "faro/archive/biblia/03-escaleta.md")?.contains("type: Escaleta"));
    Ok(())
}

const SHORT_LIST: &str = "- frase: la llave del faro\n  motivo: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde el principio de la segunda temporada (Ria, 11 de diciembre de 2026).\"\n- frase: el cerrojo del faro\n  motivo: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde el principio de la segunda temporada (Ria, 12 de diciembre de 2026).\"\n- frase: el farol azul\n  motivo: \"El farol azul se apaga (11 de diciembre de 2026).\"\n- frase: la verja cerrada\n  motivo: La verja nunca estuvo cerrada\n";

fn short_list_files() -> Result<std::collections::BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(space.join("faro/.continuidad/retirado.yml"), SHORT_LIST)?;
    converted(&engine, &space)?;
    files(&space)
}

#[test]
fn entries_whose_reason_differs_only_in_its_date_are_one_with_a_short_whole_title() -> Test {
    let after = short_list_files()?;
    let entries = notebook_files(&after, "decisions");
    assert_eq!(entries.len(), 3, "the first two are one entry: {entries:?}");
    let long = text(
        &after,
        "faro/notebook/decisions/teo-ya-no-guarda-la-llave-del-faro-que-ahora-tiene-ines-desde.md",
    )?;
    assert!(
        long.contains("title: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde…\""),
        "a whole word, then an ellipsis: {long}"
    );
    assert!(
        long.contains("  - \"la llave del faro\"") && long.contains("  - \"el cerrojo del faro\"")
    );
    assert!(
        long.contains("x-vivarium-decided-on: \"2026-12-11\""),
        "{long}"
    );
    Ok(())
}

#[test]
fn the_origin_is_a_field_the_body_does_not_repeat_the_title_and_no_day_is_made_up() -> Test {
    let after = short_list_files()?;
    let long = text(
        &after,
        "faro/notebook/decisions/teo-ya-no-guarda-la-llave-del-faro-que-ahora-tiene-ines-desde.md",
    )?;
    assert!(long.contains("x-vivarium-origin: \"faro/.continuidad/retirado.yml\""));
    assert!(
        !long.contains("Traída") && !long.contains("\n\nfaro/"),
        "{long}"
    );
    let short = text(&after, "faro/notebook/decisions/el-farol-azul-se-apaga.md")?;
    assert!(short.trim_end().ends_with("---"), "an empty body: {short}");
    let undated = text(
        &after,
        "faro/notebook/decisions/la-verja-nunca-estuvo-cerrada.md",
    )?;
    assert!(!undated.contains("x-vivarium-decided-on"), "{undated}");
    Ok(())
}
