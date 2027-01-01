//! The Escaleta's view of the work (owner request 2026-12-12): the tree in reading order, section by section, and the
//! words of the outline that name a branch. Both are read, never written.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::documents::outline::{OutlineReference, OutlineStructure};
use crate::engine::Engine;
use crate::tree::payload::NodeStatus;

type Test = Result<(), Box<dyn Error>>;

fn file(level: &str, order: u32, status: &str, extra: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n{extra}---\n\n{text}\n"
    )
}

/// A space with one work holding the given files (paths below `branches/`).
fn space(name: &str, files: &[(&str, String)]) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("outline-{name}"))?;
    fs::create_dir_all(root.join("work/branches"))?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\n---\n",
    )?;
    for (path, source) in files {
        let target = root.join("work/branches").join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, source)?;
    }
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-12T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    Ok((engine, root))
}

fn set_time(path: &Path, seconds: u64) -> Test {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
    fs::File::options()
        .write(true)
        .open(path)?
        .set_modified(time)?;
    Ok(())
}

/// Two episodes: the first published, the second with a plan, an eve, and a chapter with two parts.
fn serial() -> Vec<(&'static str, String)> {
    let mut files = published_episode();
    files.extend(drafted_episode());
    files
}

fn published_episode() -> Vec<(&'static str, String)> {
    let day = "x-vivarium-published: \"2026-11-20\"\n";
    vec![
        (
            "ep1/branch.md",
            file(
                "episode",
                1,
                "stable",
                day,
                "## Plan del episodio\n\nUna noche de baile.",
            ),
        ),
        (
            "ep1/eve-lev.md",
            file(
                "part",
                0,
                "stable",
                &format!("x-vivarium-label: \"Víspera · Lev\"\n{day}"),
                "Lev mira.",
            ),
        ),
        ("ep1/ch-1/branch.md", file("chapter", 1, "stable", "", "")),
        (
            "ep1/ch-1/part-1.md",
            file("part", 1, "stable", day, "Sal, luz, mar."),
        ),
    ]
}

fn drafted_episode() -> Vec<(&'static str, String)> {
    let plan = "**Cuándo.** Noviembre.\n\n## Plan del episodio\n\nSale de [la Escaleta](../x.md). Nora **vuelve**.";
    vec![
        (
            "ep2/branch.md",
            file("episode", 2, "draft", "title: \"Santa Clarisa\"\n", plan),
        ),
        (
            "ep2/eve-lucinda.md",
            file(
                "part",
                0,
                "draft",
                "x-vivarium-label: \"Víspera · Lucinda\"\n",
                "Lucinda espera.",
            ),
        ),
        (
            "ep2/ch-2/branch.md",
            file("chapter", 1, "draft", "title: \"Edith\"\n", ""),
        ),
        (
            "ep2/ch-2/part-1.md",
            file("part", 1, "approved", "", "Cuatro cinco seis siete."),
        ),
        (
            "ep2/ch-2/part-2.md",
            file("part", 2, "draft", "", "Ocho nueve."),
        ),
    ]
}

#[test]
fn the_sections_are_the_branches_that_hold_a_plan_with_the_units_below_as_rows() -> Test {
    let (engine, _root) = space("sections", &serial())?;
    let structure = engine.outline_structure("work")?;
    let titles: Vec<&str> = structure
        .sections
        .iter()
        .map(|section| section.label.as_str())
        .collect();
    assert_eq!(titles, ["Episodio 1", "2 · Santa Clarisa"]);
    let second = &structure.sections[1];
    assert_eq!(second.number_text.as_deref(), Some("2"));
    assert_eq!(second.title.as_deref(), Some("Santa Clarisa"));
    let rows: Vec<(&str, u32)> = second
        .rows
        .iter()
        .map(|row| (row.label.as_str(), row.depth))
        .collect();
    assert_eq!(
        rows,
        [
            ("Víspera · Lucinda", 0),
            ("2 · Edith", 0),
            ("Parte (I)", 1),
            ("Parte (II)", 1)
        ]
    );
    Ok(())
}

#[test]
fn a_section_quotes_its_own_plan_and_a_branch_without_a_plan_type_does_not() -> Test {
    let (engine, _root) = space("plan", &serial())?;
    let structure = engine.outline_structure("work")?;
    assert_eq!(
        structure.sections[0].plan.as_deref(),
        Some("Una noche de baile.")
    );
    assert_eq!(
        structure.sections[1].plan.as_deref(),
        Some("Sale de la Escaleta. Nora vuelve.")
    );
    Ok(())
}

#[test]
fn rows_say_their_type_status_day_and_words_and_a_chapter_sums_its_parts() -> Test {
    let (engine, _root) = space("rows", &serial())?;
    let structure = engine.outline_structure("work")?;
    let first = &structure.sections[0];
    let part = first
        .rows
        .iter()
        .find(|row| row.label == "Parte (I)")
        .ok_or("no part")?;
    assert_eq!(part.level.id, "part");
    assert_eq!(part.status, Some(NodeStatus::Published));
    assert_eq!(part.day.as_deref(), Some("2026-11-20"));
    assert_eq!(part.words, Some(3));
    let second = &structure.sections[1];
    let chapter = second
        .rows
        .iter()
        .find(|row| row.id == "branches/ep2/ch-2/branch.md")
        .ok_or("no chapter")?;
    assert!(chapter.container);
    assert_eq!(chapter.words, Some(6));
    Ok(())
}

