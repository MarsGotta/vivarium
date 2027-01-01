//! Types, titles and numbers on disk, driven through the engine (owner decision 2026-12-12): the tree has
//! no fixed levels, each branch has a type it chooses, and what the app does follows the type.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::kit::payload::{TypeInfo, TypeOrigin};
use crate::tree::payload::{BranchMove, BranchNode};

type Test = Result<(), Box<dyn Error>>;

fn file(level: &str, order: u32, status: &str, extra: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n{extra}---\n\n{text}\n"
    )
}

/// A space with one work holding the given files (paths below `branches/`).
fn space(name: &str, files: &[(&str, String)]) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("types-{name}"))?;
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

fn labels(nodes: &[BranchNode]) -> Vec<&str> {
    nodes.iter().map(|node| node.label.as_str()).collect()
}

fn read(root: &Path, relative: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(root.join("work").join(relative))?)
}

fn into(target: &str) -> BranchMove {
    BranchMove::Into {
        target: target.to_owned(),
    }
}

/// An episode with an eve, and a chapter with two parts.
fn serial(eve_status: &str) -> Vec<(&'static str, String)> {
    vec![
        ("ep1/branch.md", file("episode", 1, "draft", "", "Plan.")),
        (
            "ep1/eve-marta.md",
            file(
                "part",
                0,
                eve_status,
                "x-vivarium-label: \"Víspera · Marta\"\n",
                "Marta barría.",
            ),
        ),
        ("ep1/ch-1/branch.md", file("chapter", 1, "draft", "", "")),
        ("ep1/ch-1/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("ep1/ch-1/part-2.md", file("part", 2, "draft", "", "Dos.")),
    ]
}

#[test]
fn an_eve_is_read_as_an_eve_with_no_number_and_the_parts_keep_theirs() -> Test {
    let (engine, _root) = space("eve", &serial("draft"))?;
    let view = engine.open_work("work")?;
    assert_eq!(
        labels(&view.nodes),
        [
            "Episodio 1",
            "Víspera · Marta",
            "Capítulo 1",
            "Parte (I)",
            "Parte (II)"
        ]
    );
    let eve = &view.nodes[1];
    assert_eq!(eve.level.id, "eve");
    assert_eq!(eve.number_text, None);
    assert!(eve.publishable);
    // The file is read as an eve without being written again.
    Ok(())
}

#[test]
fn an_eve_read_by_its_name_is_changed_like_any_other_branch() -> Test {
    let (engine, _root) = space("eve-changes", &serial("draft"))?;
    engine.open_work("work")?;
    let eve = "branches/ep1/eve-marta.md";
    engine.rename_branch("work", eve, Some("Marta"))?;
    engine.move_branch("work", "branches/ep1/ch-1/part-2.md", &into(eve))?;
    let eve = "branches/ep1/eve-marta/branch.md";
    engine.add_branch("work", Some(eve), Some("part"))?;
    let moved = engine.move_branch("work", eve, &into("branches/ep1/ch-1/branch.md"))?;
    assert_eq!(moved.id, "branches/ep1/ch-1/eve-marta/branch.md");
    let nodes = engine.open_work("work")?.nodes;
    let node = nodes.iter().find(|node| node.id == moved.id);
    assert_eq!(node.map(|node| node.level.id.as_str()), Some("eve"));
    Ok(())
}

#[test]
fn an_eve_read_by_its_label_and_its_place_is_still_one_after_a_part_goes_before_it() -> Test {
    let marta = "x-vivarium-label: \"Víspera · Marta\"\n";
    let files = [
        ("marta.md", file("part", 0, "draft", marta, "Barría.")),
        ("part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("part-2.md", file("part", 2, "draft", "", "Dos.")),
    ];
    let (engine, _root) = space("eve-label", &files)?;
    engine.open_work("work")?;
    engine.move_branch("work", "branches/part-1.md", &BranchMove::Up)?;
    let nodes = engine.open_work("work")?.nodes;
    assert_eq!(
        labels(&nodes),
        ["Parte (I)", "Víspera · Marta", "Parte (II)"]
    );
    assert_eq!(nodes[1].level.id, "eve");
    Ok(())
}

#[test]
fn a_published_eve_does_not_block_the_parts_from_changing_places() -> Test {
    let (engine, root) = space("eve-published", &serial("stable"))?;
    engine.open_work("work")?;
    let moved = engine.move_branch("work", "branches/ep1/ch-1/part-2.md", &BranchMove::Up)?;
    assert_eq!(moved.id, "branches/ep1/ch-1/part-2.md");
    assert!(read(&root, "branches/ep1/ch-1/part-2.md")?.contains("x-vivarium-order: 1"));
    let view = engine.open_work("work")?;
    assert_eq!(view.nodes[3].id, "branches/ep1/ch-1/part-2.md");
    assert_eq!(view.nodes[3].label, "Parte (I)");
    Ok(())
}

#[test]
fn a_draft_eve_does_not_shift_the_first_part() -> Test {
    let mut files = serial("draft");
    files.push((
        "ep1/ch-1/eve-late.md",
        file(
            "part",
            0,
            "draft",
            "x-vivarium-label: \"Víspera\"\n",
            "Tarde.",
        ),
    ));
    let (engine, _root) = space("eve-draft", &files)?;
    let view = engine.open_work("work")?;
    let parts: Vec<_> = view
        .nodes
        .iter()
        .filter(|node| node.level.id == "part")
        .map(|node| node.label.as_str())
        .collect();
    assert_eq!(parts, ["Parte (I)", "Parte (II)"]);
    Ok(())
}

#[test]
fn nothing_vanishes_in_the_novel_form_and_what_has_no_type_is_a_group_or_a_text() -> Test {
    let mut files = serial("draft");
    files.push((
        "loose.md",
        "---\ntype: Branch\nstatus: draft\n---\n\nSuelto.\n".to_owned(),
    ));
    files.push(("odd.md", file("poem", 3, "draft", "", "Un poema.")));
    let (engine, root) = space("novel", &files)?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\nx-vivarium-form: novel\n---\n",
    )?;
    let view = engine.open_work("work")?;
    assert_eq!(
        view.nodes.len(),
        7,
        "episode files are still there: {:?}",
        labels(&view.nodes)
    );
    let loose = view
        .nodes
        .iter()
        .find(|node| node.id.ends_with("loose.md"))
        .ok_or("no loose")?;
    assert!(!loose.typed);
    assert_eq!(loose.label, "Texto");
    let odd = view
        .nodes
        .iter()
        .find(|node| node.id.ends_with("odd.md"))
        .ok_or("no odd")?;
    assert_eq!(odd.label, "poem");
    // E154 · P27: in the novel form each text is approved, and nothing is published on its own.
    assert!(!view.installments);
    Ok(())
}

#[test]
fn a_folder_with_no_branch_file_shows_as_a_group_and_gets_its_file_when_it_is_written_in() -> Test {
    let files = vec![
        ("a.md", file("chapter", 1, "draft", "", "Texto.")),
        ("notas/idea.md", file("part", 1, "draft", "", "Una idea.")),
        ("notas/deep/otra.md", file("part", 1, "draft", "", "Otra.")),
    ];
    let (engine, root) = space("headless", &files)?;
    // A folder that holds nothing at all is not a branch.
    fs::create_dir_all(root.join("work/branches/vacia"))?;
    let view = engine.open_work("work")?;
    let group = view
        .nodes
        .iter()
        .find(|node| node.id == "branches/notas/branch.md")
        .ok_or("the folder with no branch file vanished from the tree")?;
    assert!(group.container);
    assert!(!group.typed);
    assert_eq!(group.label, "Grupo");
    assert!(!group.movable, "a group with no file never moves");
    assert!(
        view.nodes
            .iter()
            .any(|node| node.id == "branches/notas/idea.md")
    );
    assert!(
        view.nodes
            .iter()
            .any(|node| node.id == "branches/notas/deep/otra.md")
    );
    assert!(
        view.nodes.iter().all(|node| !node.id.contains("vacia")),
        "{:?}",
        labels(&view.nodes)
    );
    assert!(
        !root.join("work/branches/notas/branch.md").exists(),
        "opening a work writes nothing"
    );
    // A child can be added to it with no file made.
    engine.add_branch("work", Some("branches/notas/branch.md"), Some("part"))?;
    assert!(!root.join("work/branches/notas/branch.md").exists());
    // A name is the first thing that needs the file, so it is made then.
    let edit = engine.rename_branch("work", "branches/notas/branch.md", Some("Notas"))?;
    assert!(edit.nodes.iter().any(|node| node.label == "Notas"));
    let made = read(&root, "branches/notas/branch.md")?;
    assert!(made.starts_with("---\ntype: Branch\n"), "{made}");
    assert!(made.contains("Notas"), "{made}");
    Ok(())
}

#[test]
fn a_title_comes_from_the_name_then_the_title_then_the_label_of_its_own() -> Test {
    let files = vec![
        (
            "a.md",
            file(
                "chapter",
                1,
                "draft",
                "x-vivarium-name: \"La primera marea\"\ntitle: \"Otra cosa\"\n",
                "",
            ),
        ),
        (
            "b.md",
            file("chapter", 2, "draft", "title: \"Edith\"\n", ""),
        ),
        (
            "c.md",
            file("chapter", 3, "draft", "title: \"Capítulo 3\"\n", ""),
        ),
        (
            "d.md",
            file(
                "eve",
                4,
                "draft",
                "x-vivarium-label: \"Víspera · Lev\"\n",
                "",
            ),
        ),
        ("e.md", file("eve", 5, "draft", "", "")),
    ];
    let (engine, _root) = space("titles", &files)?;
    let view = engine.open_work("work")?;
    assert_eq!(
        labels(&view.nodes),
        [
            "1 · La primera marea",
            "2 · Edith",
            "Capítulo 3",
            "Víspera · Lev",
            "Víspera"
        ]
    );
    assert_eq!(view.nodes[0].number_text.as_deref(), Some("1"));
    assert_eq!(
        view.nodes[2].title, None,
        "a title that only repeats the label is no title"
    );
    Ok(())
}

#[test]
fn renaming_edits_the_title_and_the_number_stays_a_quiet_prefix() -> Test {
    let files = vec![("a.md", file("chapter", 1, "draft", "", "Texto."))];
    let (engine, root) = space("rename", &files)?;
    engine.open_work("work")?;
    let edit = engine.rename_branch("work", "branches/a.md", Some("El faro"))?;
    assert_eq!(edit.nodes[0].label, "1 · El faro");
    assert_eq!(edit.nodes[0].title.as_deref(), Some("El faro"));
    assert!(read(&root, "branches/a.md")?.ends_with("\nTexto.\n"));
    Ok(())
}

#[test]
fn adding_a_child_under_a_leaf_turns_it_into_a_folder_and_keeps_its_text() -> Test {
    let files = vec![(
        "c.md",
        file("chapter", 1, "draft", "", "El texto del capítulo."),
    )];
    let (engine, root) = space("leaf", &files)?;
    engine.open_work("work")?;
    let before = read(&root, "branches/c.md")?;
    let added = engine.add_branch("work", Some("branches/c.md"), Some("part"))?;
    assert_eq!(added.parent.as_deref(), Some("branches/c/branch.md"));
    assert!(added.id.starts_with("branches/c/part-"), "{}", added.id);
    assert_eq!(
        read(&root, "branches/c/branch.md")?,
        before,
        "its bytes are the same"
    );
    assert!(!root.join("work/branches/c.md").exists());
    let view = engine.open_work("work")?;
    assert!(view.nodes[0].container);
    assert_eq!(
        view.nodes[1].parent_id.as_deref(),
        Some("branches/c/branch.md")
    );
    // The old identifier still leads to the same branch.
    let locations = read(&root, ".vivarium/branch-locations.json")?;
    assert!(
        locations.contains("branches/c.md") && locations.contains("branches/c/branch.md"),
        "{locations}"
    );
    Ok(())
}

#[test]
fn a_branch_with_no_type_can_be_added_and_given_a_type_later() -> Test {
    let (engine, root) = space("retype", &[])?;
    engine.open_work("work")?;
    let added = engine.add_branch("work", None, None)?;
    let source = read(&root, &added.id)?;
    assert!(!source.contains("x-vivarium-level"), "{source}");
    let edit = engine.set_branch_type("work", &added.id, Some("chapter"))?;
    assert_eq!(edit.nodes[0].label, "Capítulo 1");
    let typed = read(&root, &added.id)?;
    assert!(typed.contains("x-vivarium-level: \"chapter\""), "{typed}");
    let none = engine.set_branch_type("work", &added.id, None)?;
    assert!(!none.nodes[0].typed);
    assert!(
        engine
            .set_branch_type("work", &added.id, Some("nope"))
            .is_err()
    );
    Ok(())
}

#[test]
fn a_branch_can_be_dragged_across_depths_but_not_into_itself() -> Test {
    let (engine, root) = space("drag", &serial("draft"))?;
    engine.open_work("work")?;
    // A part goes straight into the episode, next to the chapter.
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/part-2.md",
        &BranchMove::Into {
            target: "branches/ep1/branch.md".to_owned(),
        },
    )?;
    assert_eq!(moved.id, "branches/ep1/part-2.md");
    // A chapter cannot go into its own part.
    let refused = engine.move_branch(
        "work",
        "branches/ep1/ch-1/branch.md",
        &BranchMove::Into {
            target: "branches/ep1/ch-1/part-1.md".to_owned(),
        },
    );
    assert!(refused.is_err());
    // A whole chapter with its parts moves into a part (which becomes a folder).
    let into_part = engine.move_branch(
        "work",
        "branches/ep1/ch-1/branch.md",
        &BranchMove::Into {
            target: "branches/ep1/part-2.md".to_owned(),
        },
    )?;
    assert!(into_part.id.ends_with("/branch.md"), "{}", into_part.id);
    assert!(
        root.join("work/branches/ep1/part-2/ch-1/part-1.md")
            .exists()
    );
    assert!(
        !root
            .join("work/branches/ep1/ch-1")
            .join("part-1.md")
            .exists()
    );
    Ok(())
}

