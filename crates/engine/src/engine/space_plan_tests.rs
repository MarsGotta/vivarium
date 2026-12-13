//! The plan for the whole space: every work the folder holds, the kit and the name of each, the name of
//! the space, and what applying it makes. The fixture "labelled-space" holds a novel in the author's own
//! format, three folders of texts (one labelled, two named like a kit's words), a loose text that is the
//! same as one in a folder, a loose text labelled as a work and the folders that are never touched.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use super::Engine;
use super::migration_real_tests::{files, text};
use crate::migration::{KitBy, MigrationStage, NameSource, PlannedWork, WorkHow};

type Test = Result<(), Box<dyn Error>>;

fn started() -> Result<(tempfile::TempDir, std::path::PathBuf, Engine), Box<dyn Error>> {
    super::migration_labels_tests::started("labelled-space")
}

fn work<'a>(works: &'a [PlannedWork], source: &str) -> Result<&'a PlannedWork, Box<dyn Error>> {
    works
        .iter()
        .find(|work| work.source == source)
        .ok_or_else(|| format!("{source} is not in the plan").into())
}

fn wait_until_done(engine: &Engine, ids: &[&str]) -> Test {
    let deadline = Instant::now() + Duration::from_secs(60);
    for id in ids {
        while engine.migration(id)?.stage != MigrationStage::Done {
            assert!(Instant::now() < deadline, "{id} never ended");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    std::thread::sleep(Duration::from_millis(300));
    Ok(())
}

#[test]
fn the_plan_lists_every_work_of_the_space_with_its_kit_and_its_name() -> Test {
    let (_dir, _space, engine) = started()?;
    let plan = engine.space_plan()?;
    let sources: Vec<&str> = plan.works.iter().map(|work| work.source.as_str()).collect();
    assert_eq!(
        sources,
        [
            "noria",
            "obras/Apunte suelto.md",
            "obras/Te vi aparecer.md",
            "obras/Una carta.md",
            "obras/cuentos",
            "obras/poemas",
            "obras/prosa-poetica"
        ]
    );
    let novel = work(&plan.works, "noria")?;
    assert_eq!(
        (novel.how, novel.kit.as_str(), novel.included),
        (WorkHow::Novel, "long-form-narrative", true)
    );
    let poems = work(&plan.works, "obras/poemas")?;
    assert_eq!(
        (
            poems.kit.as_str(),
            poems.kit_by,
            poems.files,
            poems.id.as_str()
        ),
        ("poetry", KitBy::Words, 2, "poemas")
    );
    assert_eq!(poems.title, "Poemas");
    let stories = work(&plan.works, "obras/cuentos")?;
    assert_eq!(
        (stories.kit.as_str(), stories.kit_by),
        ("short-prose", KitBy::Label)
    );
    assert_eq!(stories.title, "Cuentos del puerto");
    let prose = work(&plan.works, "obras/prosa-poetica")?;
    assert_eq!(
        (prose.kit.as_str(), prose.kit_by, prose.files),
        ("short-prose", KitBy::Words, 1)
    );
    Ok(())
}

#[test]
fn a_loose_text_is_a_work_when_it_says_so_and_stays_out_until_the_author_asks_when_it_does_not()
-> Test {
    let (_dir, _space, engine) = started()?;
    let plan = engine.space_plan()?;
    let letter = work(&plan.works, "obras/Una carta.md")?;
    assert_eq!(
        (letter.how, letter.included, letter.title.as_str()),
        (WorkHow::File, true, "Una carta sin sobre")
    );
    assert!(!work(&plan.works, "obras/Apunte suelto.md")?.included);
    Ok(())
}

#[test]
fn the_plan_names_the_space_says_what_it_leaves_alone_and_writes_nothing() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    let plan = engine.space_plan()?;
    assert_eq!(plan.name.value, "Noria");
    assert_eq!(plan.name.source, NameSource::Label);
    for left in ["marca/", "redes/", "output/", "AGENTS.md"] {
        assert!(plan.untouched.contains(&left.to_owned()), "{left}");
    }
    assert_eq!(plan.guides, ["escritura/guia-narrativa.md", "origen.md"]);
    assert_eq!(files(&space)?, before);
    assert!(!space.join(".vivarium/migration-space.json").exists());
    Ok(())
}

#[test]
fn two_files_with_the_same_text_are_one_decision_and_the_loose_one_is_left_out_by_default() -> Test
{
    let (_dir, _space, engine) = started()?;
    let plan = engine.space_plan()?;
    assert_eq!(plan.duplicates.len(), 1);
    let pair = &plan.duplicates[0];
    assert_eq!(
        (pair.first.as_str(), pair.second.as_str(), pair.same),
        (
            "obras/Te vi aparecer.md",
            "obras/prosa-poetica/te-vi-aparecer.md",
            true
        )
    );
    assert_eq!(pair.decision.as_deref(), Some("obras/Te vi aparecer.md"));
    // The one left out is not a part of any work; the other stays in its folder's.
    let prose = work(&plan.works, "obras/prosa-poetica")?;
    assert_eq!(prose.files, 1);
    Ok(())
}

#[test]
fn files_that_look_alike_but_differ_wait_for_the_author() -> Test {
    let (_dir, space, engine) = started()?;
    fs::write(
        space.join("obras/Te vi aparecer.md"),
        "# Te vi aparecer\n\nOtra versión, con otro final.\n",
    )?;
    let plan = engine.space_plan()?;
    let pair = &plan.duplicates[0];
    assert!(!pair.same);
    assert_eq!(pair.decision, None);
    // The loose file is not brought in unless she asks, but she is asked which of the two she keeps.
    assert!(!plan.ready);
    engine.set_work_included("obras/Te vi aparecer.md", Some(true))?;
    engine.set_work_kit("obras/Te vi aparecer.md", Some("short-prose".to_owned()))?;
    assert!(!engine.space_plan()?.ready);
    engine.decide_duplicate(
        "obras/Te vi aparecer.md",
        "obras/prosa-poetica/te-vi-aparecer.md",
        Some("both".to_owned()),
    )?;
    assert!(engine.space_plan()?.ready);
    assert!(
        engine
            .decide_duplicate(
                "obras/Te vi aparecer.md",
                "obras/prosa-poetica/te-vi-aparecer.md",
                Some("otro".to_owned())
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn a_folder_that_no_label_and_no_word_names_is_asked_for_its_kit() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("obras/varios"))?;
    fs::write(space.join("obras/varios/uno.md"), "# Uno\n\nTexto.\n")?;
    let plan = engine.space_plan()?;
    let varied = work(&plan.works, "obras/varios")?;
    assert_eq!(varied.kit_by, KitBy::Asked);
    assert!(!plan.ready);
    engine.set_work_kit("obras/varios", Some("poetry".to_owned()))?;
    let plan = engine.space_plan()?;
    let varied = work(&plan.works, "obras/varios")?;
    assert_eq!(
        (varied.kit.as_str(), varied.kit_by),
        ("poetry", KitBy::Chosen)
    );
    assert!(plan.ready);
    assert!(
        engine
            .set_work_kit("obras/varios", Some("nada".to_owned()))
            .is_err()
    );
    assert!(
        engine
            .set_work_kit("obras/no-existe", Some("poetry".to_owned()))
            .is_err()
    );
    Ok(())
}

#[test]
fn the_name_of_the_space_and_of_a_work_are_the_authors_to_change() -> Test {
    let (_dir, _space, engine) = started()?;
    engine.set_space_name("  Rio   Barrera ")?;
    engine.set_work_title("obras/poemas", "Mareas")?;
    let plan = engine.space_plan()?;
    assert_eq!(
        (plan.name.value.as_str(), plan.name.source),
        ("Rio Barrera", NameSource::Chosen)
    );
    assert_eq!(work(&plan.works, "obras/poemas")?.title, "Mareas");
    assert!(engine.set_space_name("una\u{7}línea").is_err());
    assert!(
        engine
            .set_work_title("obras/poemas", &"x".repeat(300))
            .is_err()
    );
    engine.set_work_title("obras/poemas", "")?;
    assert_eq!(
        work(&engine.space_plan()?.works, "obras/poemas")?.title,
        "Poemas"
    );
    Ok(())
}

const LOSER: &str = "obras/prosa-poetica/te-vi-aparecer.md";

/// A space with two texts of one title, asked and decided: the one with accents is kept.
fn decided_between_two() -> Result<(tempfile::TempDir, std::path::PathBuf, Engine), Box<dyn Error>>
{
    let (dir, space, engine) = started()?;
    fs::write(
        space.join("obras/Te vi aparecer.md"),
        "# Te vi aparecer\n\nOtra versión, con otro final.\n",
    )?;
    // Asked, not picked: the plan waits for her word, though the loose file is not brought by itself.
    assert!(!engine.space_plan()?.ready);
    engine.decide_duplicate("obras/Te vi aparecer.md", LOSER, Some(LOSER.to_owned()))?;
    let plan = engine.space_plan()?;
    // The kept file is no work of its own: it is in its twin's.
    assert!(plan.ready && work(&plan.works, "obras/Te vi aparecer.md").is_err());
    assert!(work(&plan.works, "obras/prosa-poetica")?.included);
    Ok((dir, space, engine))
}

#[test]
fn the_file_she_keeps_of_two_with_one_title_is_brought_and_the_other_goes_to_the_archive() -> Test {
    let (_dir, space, engine) = decided_between_two()?;
    let before = files(&space)?;
    let ids = included_ids(&engine.space_plan()?);
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, &ids)?;
    let after = files(&space)?;
    let archived = after.get("prosa-poetica/archive/te-vi-aparecer.md");
    assert_eq!(archived, before.get(LOSER));
    assert!(!after.contains_key(LOSER) && !after.contains_key("obras/Te vi aparecer.md"));
    assert!(kept_text(&after)?.contains("Otra versión, con otro final."));
    // It takes its twin's place in the work: no work of its own, and the original of the kept one is archived there.
    assert!(!after.keys().any(|path| path.starts_with("te-vi-aparecer/")));
    assert!(after.contains_key("prosa-poetica/archive/Te vi aparecer.md"));
    Ok(())
}

/// The prose poems of the space with two texts more, one before the twin and one after it, and the one with
/// accents kept in the twin's place: brought in.
fn brought_with_a_kept_text_among_three() -> Result<Files, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    fs::write(
        space.join("obras/prosa-poetica/a-primero.md"),
        "# Primero\n\nUno.\n",
    )?;
    fs::write(
        space.join("obras/prosa-poetica/z-ultimo.md"),
        "# Último\n\nTres.\n",
    )?;
    fs::write(
        space.join("obras/Te vi aparecer.md"),
        "# Te vi aparecer\n\nOtra versión, con otro final.\n",
    )?;
    engine.decide_duplicate("obras/Te vi aparecer.md", LOSER, Some(LOSER.to_owned()))?;
    let ids = included_ids(&engine.space_plan()?);
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, &ids)?;
    files(&space)
}