#[test]
fn a_section_whose_units_are_all_published_is_published_and_the_one_with_the_resume_is_marked()
-> Test {
    let (engine, root) = space("resume", &serial())?;
    // E154: the work goes on at a draft, never at an approved text.
    set_time(
        &root.join("work/branches/ep2/ch-2/part-2.md"),
        1_800_000_000,
    )?;
    let structure = engine.outline_structure("work")?;
    assert!(structure.sections[0].published);
    assert!(!structure.sections[1].published);
    assert!(!structure.sections[0].resume);
    assert!(structure.sections[1].resume);
    let marked: Vec<&str> = structure
        .sections
        .iter()
        .flat_map(|section| section.rows.iter())
        .filter(|row| row.resume)
        .map(|row| row.label.as_str())
        .collect();
    assert_eq!(marked, ["Parte (II)"]);
    Ok(())
}

#[test]
fn a_point_of_view_shows_on_the_row_that_names_it_and_a_row_with_none_has_none() -> Test {
    let mut files = serial();
    files.push((
        "ep2/ch-3/branch.md",
        file(
            "chapter",
            2,
            "draft",
            "x-vivarium-point-of-view: \"/roots/people/nora.md\"\n",
            "",
        ),
    ));
    files.push(("ep2/ch-3/part-1.md", file("part", 1, "draft", "", "Diez.")));
    let (engine, root) = space("pov", &files)?;
    fs::create_dir_all(root.join("work/roots/people"))?;
    fs::write(
        root.join("work/roots/people/nora.md"),
        "---\ntype: Character\ntitle: Nora\n---\n\nNora.\n",
    )?;
    let structure = engine.outline_structure("work")?;
    let rows = &structure.sections[1].rows;
    let told = rows
        .iter()
        .find(|row| row.id == "branches/ep2/ch-3/branch.md")
        .ok_or("no chapter")?;
    assert_eq!(told.point_of_view.as_deref(), Some("Nora"));
    assert!(
        rows.iter()
            .filter(|row| row.id != told.id)
            .all(|row| row.point_of_view.is_none())
    );
    Ok(())
}

#[test]
fn a_work_with_no_branch_has_no_section() -> Test {
    let (engine, _root) = space("empty", &[])?;
    assert!(engine.outline_structure("work")?.sections.is_empty());
    Ok(())
}

#[test]
fn a_collection_of_texts_at_the_top_is_one_section_of_rows_with_no_plan_and_no_point_of_view()
-> Test {
    let files = vec![
        (
            "poem-a.md",
            file("text", 1, "draft", "title: \"Marea\"\n", "Sal y luz."),
        ),
        (
            "poem-b.md",
            file("text", 2, "draft", "title: \"Faro\"\n", "Una vez."),
        ),
    ];
    let (engine, _root) = space("poems", &files)?;
    let structure = engine.outline_structure("work")?;
    assert_eq!(structure.sections.len(), 1);
    let section = &structure.sections[0];
    assert_eq!(section.id, None);
    assert_eq!(section.plan, None);
    let titles: Vec<Option<&str>> = section
        .rows
        .iter()
        .map(|row| row.title.as_deref())
        .collect();
    assert_eq!(titles, [Some("Marea"), Some("Faro")]);
    assert!(
        section
            .rows
            .iter()
            .all(|row| row.point_of_view.is_none() && row.depth == 0)
    );
    Ok(())
}

/// A work of short texts: a section with a text planned for a day, and a text of a type that kit does not have.
fn short_texts(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let planned = "x-vivarium-planned: 2026-12-20\n";
    let files = [
        ("mar/branch.md", file("seccion", 1, "draft", "", "")),
        ("mar/ola.md", file("texto", 1, "draft", planned, "Sube.")),
        ("mar/sal.md", file("chapter", 2, "draft", "", "Baja.")),
    ];
    let (engine, root) = space(name, &files)?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\nx-vivarium-kit: short-prose\n---\n",
    )?;
    Ok((engine, root))
}

#[test]
fn a_work_of_another_kit_is_divided_in_its_own_types() -> Test {
    let (engine, _root) = short_texts("own-types")?;
    let structure = engine.outline_structure("work")?;
    let section = structure.sections.first().ok_or("no section")?;
    let level = section.level.as_ref().ok_or("no type")?;
    assert_eq!(level.label, "Sección");
    let rows: Vec<_> = section
        .rows
        .iter()
        .map(|row| (row.level.label.as_str(), row.day.as_deref()))
        .collect();
    assert_eq!(rows, [("Texto", Some("2026-12-20"))]);
    Ok(())
}

