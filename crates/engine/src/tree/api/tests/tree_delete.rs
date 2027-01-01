//! Deleting a branch with everything it holds, and a root, driven through the engine on a space that
//! keeps versions: the files go, the tree and the index follow, and the history keeps what went.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::base::reads;
use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::store;
use crate::tree::payload::{BranchNode, DeletedKind};

type Test = Result<(), Box<dyn Error>>;

fn file(level: &str, order: u32, status: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n---\n\n{text}\n"
    )
}

fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
        ])
        .args(args)
        .current_dir(root)
        .output()?;
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

const NORA: &str = "roots/characters/nora.md";
const NORA_TEXT: &str = "---\ntype: Character\ntitle: Nora\nstatus: draft\nx-vivarium-alias: []\n---\n\nNora cerró el cuaderno.\n";

/// The files of a work: an episode, a chapter with two parts, a part of its own and a root.
fn write_work(root: &Path, solo: &str) -> Test {
    fs::create_dir_all(root.join("work/roots/characters"))?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\n---\n",
    )?;
    fs::write(root.join("work").join(NORA), NORA_TEXT)?;
    let files = [
        ("ep1/branch.md", file("episode", 1, "draft", "Plan.")),
        ("ep1/ch-1/branch.md", file("chapter", 1, "draft", "")),
        ("ep1/ch-1/part-1.md", file("part", 1, "draft", "Uno.")),
        ("ep1/ch-1/part-2.md", file("part", 2, "draft", "Dos.")),
        ("ep1/part-3.md", file("part", 3, solo, "Tres.")),
    ];
    for (path, source) in files {
        let target = root.join("work/branches").join(path);
        fs::create_dir_all(target.parent().ok_or("no folder")?)?;
        fs::write(target, source)?;
    }
    Ok(())
}

/// A space with one work, kept in git when `versions` says so, and the engine open on it.
fn space(name: &str, versions: bool, solo: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("delete-{name}"))?;
    write_work(&root, solo)?;
    if versions {
        git(&root, &["init", "-q", "-b", "main"])?;
        git(&root, &["add", "-A"])?;
        git(&root, &["commit", "-q", "-m", "Prepared"])?;
    }
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-13T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    engine.open_work("work")?;
    Ok((engine, root))
}

fn labels(nodes: &[BranchNode]) -> Vec<&str> {
    nodes.iter().map(|node| node.label.as_str()).collect()
}

#[test]
fn deleting_a_part_removes_its_file_renumbers_the_rest_and_the_history_keeps_it() -> Test {
    let (engine, root) = space("part", true, "draft")?;
    let edit = engine.delete_branch("work", "branches/ep1/ch-1/part-1.md")?;
    assert!(!root.join("work/branches/ep1/ch-1/part-1.md").exists());
    assert!(root.join("work/branches/ep1/ch-1/part-2.md").exists());
    assert_eq!(
        labels(&edit.nodes),
        ["Episodio 1", "Capítulo 1", "Parte (I)", "Parte (I)"]
    );
    // The deletion is the newest version, and the version before it still holds the text.
    let deleted = git(
        &root,
        &["log", "--diff-filter=D", "--name-only", "--format=", "-1"],
    )?;
    assert!(
        deleted.contains("work/branches/ep1/ch-1/part-1.md"),
        "{deleted}"
    );
    let kept = git(&root, &["show", "HEAD~1:work/branches/ep1/ch-1/part-1.md"])?;
    assert!(kept.contains("Uno."), "{kept}");
    assert_eq!(git(&root, &["status", "--porcelain"])?, "");
    Ok(())
}

