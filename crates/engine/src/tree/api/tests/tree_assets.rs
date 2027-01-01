//! A branch keeps its pictures beside it in `<stem>.assets/`, and they go where it goes: every kind of move carries the folder and keeps the
//! path of its header image true, deleting leaves it where it is, and what is brought back from «Borrados» finds it again.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::tree::payload::BranchMove;

type Test = Result<(), Box<dyn Error>>;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture";

fn part(level: &str, order: u32, extra: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: draft\nx-vivarium-order: {order}\n{extra}---\n\n{text}\n"
    )
}

fn git(root: &Path, args: &[&str]) -> Test {
    let out = Command::new("git")
        .args(["-c", "user.name=A", "-c", "user.email=a@example.invalid"])
        .args(args)
        .current_dir(root)
        .output()?;
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

/// An episode with a chapter holding two parts and a part of its own, a second chapter, and header images on part 2 of the chapter, on
/// the chapter and on the part of the episode, each with a picture and a nested one beside it.
fn write_work(root: &Path) -> Test {
    fs::create_dir_all(root.join("work"))?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\n---\n",
    )?;
    let cover = |stem: &str| {
        format!("x-vivarium-cover: \"{stem}.assets/c.png\"\nx-vivarium-cover-alt: \"El faro\"\n")
    };
    let files = [
        ("ep1/branch.md", part("episode", 1, "", "Plan.")),
        (
            "ep1/ch-1/branch.md",
            part("chapter", 1, &cover("branch"), ""),
        ),
        ("ep1/ch-1/part-1.md", part("part", 1, "", "Uno.")),
        (
            "ep1/ch-1/part-2.md",
            part("part", 2, &cover("part-2"), "Dos."),
        ),
        ("ep1/ch-2/branch.md", part("chapter", 2, "", "")),
        ("ep1/part-3.md", part("part", 3, &cover("part-3"), "Tres.")),
    ];
    for (path, source) in files {
        let target = root.join("work/branches").join(path);
        fs::create_dir_all(target.parent().ok_or("no folder")?)?;
        fs::write(&target, &source)?;
        if source.contains("x-vivarium-cover:") {
            pictures(&target)?;
        }
    }
    Ok(())
}

/// The folder of pictures beside a file: a picture and a nested one.
fn pictures(file: &Path) -> Test {
    let stem = file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or("no name")?;
    let folder = file
        .parent()
        .ok_or("no folder")?
        .join(format!("{stem}.assets"));
    fs::create_dir_all(folder.join("more"))?;
    fs::write(folder.join("c.png"), PNG)?;
    fs::write(folder.join("more/d.png"), b"deeper")?;
    Ok(())
}

fn space(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("assets-{name}"))?;
    write_work(&root)?;
    git(&root, &["init", "-q", "-b", "main"])?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "Prepared"])?;
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-18T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    engine.open_work("work")?;
    Ok((engine, root))
}

fn walk(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(read) = fs::read_dir(dir) {
        for entry in read.flatten() {
            out.push(entry.path().display().to_string());
            out.extend(walk(&entry.path()));
        }
    }
    out
}

/// A header image as the editor holds it: its path and its words.
type Cover = Option<(String, Option<String>)>;

fn cover_of(engine: &Engine, id: &str) -> Result<Cover, Box<dyn Error>> {
    Ok(engine
        .open_branch("work", id)?
        .cover
        .map(|cover| (cover.path, cover.alt)))
}

/// The picture a part's header image names still stands where the part's file says, and the nested one beside it.
fn shows(root: &Path, id: &str, folder: &str) -> Test {
    let work = root.join("work");
    let beside = work.join(id).parent().ok_or("no folder")?.join(folder);
    assert_eq!(
        fs::read(beside.join("c.png"))?,
        PNG,
        "{id} shows its picture in {folder}"
    );
    assert_eq!(fs::read(beside.join("more/d.png"))?, b"deeper");
    Ok(())
}