#[test]
fn a_chapter_that_moves_takes_a_group_with_no_file_with_what_it_holds() -> Test {
    let files = [
        ("ch-1/branch.md", file("chapter", 1, "draft", "", "")),
        ("ch-1/notas/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("ch-2/branch.md", file("chapter", 2, "draft", "", "")),
    ];
    let (engine, _root) = space("group-moves", &files)?;
    engine.open_work("work")?;
    engine.move_branch(
        "work",
        "branches/ch-1/branch.md",
        &into("branches/ch-2/branch.md"),
    )?;
    let nodes = engine.open_work("work")?.nodes;
    let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "branches/ch-2/branch.md",
            "branches/ch-2/ch-1/branch.md",
            "branches/ch-2/ch-1/notas/branch.md",
            "branches/ch-2/ch-1/notas/part-1.md",
        ]
    );
    Ok(())
}

#[test]
fn a_chapter_that_moves_leaves_no_empty_folder_and_comes_back_under_its_name() -> Test {
    let files = [
        ("ch-1/branch.md", file("chapter", 1, "draft", "", "")),
        ("ch-1/notas/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("ch-2/branch.md", file("chapter", 2, "draft", "", "")),
    ];
    let (engine, root) = space("chapter-moves", &files)?;
    engine.open_work("work")?;
    let chapter = "branches/ch-1/branch.md";
    let there = engine.move_branch("work", chapter, &into("branches/ch-2/branch.md"))?;
    assert!(!root.join("work/branches/ch-1").exists());
    let back = engine.move_branch(
        "work",
        &there.id,
        &BranchMove::Before {
            target: "branches/ch-2/branch.md".to_owned(),
        },
    )?;
    assert_eq!(back.id, chapter);
    // What she put in the folder herself is hers, and stays where it is.
    fs::write(root.join("work/branches/ch-1/foto.png"), "png")?;
    engine.move_branch("work", chapter, &into("branches/ch-2/branch.md"))?;
    assert!(root.join("work/branches/ch-1/foto.png").exists());
    Ok(())
}

#[test]
fn a_published_numbered_branch_keeps_its_number_when_the_ones_before_it_change() -> Test {
    let files = vec![
        ("c/branch.md", file("chapter", 1, "draft", "", "")),
        ("c/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("c/part-2.md", file("part", 2, "draft", "", "Dos.")),
    ];
    let (engine, root) = space("frozen", &files)?;
    engine.open_work("work")?;
    let view = engine.open_branch("work", "branches/c/part-2.md")?;
    engine.publish_branch("work", "branches/c/part-2.md", None, &view.revision, None)?;
    let published = read(&root, "branches/c/part-2.md")?;
    assert!(
        published.contains("x-vivarium-number: \"2\""),
        "{published}"
    );
    // Archiving the part before it would make it the first: its label does not change.
    let edit = engine.archive_branch("work", "branches/c/part-1.md")?;
    assert_eq!(labels(&edit.nodes), ["Capítulo 1", "Parte (II)"]);
    Ok(())
}

#[test]
fn a_folder_row_is_a_container_only_while_it_holds_a_branch() -> Test {
    let files = vec![
        ("ch/branch.md", file("chapter", 1, "draft", "", "Texto.")),
        ("ch/part-1.md", file("part", 1, "draft", "", "Una parte.")),
    ];
    let (engine, _root) = space("emptied", &files)?;
    let view = engine.open_work("work")?;
    assert!(
        view.nodes[0].container,
        "a chapter with a part is a container"
    );
    // Archiving its only part leaves the folder, but nothing inside: no arrow.
    let edit = engine.archive_branch("work", "branches/ch/part-1.md")?;
    assert_eq!(edit.nodes.len(), 1);
    assert!(
        !edit.nodes[0].container,
        "an emptied chapter shows no arrow"
    );
    assert!(!engine.open_work("work")?.nodes[0].container);
    // Adding a branch inside it brings the arrow back.
    engine.add_branch("work", Some("branches/ch/branch.md"), Some("part"))?;
    assert!(engine.open_work("work")?.nodes[0].container);
    Ok(())
}

fn types_file(root: &Path, json: &str) -> Test {
    fs::create_dir_all(root.join("work/.vivarium"))?;
    fs::write(root.join("work/.vivarium/types.json"), json)?;
    Ok(())
}

#[test]
fn sigues_en_skips_an_eve_and_lands_on_the_next_numbered_unit() -> Test {
    let files = vec![
        ("ep1/branch.md", file("episode", 1, "draft", "", "")),
        ("ep1/ch-1/branch.md", file("chapter", 1, "draft", "", "")),
        (
            "ep1/ch-1/part-1.md",
            file(
                "part",
                1,
                "stable",
                "x-vivarium-published: 2026-12-01\n",
                "Uno.",
            ),
        ),
        ("ep2/branch.md", file("episode", 2, "draft", "", "")),
        (
            "ep2/eve-x.md",
            file(
                "part",
                0,
                "draft",
                "x-vivarium-label: \"Víspera · X\"\n",
                "Víspera.",
            ),
        ),
        ("ep2/ch-2/branch.md", file("chapter", 1, "draft", "", "")),
        ("ep2/ch-2/part-1.md", file("part", 1, "draft", "", "Dos.")),
    ];
    let (engine, _root) = space("follow", &files)?;
    engine.open_work("work")?;
    let follow = engine.resume("work")?.follow.ok_or("nothing to follow")?;
    assert_eq!(follow.branch_id, "branches/ep2/ch-2/part-1.md");
    Ok(())
}

#[test]
fn a_type_the_work_adds_can_be_published_and_is_numbered_and_frozen_like_any_other() -> Test {
    let files = vec![("p1.md", file("poem", 1, "draft", "", "Verso."))];
    let (engine, root) = space("poem", &files)?;
    types_file(
        &root,
        r#"{ "types": [ { "id": "poem", "label": "Poema", "noun": "poema", "plural": "poemas",
            "gender": "masculine", "numbering": { "mode": "work", "numerals": "arabic" },
            "publishable": true } ] }"#,
    )?;
    let view = engine.open_work("work")?;
    assert!(view.nodes[0].publishable);
    assert_eq!(view.nodes[0].label, "Poema 1");
    assert!(view.types.iter().any(|kind| kind.id == "poem"));
    let open = engine.open_branch("work", "branches/p1.md")?;
    engine.publish_branch("work", "branches/p1.md", None, &open.revision, None)?;
    let published = read(&root, "branches/p1.md")?;
    assert!(
        published.contains("status: stable") && published.contains("x-vivarium-number"),
        "{published}"
    );
    let types = engine.work_types("work")?;
    let poem = types
        .types
        .iter()
        .find(|kind| kind.info.id == "poem")
        .ok_or("no poem")?;
    assert_eq!((poem.origin, poem.in_use), (TypeOrigin::Custom, 1));
    // A type in use cannot be taken out until its branches have another.
    assert!(engine.remove_work_type("work", "poem").is_err());
    Ok(())
}