#[test]
fn deleting_a_chapter_takes_its_whole_folder_and_nothing_else() -> Test {
    let (engine, root) = space("chapter", true, "draft")?;
    let edit = engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;
    assert!(!root.join("work/branches/ep1/ch-1").exists());
    assert!(root.join("work/branches/ep1/part-3.md").exists());
    assert!(root.join("work/branches/ep1/branch.md").exists());
    assert_eq!(labels(&edit.nodes), ["Episodio 1", "Parte (I)"]);
    let deleted = git(
        &root,
        &["log", "--diff-filter=D", "--name-only", "--format=", "-1"],
    )?;
    for gone in ["branch.md", "part-1.md", "part-2.md"] {
        assert!(
            deleted.contains(&format!("work/branches/ep1/ch-1/{gone}")),
            "{deleted}"
        );
    }
    assert_eq!(
        engine.open_work("work")?.nodes.len(),
        2,
        "the index and the tree agree"
    );
    Ok(())
}

#[test]
fn a_published_part_and_what_holds_one_are_not_deleted() -> Test {
    let (engine, root) = space("published", true, "stable")?;
    assert!(
        engine
            .delete_branch("work", "branches/ep1/part-3.md")
            .is_err()
    );
    assert!(
        engine
            .delete_branch("work", "branches/ep1/branch.md")
            .is_err()
    );
    assert!(root.join("work/branches/ep1/part-3.md").exists());
    assert_eq!(git(&root, &["status", "--porcelain"])?, "");
    Ok(())
}

#[test]
fn nothing_is_deleted_where_no_version_would_keep_it() -> Test {
    let (engine, root) = space("no-versions", false, "draft")?;
    assert!(
        engine
            .delete_branch("work", "branches/ep1/ch-1/part-1.md")
            .is_err()
    );
    assert!(root.join("work/branches/ep1/ch-1/part-1.md").exists());
    Ok(())
}

#[test]
fn an_id_that_is_no_branch_of_the_work_is_refused() -> Test {
    let (engine, root) = space("outside", true, "draft")?;
    fs::write(root.join("outside.md"), "fuera\n")?;
    for id in [
        "../outside.md",
        "/etc/hosts",
        "branches/../index.md",
        "index.md",
        "branches/ep1",
    ] {
        assert!(engine.delete_branch("work", id).is_err(), "{id}");
    }
    assert!(root.join("outside.md").exists() && root.join("work/index.md").exists());
    Ok(())
}

#[test]
fn a_text_changed_outside_while_it_was_open_is_not_deleted() -> Test {
    let (engine, root) = space("conflict", true, "draft")?;
    engine.open_branch("work", "branches/ep1/ch-1/part-1.md")?;
    fs::write(
        root.join("work/branches/ep1/ch-1/part-1.md"),
        file("part", 1, "draft", "Otro programa."),
    )?;
    assert!(
        engine
            .delete_branch("work", "branches/ep1/ch-1/part-1.md")
            .is_err()
    );
    assert!(root.join("work/branches/ep1/ch-1/part-1.md").exists());
    Ok(())
}

#[test]
fn deleting_a_root_removes_its_file_and_the_history_keeps_it() -> Test {
    let (engine, root) = space("root", true, "draft")?;
    let base = store::hash(NORA_TEXT.as_bytes());
    assert!(engine.delete_root("work", NORA, "stale").is_err());
    assert!(root.join("work").join(NORA).exists());
    engine.delete_root("work", NORA, &base)?;
    assert!(!root.join("work").join(NORA).exists());
    let deleted = git(
        &root,
        &["log", "--diff-filter=D", "--name-only", "--format=", "-1"],
    )?;
    assert!(deleted.contains(&format!("work/{NORA}")), "{deleted}");
    assert!(git(&root, &["show", &format!("HEAD~1:work/{NORA}")])?.contains("Nora cerró"));
    assert!(engine.list_roots("work")?.roots.is_empty());
    let left: Vec<_> = fs::read_dir(root.join("work/roots/characters"))?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<_, _>>()?;
    assert!(left.is_empty(), "nothing is left in the folder: {left:?}");
    Ok(())
}

#[test]
fn only_a_root_of_the_work_is_deleted() -> Test {
    let (engine, root) = space("root-outside", true, "draft")?;
    let base = store::hash(b"---\ntype: Branch\n---\n");
    for id in [
        "index.md",
        "branches/ep1/branch.md",
        "roots/../index.md",
        "/etc/hosts",
        "roots",
    ] {
        assert!(engine.delete_root("work", id, &base).is_err(), "{id}");
    }
    assert!(root.join("work/index.md").exists());
    Ok(())
}