#[test]
fn a_part_moved_to_another_folder_takes_its_pictures_and_leaves_nothing_behind() -> Test {
    let (engine, root) = space("leaf")?;
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/part-2.md",
        &BranchMove::Into {
            target: "branches/ep1/ch-2/branch.md".into(),
        },
    )?;
    assert_eq!(moved.id, "branches/ep1/ch-2/part-2.md");
    shows(&root, &moved.id, "part-2.assets")?;
    assert_eq!(
        cover_of(&engine, &moved.id)?,
        Some(("part-2.assets/c.png".into(), Some("El faro".into())))
    );
    let left = walk(&root.join("work/branches/ep1/ch-1/part-2.assets"));
    assert!(left.is_empty(), "left behind: {left:?}");
    Ok(())
}

#[test]
fn a_part_that_must_take_another_name_takes_its_pictures_under_the_new_one() -> Test {
    let (engine, root) = space("collision")?;
    fs::write(
        root.join("work/branches/ep1/ch-2/part-2.md"),
        part("part", 1, "", "Otra."),
    )?;
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/part-2.md",
        &BranchMove::Into {
            target: "branches/ep1/ch-2/branch.md".into(),
        },
    )?;
    assert_eq!(moved.id, "branches/ep1/ch-2/part-2-1.md");
    shows(&root, &moved.id, "part-2-1.assets")?;
    assert_eq!(
        cover_of(&engine, &moved.id)?,
        Some(("part-2-1.assets/c.png".into(), Some("El faro".into()))),
        "its header image names the new folder"
    );
    assert!(!root.join("work/branches/ep1/ch-1/part-2.assets").exists());
    Ok(())
}

#[test]
fn a_chapter_moved_with_its_folder_keeps_its_pictures_in_it() -> Test {
    let (engine, root) = space("chapter")?;
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/branch.md",
        &BranchMove::Into {
            target: "branches/ep1/ch-2/branch.md".into(),
        },
    )?;
    shows(&root, &moved.id, "branch.assets")?;
    assert_eq!(
        cover_of(&engine, &moved.id)?.map(|c| c.0),
        Some("branch.assets/c.png".into())
    );
    assert!(!root.join("work/branches/ep1/ch-1/branch.assets").exists());
    Ok(())
}

#[test]
fn a_part_that_becomes_a_folder_takes_its_pictures_into_it_and_the_header_names_the_new_folder()
-> Test {
    let (engine, root) = space("folder")?;
    // Part 2 goes into the part of the episode, which is made a folder first: its text moves to its own `branch.md`.
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/part-2.md",
        &BranchMove::Into {
            target: "branches/ep1/part-3.md".into(),
        },
    )?;
    assert_eq!(moved.id, "branches/ep1/part-3/part-2.md");
    shows(&root, &moved.id, "part-2.assets")?;
    shows(&root, "branches/ep1/part-3/branch.md", "branch.assets")?;
    assert_eq!(
        cover_of(&engine, "branches/ep1/part-3/branch.md")?,
        Some(("branch.assets/c.png".into(), Some("El faro".into())))
    );
    assert!(
        !root.join("work/branches/ep1/part-3.assets").exists(),
        "nothing is left behind"
    );
    Ok(())
}

#[test]
fn reordering_naming_archiving_and_restoring_leave_the_pictures_where_they_are() -> Test {
    let (engine, root) = space("same-place")?;
    let id = "branches/ep1/ch-1/part-2.md";
    engine.move_branch("work", id, &BranchMove::Up)?;
    engine.rename_branch("work", id, Some("El faro"))?;
    engine.archive_branch("work", id)?;
    shows(&root, id, "part-2.assets")?;
    engine.restore_branch("work", id)?;
    shows(&root, id, "part-2.assets")?;
    assert_eq!(
        cover_of(&engine, id)?.map(|c| c.0),
        Some("part-2.assets/c.png".into())
    );
    Ok(())
}