/// The order a branch of the prose poems says it has.
fn order_of(after: &Files, name: &str) -> Result<String, Box<dyn Error>> {
    let branch = text(after, &format!("prosa-poetica/branches/{name}.md"))?;
    Ok(branch
        .lines()
        .find(|line| line.starts_with("x-vivarium-order:"))
        .unwrap_or_default()
        .to_owned())
}

#[test]
fn the_kept_file_is_read_in_the_place_its_twin_had_among_the_texts_of_the_work() -> Test {
    let after = brought_with_a_kept_text_among_three()?;
    assert_eq!(order_of(&after, "a-primero")?, "x-vivarium-order: 1");
    assert_eq!(order_of(&after, "te-vi-aparecer")?, "x-vivarium-order: 2");
    assert_eq!(order_of(&after, "z-ultimo")?, "x-vivarium-order: 3");
    assert!(kept_text(&after)?.contains("Otra versión"));
    Ok(())
}

fn kept_text(after: &Files) -> Result<String, Box<dyn Error>> {
    text(after, "prosa-poetica/branches/te-vi-aparecer.md")
}

/// The folders of the works of texts the plan brings.
fn included_ids(plan: &crate::migration::SpacePlan) -> Vec<String> {
    plan.works
        .iter()
        .filter(|made| made.included && made.how != crate::migration::WorkHow::Novel)
        .map(|made| made.id.clone())
        .collect()
}