#[test]
fn a_deleted_part_and_root_are_listed_and_come_back_to_their_paths() -> Test {
    let (engine, root) = space("bring-back", true, "draft")?;
    let part = "branches/ep1/ch-1/part-1.md";
    engine.delete_branch("work", part)?;
    let base = store::hash(NORA_TEXT.as_bytes());
    engine.delete_root("work", NORA, &base)?;

    let listed = engine.deleted_files("work")?;
    let ids: Vec<_> = listed.iter().map(|file| file.id.as_str()).collect();
    assert_eq!(ids, [NORA, part]);
    assert_eq!(listed[0].name, "Nora");
    assert_eq!(listed[0].kind, DeletedKind::Root);
    assert_eq!(listed[1].kind, DeletedKind::Branch);
    // A part is named with the chapter it sat in.
    assert!(
        listed[1].name.starts_with("Capítulo 1 › "),
        "{}",
        listed[1].name
    );

    engine.restore_deleted("work", part)?;
    engine.restore_deleted("work", NORA)?;
    assert_eq!(
        fs::read_to_string(root.join("work").join(part))?,
        file("part", 1, "draft", "Uno.")
    );
    assert_eq!(fs::read_to_string(root.join("work").join(NORA))?, NORA_TEXT);
    assert!(engine.deleted_files("work")?.is_empty());
    Ok(())
}

/// Adds these branches to the work of a space and keeps them in a version.
fn also(root: &Path, files: &[(&str, String)]) -> Test {
    for (path, source) in files {
        let target = root.join("work/branches").join(path);
        fs::create_dir_all(target.parent().ok_or("no folder")?)?;
        fs::write(target, source)?;
    }
    git(root, &["add", "-A"])?;
    git(root, &["commit", "-qm", "More branches"])?;
    Ok(())
}

/// The name each deleted file is listed with, by its id.
fn listed_names(engine: &Engine) -> Result<BTreeMap<String, String>, EngineError> {
    let listed = engine.deleted_files("work")?;
    Ok(listed
        .into_iter()
        .map(|file| (file.id, file.name))
        .collect())
}

fn names_of(expected: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = expected.iter();
    owned
        .map(|(id, name)| (format!("branches/{id}"), (*name).to_owned()))
        .collect()
}

#[test]
fn a_deleted_branch_with_no_name_is_listed_as_the_tree_would_call_it() -> Test {
    let (engine, root) = space("unnamed", true, "draft")?;
    also(
        &root,
        &[
            ("ep2/branch.md", file("episode", 2, "draft", "Plan.")),
            ("ep2/ch-2/branch.md", file("chapter", 1, "draft", "")),
            ("loose/branch.md", "---\ntype: Branch\n---\n".to_owned()),
        ],
    )?;
    for id in [
        "ep1/ch-1/part-2.md",
        "ep1/part-3.md",
        "ep2/ch-2/branch.md",
        "loose/branch.md",
    ] {
        engine.delete_branch("work", &format!("branches/{id}"))?;
    }
    // A chapter is counted across the whole work, a part among those beside it, and a branch of no type keeps the name of its
    // file, or of its folder: never «branch».
    assert_eq!(
        listed_names(&engine)?,
        names_of(&[
            ("ep1/ch-1/part-2.md", "Capítulo 1 › Parte (II)"),
            ("ep1/part-3.md", "Episodio 1 › Parte (I)"),
            ("ep2/ch-2/branch.md", "Capítulo 2"),
            ("loose/branch.md", "loose"),
        ])
    );
    Ok(())
}