/// What 0.4.0 left when a chapter moved: the text set aside stays where the chapter was, which is
/// now at `ch-2`, where another part already has its name.
fn left_behind(engine: &Engine, root: &Path, id: &str, other: &str) -> Test {
    let work = root.join("work");
    let linked = fs::read_to_string(work.join(id))?
        .replace("\nDos.\n", "\nDos.\n\n![Faro](part-2.assets/c.png)\n");
    fs::write(work.join(id), linked)?;
    engine.archive_branch("work", id)?;
    fs::remove_file(work.join("branches/ep1/ch-1/branch.md"))?;
    fs::remove_file(work.join("branches/ep1/ch-1/part-1.md"))?;
    fs::write(
        work.join(".vivarium/branch-locations.json"),
        "{\"branches/ep1/ch-1/branch.md\":\"branches/ep1/ch-2/branch.md\"}\n",
    )?;
    fs::write(work.join(other), part("part", 1, "", "Otra."))?;
    pictures(&work.join(other))?;
    Ok(())
}

#[test]
fn a_part_that_comes_back_to_a_place_where_its_name_is_taken_finds_its_pictures() -> Test {
    let (engine, root) = space("left-behind")?;
    let id = "branches/ep1/ch-1/part-2.md";
    let other = "branches/ep1/ch-2/part-2.md";
    left_behind(&engine, &root, id, other)?;

    engine.restore_branch("work", id)?;

    let back = "branches/ep1/ch-2/part-2-1.md";
    shows(&root, back, "part-2-1.assets")?;
    shows(&root, other, "part-2.assets")?;
    assert_eq!(
        cover_of(&engine, back)?.map(|c| c.0),
        Some("part-2-1.assets/c.png".into()),
        "its header image names the new folder"
    );
    let text = fs::read_to_string(root.join("work").join(back))?;
    assert!(text.contains("](part-2-1.assets/c.png)"), "{text}");
    Ok(())
}

#[test]
fn deleting_a_part_leaves_its_pictures_and_what_is_brought_back_finds_them() -> Test {
    let (engine, root) = space("delete")?;
    let id = "branches/ep1/ch-1/part-2.md";
    engine.delete_branch("work", id)?;
    assert!(!root.join("work").join(id).exists());
    shows(&root, id, "part-2.assets")?;
    engine.restore_deleted("work", id)?;
    shows(&root, id, "part-2.assets")?;
    assert_eq!(
        cover_of(&engine, id)?,
        Some(("part-2.assets/c.png".into(), Some("El faro".into())))
    );
    Ok(())
}

#[test]
fn deleting_a_chapter_leaves_the_pictures_it_kept_beside_its_file() -> Test {
    let (engine, root) = space("delete-chapter")?;
    engine.delete_branch("work", "branches/ep1/ch-1/branch.md")?;
    assert!(!root.join("work/branches/ep1/ch-1/branch.md").exists());
    assert_eq!(
        fs::read(root.join("work/branches/ep1/ch-1/branch.assets/c.png"))?,
        PNG
    );
    engine.restore_deleted("work", "branches/ep1/ch-1/branch.md")?;
    assert_eq!(
        cover_of(&engine, "branches/ep1/ch-1/branch.md")?.map(|c| c.0),
        Some("branch.assets/c.png".into())
    );
    Ok(())
}

#[test]
fn a_part_is_not_given_a_name_under_which_a_folder_of_pictures_was_left() -> Test {
    let (engine, root) = space("left-behind")?;
    // A part taken away outside the app, or by an earlier version, leaves its pictures and no note that the name was taken.
    pictures(&root.join("work/branches/ep1/ch-2/part-2.md"))?;
    let moved = engine.move_branch(
        "work",
        "branches/ep1/ch-1/part-2.md",
        &BranchMove::Into {
            target: "branches/ep1/ch-2/branch.md".into(),
        },
    )?;
    assert_eq!(moved.id, "branches/ep1/ch-2/part-2-1.md");
    shows(&root, &moved.id, "part-2-1.assets")?;
    shows(&root, "branches/ep1/ch-2/part-2.md", "part-2.assets")?;
    Ok(())
}