type Files = std::collections::BTreeMap<String, Vec<u8>>;

/// The space before and after the plan was applied and every work of texts was made.
fn applied() -> Result<(Files, Files), Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(
        &engine,
        &["poemas", "cuentos", "prosa-poetica", "una-carta"],
    )?;
    Ok((before, files(&space)?))
}

#[test]
fn applying_the_plan_names_the_space_and_makes_a_work_of_each_folder_of_texts() -> Test {
    let (before, after) = applied()?;
    // The name is in the marker.
    assert!(text(&after, "vivarium.yml")?.contains("name: \"Noria\"\n"));
    // A folder of poems: a work of the poetry kit, each poem a branch of the poem type with its own bytes.
    assert!(text(&after, "poemas/index.md")?.contains("x-vivarium-kit: poetry\n"));
    let poem = text(&after, "poemas/branches/marea.md")?;
    assert!(poem.contains("x-vivarium-level: poema\n") && poem.contains("title: \"Marea\"\n"));
    assert!(
        poem.ends_with("La sal en los dedos,\nel nombre en la espuma.\n"),
        "{poem}"
    );
    assert_eq!(
        after.get("poemas/archive/marea.md"),
        before.get("obras/poemas/marea.md")
    );
    assert!(!after.contains_key("obras/poemas/marea.md"));
    Ok(())
}