#[test]
fn what_a_deleted_chapter_held_is_given_no_number_it_has_no_place_for() -> Test {
    let (engine, _root) = space("orphaned", true, "draft")?;
    engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;
    assert_eq!(
        listed_names(&engine)?,
        names_of(&[
            ("ep1/ch-1/branch.md", "Capítulo 1"),
            ("ep1/ch-1/part-1.md", "Parte"),
            ("ep1/ch-1/part-2.md", "Parte"),
        ])
    );
    Ok(())
}

#[test]
fn a_deleted_chapter_comes_back_with_everything_it_held() -> Test {
    let (engine, root) = space("chapter-back", true, "draft")?;
    let held = ["branch.md", "part-1.md", "part-2.md", "notes.md"];
    let chapter = root.join("work/branches/ep1/ch-1");
    fs::write(chapter.join("notes.md"), "Ojo con el faro.\n")?;
    let texts = || held.map(|name| fs::read_to_string(chapter.join(name)).unwrap_or_default());
    let before = texts();
    engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;

    let edit = engine.restore_deleted("work", "branches/ep1/ch-1/branch.md")?;

    assert_eq!(texts(), before);
    assert_eq!(edit.nodes.len(), 5);
    assert!(engine.deleted_files("work")?.is_empty());
    Ok(())
}

#[test]
fn the_deleted_files_are_asked_of_git_all_at_once() -> Test {
    let (engine, _root) = space("at-once", true, "draft")?;
    engine.delete_branch("work", "branches/ep1/ch-1/part-1.md")?;
    engine.delete_branch("work", "branches/ep1/ch-1/part-2.md")?;

    let (listed, cost) = reads::of(|| engine.deleted_files("work"));

    assert_eq!(listed?.len(), 2);
    // What the newest version holds, what the versions removed, and the texts: however many were deleted.
    assert_eq!(cost.processes, 3);
    Ok(())
}

#[test]
fn a_deleted_file_is_not_brought_back_over_something_that_took_its_path() -> Test {
    let (engine, root) = space("taken", true, "draft")?;
    let part = "branches/ep1/ch-1/part-1.md";
    engine.delete_branch("work", part)?;
    fs::write(root.join("work").join(part), "Something new.\n")?;

    assert!(matches!(
        engine.restore_deleted("work", part),
        Err(EngineError::FolderTaken)
    ));
    assert_eq!(
        fs::read_to_string(root.join("work").join(part))?,
        "Something new.\n"
    );
    // A file that was never deleted, a path that leaves the work and a hidden one are not on the list.
    for id in [
        "branches/ep1/ch-1/part-2.md",
        "../vivarium.yml",
        "/etc/hosts",
        ".vivarium/x.md",
        "",
    ] {
        assert!(engine.restore_deleted("work", id).is_err(), "{id}");
    }
    Ok(())
}

#[test]
fn a_moved_part_is_not_listed_as_deleted() -> Test {
    let (engine, root) = space("moved", true, "draft")?;
    fs::rename(
        root.join("work/branches/ep1/part-3.md"),
        root.join("work/branches/ep1/ch-1/part-3.md"),
    )?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Moved"])?;
    assert!(engine.deleted_files("work")?.is_empty());
    Ok(())
}