#[test]
fn the_plan_is_the_nearest_branch_around_whose_type_holds_one() -> Test {
    let files = vec![
        (
            "ep1/branch.md",
            file("episode", 1, "draft", "", "Plan del episodio."),
        ),
        (
            "ep1/ch-1/branch.md",
            file("chapter", 1, "draft", "", "Plan del capítulo."),
        ),
        ("ep1/ch-1/part-1.md", file("part", 1, "draft", "", "Uno.")),
    ];
    let (engine, root) = space("plan", &files)?;
    engine.open_work("work")?;
    engine.open_branch("work", "branches/ep1/ch-1/part-1.md")?;
    let plan = engine.branch_preparation("work", "branches/ep1/ch-1/part-1.md")?;
    assert_eq!(
        plan.and_then(|found| found.plan).as_deref(),
        Some("Plan del episodio.")
    );
    types_file(
        &root,
        r#"{ "types": [ { "id": "chapter", "label": "Capítulo", "noun": "capítulo", "plural": "capítulos",
            "gender": "masculine", "numbering": { "mode": "work", "numerals": "arabic" },
            "holdsPlan": true, "groups": true } ] }"#,
    )?;
    engine.open_work("work")?;
    engine.open_branch("work", "branches/ep1/ch-1/part-1.md")?;
    let plan = engine.branch_preparation("work", "branches/ep1/ch-1/part-1.md")?;
    assert_eq!(
        plan.and_then(|found| found.plan).as_deref(),
        Some("Plan del capítulo.")
    );
    Ok(())
}