#[test]
fn the_index_of_a_folder_gives_the_name_and_the_kit_and_goes_to_the_archive_with_its_bytes() -> Test
{
    let (before, after) = applied()?;
    let stories = text(&after, "cuentos/index.md")?;
    assert!(stories.contains("title: \"Cuentos del puerto\""));
    assert!(stories.contains("x-vivarium-kit: short-prose\n"));
    assert_eq!(
        after.get("cuentos/archive/legacy-index.md"),
        before.get("obras/cuentos/index.md")
    );
    assert!(after.contains_key("cuentos/branches/la-barca.md"));
    // A loose text that says it is a work is a work of one text.
    assert!(text(&after, "una-carta/index.md")?.contains("title: \"Una carta sin sobre\""));
    Ok(())
}

#[test]
fn what_is_left_out_stays_where_it_was_and_nothing_that_is_not_hers_to_touch_changes() -> Test {
    let (before, after) = applied()?;
    // The duplicate left out and the ignored text stay where they were.
    assert!(
        after.contains_key("obras/Te vi aparecer.md")
            && after.contains_key("obras/Apunte suelto.md")
    );
    assert!(after.contains_key("obras/prosa-poetica/oculto.md"));
    assert!(after.contains_key("prosa-poetica/branches/te-vi-aparecer.md"));
    for kept in [
        "marca/guia.md",
        "redes/plan.md",
        "output/a.md",
        "AGENTS.md",
        "escritura/guia-narrativa.md",
        "origen.md",
        "skills/voz-noria/SKILL.md",
    ] {
        assert_eq!(after.get(kept), before.get(kept), "{kept}");
    }
    // The README of `obras/` describes works that are not there any more: it is archived in the space's own archive.
    assert!(!after.contains_key("obras/README.md"));
    assert!(after.contains_key("archive/obras/README.md"));
    // The novel waits for its own proposal.
    assert!(after.contains_key("noria/biblia/01-lena-vidal.md"));
    assert!(!after.keys().any(|path| path.starts_with("noria/roots/")));
    Ok(())
}