/// Ten lines of prose, `kept` of them the same in every version of a part.
fn long_body(kept: usize, tag: &str) -> String {
    (0..10)
        .map(|line| {
            if line < kept {
                format!("Una frase de la parte que se queda tal cual, la {line}, con su tono.")
            } else {
                format!("Otra frase {tag} que se reescribe del todo, la {line}, sin parecido.")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_part_moved_and_heavily_edited_in_one_version_is_not_listed_as_deleted() -> Test {
    let (engine, root) = space("moved-edited", true, "draft")?;
    let old = root.join("work/branches/ep1/part-3.md");
    fs::write(&old, file("part", 3, "draft", &long_body(10, "uno")))?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Long part"])?;
    fs::remove_file(&old)?;
    fs::write(
        root.join("work/branches/ep1/ch-1/part-3.md"),
        file("part", 3, "draft", &long_body(4, "dos")),
    )?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Moved and rewritten"])?;
    assert!(engine.deleted_files("work")?.is_empty());
    Ok(())
}

#[test]
fn a_part_deleted_in_a_version_that_adds_an_unrelated_one_is_still_listed() -> Test {
    let (engine, root) = space("deleted-beside-new", true, "draft")?;
    let old = root.join("work/branches/ep1/part-3.md");
    fs::write(&old, file("part", 3, "draft", &long_body(10, "uno")))?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Long part"])?;
    fs::remove_file(&old)?;
    fs::write(
        root.join("work/branches/ep1/ch-1/part-9.md"),
        file("part", 9, "draft", &long_body(0, "nueva")),
    )?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "One out, one in"])?;
    assert_eq!(engine.deleted_files("work")?.len(), 1);
    Ok(())
}

#[test]
fn a_part_deleted_beside_a_similar_new_part_with_another_name_is_still_listed() -> Test {
    let (engine, root) = space("deleted-beside-similar", true, "draft")?;
    let old = root.join("work/branches/ep1/part-3.md");
    fs::write(&old, file("part", 3, "draft", &long_body(10, "uno")))?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Long part"])?;
    fs::remove_file(&old)?;
    // The new part keeps 4 of 10 lines, which is enough for git to call it the old one moved, but it is
    // another file with another name: the old part was deleted.
    fs::write(
        root.join("work/branches/ep1/ch-1/part-9.md"),
        file("part", 9, "draft", &long_body(4, "otra")),
    )?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "One out, a similar one in"])?;
    assert_eq!(engine.deleted_files("work")?.len(), 1);
    Ok(())
}

#[test]
fn a_file_a_later_version_brought_back_is_no_longer_listed_as_deleted() -> Test {
    let (engine, root) = space("later-version", true, "draft")?;
    let part = "branches/ep1/ch-1/part-1.md";
    engine.delete_branch("work", part)?;
    engine.restore_deleted("work", part)?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Brought back"])?;

    assert!(engine.deleted_files("work")?.is_empty());
    assert!(engine.restore_deleted("work", part).is_err());
    Ok(())
}

const OLD_NOTE: &str = "notebook/knowledge/vieja.md";
const OLD_NOTE_TEXT: &str = "---\ntype: Knowledge\ntitle: Vieja\nx-vivarium-date: \"2026-12-01\"\nx-vivarium-who: Nora\nx-vivarium-until: episodio 6\n---\n\nNora no sabe nada.\n";

/// A space with the old note written and committed, and the note's id.
fn space_with_note(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let (engine, root) = space(name, true, "draft")?;
    let target = root.join("work").join(OLD_NOTE);
    fs::create_dir_all(target.parent().ok_or("no folder")?)?;
    fs::write(&target, OLD_NOTE_TEXT)?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "A note"])?;
    Ok((engine, root))
}

#[test]
fn an_old_note_says_who_and_until_when_from_its_file() -> Test {
    let (engine, _root) = space_with_note("note-fields")?;
    let notes = engine.knowledge_view("work")?;
    let note = notes.first().ok_or("the old note is listed")?;
    assert_eq!(note.who.as_deref(), Some("Nora"));
    assert_eq!(note.until.as_deref(), Some("episodio 6"));
    Ok(())
}

#[test]
fn an_old_note_is_taken_out_through_the_store_and_the_history_keeps_it() -> Test {
    let (engine, root) = space_with_note("note")?;
    let target = root.join("work").join(OLD_NOTE);
    let revision = engine.knowledge_view("work")?[0].revision.clone();
    assert!(
        engine
            .delete_notebook_entry("work", OLD_NOTE, "stale")
            .is_err()
    );
    assert!(target.exists(), "a note that changed is not deleted");
    engine.delete_notebook_entry("work", OLD_NOTE, &revision)?;
    assert!(!target.exists());
    let deleted = git(
        &root,
        &["log", "--diff-filter=D", "--name-only", "--format=", "-1"],
    )?;
    assert!(deleted.contains(&format!("work/{OLD_NOTE}")), "{deleted}");
    assert!(
        git(&root, &["show", &format!("HEAD~1:work/{OLD_NOTE}")])?.contains("Nora no sabe nada")
    );
    assert!(engine.knowledge_view("work")?.is_empty());
    Ok(())
}

