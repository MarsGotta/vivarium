//! Deleting a branch with everything it holds, and a root, driven through the engine on a space that
//! keeps versions: the files go, the tree and the index follow, and the history keeps what went.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use super::Engine;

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
fn space(name: &str, versions: bool, solo: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("vivarium-delete-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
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

fn labels(nodes: &[crate::payload::BranchNode]) -> Vec<&str> {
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
    let base = crate::store::hash(NORA_TEXT.as_bytes());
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
    let base = crate::store::hash(b"---\ntype: Branch\n---\n");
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
    let base = crate::store::hash(NORA_TEXT.as_bytes());
    engine.delete_root("work", NORA, &base)?;

    let listed = engine.deleted_files("work")?;
    let ids: Vec<_> = listed.iter().map(|file| file.id.as_str()).collect();
    assert_eq!(ids, [NORA, part]);
    assert_eq!(listed[0].name, "Nora");
    assert_eq!(listed[0].kind, crate::payload::DeletedKind::Root);
    assert_eq!(listed[1].kind, crate::payload::DeletedKind::Branch);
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

#[test]
fn a_deleted_file_is_not_brought_back_over_something_that_took_its_path() -> Test {
    let (engine, root) = space("taken", true, "draft")?;
    let part = "branches/ep1/ch-1/part-1.md";
    engine.delete_branch("work", part)?;
    fs::write(root.join("work").join(part), "Something new.\n")?;

    assert!(matches!(
        engine.restore_deleted("work", part),
        Err(crate::error::EngineError::FolderTaken)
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
fn space_with_note(name: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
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
    let view = engine.knowledge_view("work")?;
    let note = view.notes.first().ok_or("the old note is listed")?;
    assert_eq!(note.who.as_deref(), Some("Nora"));
    assert_eq!(note.until.as_deref(), Some("episodio 6"));
    Ok(())
}

#[test]
fn an_old_note_is_taken_out_through_the_store_and_the_history_keeps_it() -> Test {
    let (engine, root) = space_with_note("note")?;
    let target = root.join("work").join(OLD_NOTE);
    let revision = engine.knowledge_view("work")?.notes[0].revision.clone();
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
    assert!(engine.knowledge_view("work")?.notes.is_empty());
    Ok(())
}

#[test]
fn only_a_note_of_the_notebook_is_taken_out_that_way() -> Test {
    let (engine, root) = space("note-outside", true, "draft")?;
    let base = crate::store::hash(NORA_TEXT.as_bytes());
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
        "---\ntype: Knowledge\ntitle: Vieja\n---\n\nLo que sea.\n\n**Quién.** Anya. **Hasta.** episodio 6.\n",
    )?;
    let view = engine.knowledge_view("work")?;
    let note = view.notes.first().ok_or("the old note is listed")?;
    assert_eq!(
        (note.who.as_deref(), note.until.as_deref()),
        (Some("Anya"), Some("episodio 6"))
    );
    assert!(
        fs::read_to_string(&target)?.ends_with("episodio 6.\n"),
        "her file is read, not rewritten"
    );
    Ok(())
}