#[test]
fn the_conversion_of_a_folder_of_texts_can_be_undone() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, &["poemas"])?;
    let kept = engine.undo_migration("poemas")?;
    assert!(kept.is_empty(), "{kept:?}");
    let after = files(&space)?;
    for path in before
        .keys()
        .filter(|path| path.starts_with("obras/poemas/"))
    {
        assert_eq!(after.get(path), before.get(path), "{path}");
    }
    assert!(!after.keys().any(|path| path.starts_with("poemas/")));
    Ok(())
}

#[test]
fn a_label_never_makes_a_path() -> Test {
    let (_dir, space, engine) = started()?;
    fs::write(
        space.join("obras/Una carta.md"),
        "---\nvivarium:\n  obra: \"../../fuera\"\n  tipo_de_obra: \"/etc\"\n---\n\nTexto.\n",
    )?;
    let plan = engine.space_plan()?;
    let letter = work(&plan.works, "obras/Una carta.md")?;
    assert_eq!(letter.id, "una-carta");
    assert_eq!(letter.title, "../../fuera");
    assert_eq!(letter.kit_by, KitBy::Words);
    assert!(!crate::migration::inside(&space, "../x"));
    assert!(!crate::migration::inside(&space, "/etc/passwd"));
    assert!(crate::migration::inside(&space, "obras/poemas/marea.md"));
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, &["una-carta"])?;
    let outside = space.parent().ok_or("a parent")?;
    assert!(!Path::new(outside).join("fuera").exists());
    Ok(())
}

#[test]
fn the_default_name_of_a_space_is_its_folder_read_as_words_and_never_its_agents_file() -> Test {
    let (_dir, space, engine) = started()?;
    fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    let plan = engine.space_plan()?;
    let folder = space
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("a name")?;
    assert_eq!(plan.name.source, NameSource::Folder);
    assert_eq!(plan.name.value, crate::migration::readable_name(folder));
    assert_ne!(plan.name.value, "Noria", "AGENTS.md was read for a name");
    assert_eq!(
        crate::migration::readable_name("rio-barrera"),
        "Rio Barrera"
    );
    assert_eq!(
        crate::migration::readable_name("mi_espacio-de  trabajo"),
        "Mi Espacio De Trabajo"
    );
    // The label of the space's index counts too, and the marker's wins when both say it.
    fs::write(
        space.join("index.md"),
        "---\nvivarium: { espacio: \"Del índice\" }\n---\n",
    )?;
    assert_eq!(engine.space_plan()?.name.value, "Del índice");
    fs::write(
        space.join("vivarium.yml"),
        "vivarium: { espacio: \"Del marcador\" }\n",
    )?;
    let plan = engine.space_plan()?;
    assert_eq!(
        (plan.name.value.as_str(), plan.name.source),
        ("Del marcador", NameSource::Label)
    );
    Ok(())
}

const IN_LINES: &str =
    "# Te vi aparecer\n\nSentada en el banco,\nmasticando lento,\nme sonreíste.\n";

#[test]
fn a_short_text_written_in_lines_is_of_the_type_that_shows_them_and_her_bytes_are_the_same() -> Test
{
    let (_dir, space, engine) = started()?;
    fs::write(space.join("obras/prosa-poetica/lineas.md"), IN_LINES)?;
    let ids = included_ids(&engine.space_plan()?);
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, &ids)?;
    let after = files(&space)?;
    let branch = text(&after, "prosa-poetica/branches/lineas.md")?;
    assert!(
        branch.contains("x-vivarium-level: texto-en-lineas"),
        "{branch}"
    );
    assert!(branch.ends_with("Sentada en el banco,\nmasticando lento,\nme sonreíste.\n"));
    // The editor reads it as verse: each line is a line of the text.
    let view = engine.open_branch("prosa-poetica", "branches/lineas.md")?;
    assert!(view.level.verse);
    Ok(())
}