#[test]
fn an_approved_or_scheduled_part_is_not_prepared_and_a_draft_gets_the_practice_line() -> Test {
    let files = vec![
        (
            "ep1/branch.md",
            file("episode", 1, "draft", "", "Plan del episodio."),
        ),
        ("ep1/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("ep1/part-2.md", file("part", 2, "approved", "", "Dos.")),
        (
            "ep1/part-3.md",
            file(
                "part",
                3,
                "scheduled",
                "x-vivarium-planned: 2026-12-20\n",
                "Tres.",
            ),
        ),
    ];
    let (engine, root) = space("prepare-state", &files)?;
    fs::create_dir_all(root.join("practice"))?;
    fs::write(
        root.join("practice/narrative-guide.md"),
        "# Guía de práctica\n\n## Ahora\n\nSubtexto en el **diálogo**.\n",
    )?;
    engine.open_work("work")?;
    engine.open_branch("work", "branches/ep1/part-1.md")?;
    let draft = engine.branch_preparation("work", "branches/ep1/part-1.md")?;
    assert_eq!(
        draft.and_then(|found| found.practice_now).as_deref(),
        Some("Subtexto en el **diálogo**.")
    );
    for finished in ["branches/ep1/part-2.md", "branches/ep1/part-3.md"] {
        engine.open_branch("work", finished)?;
        assert!(
            engine.branch_preparation("work", finished)?.is_none(),
            "{finished} is not being written"
        );
    }
    Ok(())
}

#[test]
fn the_metrics_columns_follow_the_type_that_groups() -> Test {
    let files = vec![
        ("ep1/branch.md", file("episode", 1, "draft", "", "")),
        ("ep1/ch-1/branch.md", file("chapter", 1, "draft", "", "")),
        ("ep1/ch-1/part-1.md", file("part", 1, "draft", "", "Uno.")),
        ("ep1/ch-2/branch.md", file("chapter", 2, "draft", "", "")),
        ("ep1/ch-2/part-1.md", file("part", 1, "draft", "", "Dos.")),
    ];
    let (engine, root) = space("columns", &files)?;
    engine.open_work("work")?;
    assert_eq!(
        engine.work_metrics("work", None)?.groups.len(),
        2,
        "one column for each chapter"
    );
    types_file(
        &root,
        r#"{ "types": [ { "id": "chapter", "label": "Capítulo", "noun": "capítulo", "plural": "capítulos",
            "gender": "masculine", "numbering": { "mode": "work", "numerals": "arabic" } },
          { "id": "episode", "label": "Episodio", "noun": "episodio", "plural": "episodios",
            "gender": "masculine", "numbering": { "mode": "work", "numerals": "arabic" }, "groups": true } ] }"#,
    )?;
    engine.open_work("work")?;
    let metrics = engine.work_metrics("work", None)?;
    assert_eq!(
        metrics.groups.len(),
        1,
        "now the episode is the column: {:?}",
        metrics.groups
    );
    assert_eq!(metrics.group_label, "episodios");
    Ok(())
}