#[test]
fn a_branch_that_this_kind_of_work_does_not_number_is_named_by_no_number() -> Test {
    let texts = vec!["Lo que pasa en el capítulo 1.".to_owned()];
    let (engine, _root) = short_texts("own-numbers")?;
    let found = engine.outline_references("work", &texts)?;
    assert_eq!(found, [vec![]]);
    Ok(())
}

#[test]
fn references_in_the_outline_name_the_branches_and_a_wrong_number_names_none() -> Test {
    let (engine, _root) = space("references", &serial())?;
    let texts = vec![
        "En el capítulo 1 y el episodio 2, no en el capítulo 9.".to_owned(),
        "Dice «Santa Clarisa».".to_owned(),
        String::new(),
    ];
    let found = engine.outline_references("work", &texts)?;
    let first: Vec<(&str, u32, u32)> = found[0]
        .iter()
        .map(|link| (link.branch_id.as_str(), link.start, link.end))
        .collect();
    assert_eq!(
        first,
        [
            ("branches/ep1/ch-1/branch.md", 6, 16),
            ("branches/ep2/branch.md", 22, 32)
        ]
    );
    assert_eq!(found[1].len(), 1);
    assert_eq!(found[1][0].branch_id, "branches/ep2/branch.md");
    assert!(found[2].is_empty());
    Ok(())
}

#[test]
fn the_people_a_table_cell_lists_are_the_known_characters_by_name_or_alias() -> Test {
    let (engine, root) = space("people", &serial())?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    for (path, text) in [
        (
            "roots/characters/aida-barnes.md",
            "---\ntype: Character\ntitle: Aida Barnes\nx-vivarium-alias:\n  - Mollie\n---\n",
        ),
        (
            "roots/characters/lev-atkinson.md",
            "---\ntype: Character\ntitle: Lev Atkinson\n---\n",
        ),
        (
            "roots/places/casa.md",
            "---\ntype: Place\ntitle: Casa\n---\n",
        ),
    ] {
        let target = root.join("work").join(path);
        fs::create_dir_all(target.parent().ok_or("no folder")?)?;
        fs::write(target, text)?;
    }
    let found = engine.outline_people(
        "work",
        &[
            "Mollie y Lev".to_owned(),
            "Casa".to_owned(),
            "Nadie".to_owned(),
        ],
    )?;
    let first: Vec<(&str, u32, u32)> = found[0]
        .iter()
        .map(|link| (link.root_id.as_str(), link.start, link.end))
        .collect();
    assert_eq!(
        first,
        [
            ("roots/characters/aida-barnes.md", 0, 6),
            ("roots/characters/lev-atkinson.md", 9, 12)
        ]
    );
    assert!(found[1].is_empty(), "a place is not a person");
    assert!(found[2].is_empty());
    Ok(())
}

#[test]
fn reading_the_structure_and_the_references_changes_no_file() -> Test {
    let (engine, root) = space("reads", &serial())?;
    let before = tree_bytes(&root)?;
    engine.outline_structure("work")?;
    engine.outline_references("work", &["capítulo 1".to_owned()])?;
    assert_eq!(tree_bytes(&root)?, before);
    Ok(())
}

type Bytes = Vec<(PathBuf, Vec<u8>)>;

fn tree_bytes(root: &Path) -> Result<Bytes, Box<dyn Error>> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path
                .components()
                .any(|part| part.as_os_str() == ".vivarium")
            {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                found.push((path.clone(), fs::read(path)?));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The author's own work, read from where `VIVARIUM_REAL_WORK` points (a work folder, outside the repository),
/// as a check that what the resolver finds on the real outline is what the author means. With the variable unset
/// it checks nothing.
#[test]
fn the_authors_real_outline_resolves_through_the_engine() -> Test {
    let Ok(real) = std::env::var("VIVARIUM_REAL_WORK") else {
        return Ok(());
    };
    let root = TestFolder::new("real-outline")?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    copy(Path::new(&real), &root.join("work"))?;
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-12T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    let text = fs::read_to_string(root.join("work/outline.md"))?;
    let found = engine.outline_references("work", std::slice::from_ref(&text))?;
    let structure = engine.outline_structure("work")?;
    report(&text, &found[0], &structure);
    assert!(!found[0].is_empty() && !structure.sections.is_empty());
    Ok(())
}

fn report(text: &str, found: &[OutlineReference], structure: &OutlineStructure) {
    let units: Vec<u16> = text.encode_utf16().collect();
    for link in found {
        let shown = String::from_utf16_lossy(&units[link.start as usize..link.end as usize]);
        eprintln!("{shown} -> {}", link.branch_id);
    }
    eprintln!("resolved {}", found.len());
    for section in &structure.sections {
        let (rows, published, resume) = (section.rows.len(), section.published, section.resume);
        eprintln!(
            "{} | rows {rows} | published {published} | resume {resume}",
            section.label
        );
    }
}

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_name() == ".git" {
            continue;
        }
        if entry.path().is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