#[test]
fn only_a_note_of_the_notebook_is_taken_out_that_way() -> Test {
    let (engine, root) = space("note-outside", true, "draft")?;
    let base = store::hash(NORA_TEXT.as_bytes());
    for id in [
        NORA,
        "index.md",
        "notebook/../index.md",
        "/etc/hosts",
        "notebook/knowledge",
        "notebook/other/x.md",
    ] {
        assert!(
            engine.delete_notebook_entry("work", id, &base).is_err(),
            "{id}"
        );
    }
    assert!(root.join("work/index.md").exists() && root.join("work").join(NORA).exists());
    Ok(())
}

#[test]
fn a_note_whose_who_and_until_are_only_in_its_text_still_gives_them() -> Test {
    let (engine, root) = space("note-text", true, "draft")?;
    let target = root.join("work").join(OLD_NOTE);
    fs::create_dir_all(target.parent().ok_or("no folder")?)?;
    fs::write(
        &target,
        "---\ntype: Knowledge\ntitle: Vieja\n---\n\nLo que sea.\n\n**Quién.** Aida. **Hasta.** episodio 6.\n",
    )?;
    let notes = engine.knowledge_view("work")?;
    let note = notes.first().ok_or("the old note is listed")?;
    assert_eq!(
        (note.who.as_deref(), note.until.as_deref()),
        (Some("Aida"), Some("episodio 6"))
    );
    assert!(
        fs::read_to_string(&target)?.ends_with("episodio 6.\n"),
        "her file is read, not rewritten"
    );
    Ok(())
}

/// What Finder leaves in any folder it opens, and whatever else she put there, is not the branch's: it stays, with the folder.
#[test]
fn a_stray_file_stays_and_never_stops_a_deletion() -> Test {
    let (engine, root) = space("stray", true, "draft")?;
    let folder = root.join("work/branches/ep1/ch-1");
    let hers = [".DS_Store", "boceto.png", "apuntes.txt"];
    for name in hers {
        fs::write(folder.join(name), "suyo\n")?;
    }

    let edit = engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;

    assert_eq!(labels(&edit.nodes), ["Episodio 1", "Parte (I)"]);
    for name in ["branch.md", "part-1.md", "part-2.md"] {
        assert!(!folder.join(name).exists(), "{name}");
    }
    for name in hers {
        assert_eq!(fs::read_to_string(folder.join(name))?, "suyo\n");
    }
    assert_eq!(engine.open_work("work")?.nodes.len(), 2);
    Ok(())
}

/// What the roots said of the branch is written with its deletion: a root that cannot be written leaves everything as it was, so
/// «no se ha tocado nada» is true.
#[cfg(unix)]
#[test]
fn a_root_that_cannot_be_written_leaves_the_branch_where_it_was() -> Test {
    use std::os::unix::fs::PermissionsExt as _;

    let (engine, root) = space("root-kept", true, "draft")?;
    let knows = "---\ntype: Character\ntitle: Nora\nx-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - { who: reader, value: knows, since: ../../branches/ep1/ch-1/part-1.md }\n---\n\nNora.\n";
    fs::write(root.join("work").join(NORA), knows)?;
    let folder = root.join("work/roots/characters");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555))?;

    let refused = engine.delete_branch("work", "branches/ep1/ch-1/branch.md");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755))?;

    assert!(refused.is_err());
    for name in ["branch.md", "part-1.md", "part-2.md"] {
        assert!(
            root.join("work/branches/ep1/ch-1").join(name).exists(),
            "{name}"
        );
    }
    assert_eq!(fs::read_to_string(root.join("work").join(NORA))?, knows);

    engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;

    assert!(!root.join("work/branches/ep1/ch-1").exists());
    assert_ne!(fs::read_to_string(root.join("work").join(NORA))?, knows);
    Ok(())
}