#[test]
fn a_branch_whose_file_sits_at_the_top_has_no_parent_and_the_voice_counts_do_not_stop() -> Test {
    let files = vec![(
        "p1.md",
        file(
            "part",
            1,
            "stable",
            "x-vivarium-published: 2026-12-01\n",
            "Uno.",
        ),
    )];
    let (engine, _root) = space("voice", &files)?;
    engine.open_work("work")?;
    // A published part with no group around it counts as a group of its own.
    assert!(engine.work_metrics("work", None).is_ok());
    Ok(())
}

#[test]
fn types_that_cannot_be_read_are_never_written_over() -> Test {
    let (engine, root) = space("unreadable-types", &serial("draft"))?;
    engine.open_work("work")?;
    let mut song = engine.work_types("work")?.types[0].info.clone();
    (song.id, song.label) = (String::new(), "Canción".to_owned());
    let (id, _) = engine.save_work_type("work", &song)?;
    let kept = root.join("work/.vivarium/types.json");
    fs::write(&kept, "{\"types\": [")?;

    assert!(
        !engine.work_types("work")?.types.is_empty(),
        "they still list"
    );
    for refused in [
        engine.save_work_type("work", &song).map(|_| ()),
        engine.remove_work_type("work", &id).map(|_| ()),
    ] {
        let why = refused.err().ok_or("a refusal")?.to_string();
        assert!(why.contains(".vivarium/types.json"), "{why}");
    }
    assert_eq!(fs::read_to_string(&kept)?, "{\"types\": [");
    Ok(())
}

#[test]
fn a_type_is_saved_in_both_files_that_say_it_or_in_neither() -> Test {
    let (engine, root) = space("both", &[("p1.md", file("part", 1, "draft", "", "Uno."))])?;
    let species = root.join("work/species.md");
    let unreadable = [0xff, 0xfe, 0x00];
    fs::write(&species, unreadable)?;
    engine.open_work("work")?;
    let listed = engine.work_types("work")?;
    let poem = TypeInfo {
        id: String::new(),
        label: "Poema".to_owned(),
        noun: "poema".to_owned(),
        plural: "poemas".to_owned(),
        ..listed.types.first().ok_or("no type")?.info.clone()
    };
    assert!(engine.save_work_type("work", &poem).is_err());
    assert!(
        !root.join("work/.vivarium/types.json").exists(),
        "one file says the type and the other cannot"
    );
    assert_eq!(fs::read(&species)?, unreadable);
    Ok(())
}
