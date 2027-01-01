//! Naming, archiving and taking back a branch, driven through the engine on a space of three parts.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::store::payload::NamedOutcome;
use crate::team::tools::Now;
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree::payload::BranchNode;
use crate::writing::api::outside;
use crate::writing::open_part::editor_edits;
use crate::writing::payload::{BranchView, OutsideChange};

type Test = Result<(), Box<dyn Error>>;

fn part(order: u32, status: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte\nstatus: {status}\nx-vivarium-order: {order}\n---\n\nTexto {order}.\n"
    )
}

fn space(name: &str, statuses: [&str; 3]) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("tree-edit-{name}"))?;
    fs::create_dir_all(root.join("work/branches"))?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Obra\n---\n",
    )?;
    for (at, status) in statuses.iter().enumerate() {
        let order = u32::try_from(at + 1)?;
        fs::write(
            root.join(format!("work/branches/part-{order}.md")),
            part(order, status),
        )?;
    }
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-11T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    engine.open_work("work")?;
    Ok((engine, root))
}

fn read(root: &Path, file: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(root.join("work/branches").join(file))?)
}

fn labels(nodes: &[BranchNode]) -> Vec<String> {
    nodes.iter().map(|node| node.label.clone()).collect()
}

#[test]
fn archiving_a_draft_leaves_the_tree_keeps_the_file_and_the_next_ones_count_again() -> Test {
    let (engine, root) = space("archive", ["draft", "draft", "draft"])?;
    let edit = engine.archive_branch("work", "branches/part-2.md")?;
    assert_eq!(labels(&edit.nodes), ["Parte (I)", "Parte (II)"]);
    assert_eq!(edit.nodes[1].id, "branches/part-3.md");
    assert_eq!(edit.archived.len(), 1);
    assert_eq!(edit.archived[0].id, "branches/part-2.md");
    assert_eq!(edit.archived[0].archived_on.as_deref(), Some("2026-12-11"));
    let kept = read(&root, "part-2.md")?;
    assert!(
        kept.contains("status: deprecated") && kept.contains("x-vivarium-archived"),
        "{kept}"
    );
    assert!(
        kept.ends_with("\nTexto 2.\n"),
        "the prose is not touched: {kept}"
    );
    // Numbers come from where the branches stand: the file of the next one is not written again.
    assert!(read(&root, "part-3.md")?.contains("x-vivarium-order: 3"));
    assert_eq!(engine.open_work("work")?.archived.len(), 1);

    let back = engine.restore_branch("work", "branches/part-2.md")?;
    assert!(back.archived.is_empty());
    assert_eq!(
        labels(&back.nodes),
        ["Parte (I)", "Parte (II)", "Parte (III)"]
    );
    assert_eq!(back.nodes[2].id, "branches/part-2.md");
    let restored = read(&root, "part-2.md")?;
    assert!(
        restored.contains("status: draft") && !restored.contains("x-vivarium-archived"),
        "{restored}"
    );
    Ok(())
}

#[test]
fn a_published_part_cannot_be_archived_and_nothing_is_written() -> Test {
    let (engine, root) = space("published", ["stable", "draft", "draft"])?;
    let before = read(&root, "part-1.md")?;
    assert!(engine.archive_branch("work", "branches/part-1.md").is_err());
    assert_eq!(read(&root, "part-1.md")?, before);
    assert!(engine.open_work("work")?.archived.is_empty());
    Ok(())
}

#[test]
fn a_name_shows_beside_the_label_and_leaves_the_file_otherwise_as_it_was() -> Test {
    let (engine, root) = space("rename", ["draft", "draft", "draft"])?;
    let edit =
        engine.rename_branch("work", "branches/part-2.md", Some("  El   faro: de noche "))?;
    assert_eq!(edit.nodes[1].label, "II · El faro: de noche");
    assert_eq!(edit.nodes[1].title.as_deref(), Some("El faro: de noche"));
    assert_eq!(edit.nodes[1].name.as_deref(), Some("El faro: de noche"));
    let named = read(&root, "part-2.md")?;
    assert!(
        named.contains("title: Parte\n") && named.ends_with("\nTexto 2.\n"),
        "{named}"
    );
    let cleared = engine.rename_branch("work", "branches/part-2.md", Some("   "))?;
    assert_eq!(cleared.nodes[1].name, None);
    assert_eq!(read(&root, "part-2.md")?, part(2, "draft"));
    assert!(
        engine
            .rename_branch("work", "branches/part-2.md", Some(&"x".repeat(200)))
            .is_err()
    );
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Test {
    let out = std::process::Command::new("git")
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
    Ok(())
}

#[test]
fn a_named_version_is_listed_for_the_branch_even_when_its_text_did_not_change() -> Test {
    let (engine, root) = space("named", ["draft", "draft", "draft"])?;
    assert_eq!(
        engine.save_named_version("work", "branches/part-1.md", "Final")?,
        NamedOutcome::NotKept,
        "a space without a repository keeps no versions"
    );
    git(&root, &["init", "-q", "-b", "main"])?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "First"])?;
    let saved =
        engine.save_named_version("work", "branches/part-1.md", "  Final   del capítulo 5 ")?;
    assert_eq!(saved, NamedOutcome::Saved);
    let listed = engine.branch_versions("work", "branches/part-1.md")?;
    let named = listed.versions.first().ok_or("no version")?;
    assert_eq!(named.subject, "Versión con nombre: Final del capítulo 5");
    assert!(!named.automatic);
    let other = engine.branch_versions("work", "branches/part-2.md")?;
    assert!(
        other
            .versions
            .iter()
            .all(|version| !version.subject.starts_with("Versión con nombre"))
    );
    Ok(())
}

#[test]
fn a_name_already_used_or_empty_records_nothing() -> Test {
    let (engine, root) = space("named-twice", ["draft", "draft", "draft"])?;
    git(&root, &["init", "-q", "-b", "main"])?;
    git(&root, &["add", "-A"])?;
    git(&root, &["commit", "-q", "-m", "First"])?;
    let first = engine.save_named_version("work", "branches/part-1.md", "Final del capítulo 5")?;
    assert_eq!(first, NamedOutcome::Saved);
    let again = engine.save_named_version("work", "branches/part-1.md", "final DEL capítulo 5")?;
    assert_eq!(again, NamedOutcome::NameTaken);
    assert!(
        engine
            .save_named_version("work", "branches/part-1.md", "   ")
            .is_err()
    );
    Ok(())
}

/// The edit that replaces the first paragraph of a branch with the author's own words.
fn typed_edit(view: &BranchView) -> Result<Vec<BlockEdit>, Box<dyn Error>> {
    let Block::Paragraph { id, .. } = view.blocks.first().ok_or("no block")? else {
        return Err("not a paragraph".into());
    };
    let run = Run {
        text: "Lo que yo escribí.".to_owned(),
        bold: false,
        italic: false,
        ..Default::default()
    };
    Ok(vec![BlockEdit::Paragraph {
        id: Some(id.clone()),
        runs: vec![run],
    }])
}

fn commit_all(root: &Path) -> Test {
    git(root, &["init", "-q", "-b", "main"])?;
    git(root, &["add", "-A"])?;
    git(root, &["commit", "-q", "-m", "First"])
}

/// What the watcher does when it sees the open file changed: puts the other program's bytes in a version.
fn report_outside_change(engine: &Engine) {
    let (events, _keep) = mpsc::channel();
    let now: Now = std::sync::Arc::new(|| "2026-12-11T12:00:00Z".to_owned());
    let change = OutsideChange {
        work_id: "work".to_owned(),
        branch_id: "branches/part-1.md".to_owned(),
        modified_at: 0,
    };
    let weak = std::sync::Arc::downgrade(&engine.state);
    outside::keep_outside(&weak, &engine.recording, &events, &now, &change);
}

fn subjects_of(engine: &Engine, branch: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let versions = engine.branch_versions("work", branch)?.versions;
    Ok(versions.into_iter().map(|v| v.subject).collect())
}

#[test]
fn what_another_program_wrote_and_what_the_author_typed_are_both_kept_in_versions() -> Test {
    let (engine, root) = space("outside", ["draft", "draft", "draft"])?;
    commit_all(&root)?;
    let view = engine.open_branch("work", "branches/part-1.md")?;
    let outside = part(1, "draft").replace("Texto 1.", "Editado en otro programa.");
    fs::write(root.join("work/branches/part-1.md"), &outside)?;
    report_outside_change(&engine);

    let typed = typed_edit(&view)?;
    assert!(engine.keep_unsaved_text("work", "branches/part-1.md", typed)?);
    assert_eq!(
        fs::read_to_string(root.join("work/branches/part-1.md"))?,
        outside,
        "the file is not written"
    );

    let subjects = subjects_of(&engine, "branches/part-1.md")?;
    assert_eq!(
        subjects[..2],
        ["Tu texto sin guardar", "Cambio hecho fuera de Vivarium"]
    );
    Ok(())
}

/// A part whose file another program changed, and which was read again as the author began to type: her blocks are those of the text
/// before.
struct ReadAgain {
    engine: Engine,
    root: TestFolder,
    hers: Vec<BlockEdit>,
    /// The file as her text would leave it.
    whole: String,
    /// The revision of the other text.
    theirs: String,
}

fn read_again(name: &str) -> Result<ReadAgain, Box<dyn Error>> {
    let (engine, root) = space(name, ["draft", "draft", "draft"])?;
    let file = root.join("work/branches/part-1.md");
    let front = part(1, "draft").replace("Texto 1.\n", "");
    let rest = "La niebla.\n\n<aside>Faro</aside>\n\n***\n\nLa campana.\n";
    let before = format!("{front}El muelle.\n\n{rest}");
    fs::write(&file, &before)?;
    commit_all(&root)?;
    engine.open_branch("work", "branches/part-1.md")?;
    let mut hers = editor_edits(&vivarium_core::Document::parse_as(before, false));
    if let Some(BlockEdit::Paragraph { runs, .. }) = hers.first_mut() {
        "El muelle, de noche.".clone_into(&mut runs[0].text);
    }
    fs::write(&file, format!("{front}El muelle.\n\n***\n\nLa campana.\n"))?;
    let theirs = engine.open_branch("work", "branches/part-1.md")?.revision;
    Ok(ReadAgain {
        engine,
        root,
        hers,
        whole: format!("{front}El muelle, de noche.\n\n{rest}"),
        theirs,
    })
}

#[test]
fn what_she_types_while_the_file_is_read_again_is_kept_in_a_version() -> Test {
    let part = read_again("kept-again")?;
    let engine = part.engine;
    assert!(engine.keep_unsaved_text("work", "branches/part-1.md", part.hers)?);
    let list = engine.branch_versions("work", "branches/part-1.md")?;
    let kept = list.versions.first().ok_or("no version")?;
    let file = part.root.join("work/branches/part-1.md");
    let kept = crate::store::bytes_of(&part.root, &kept.id, &file);
    assert_eq!(kept, Some(part.whole.into_bytes()));
    Ok(())
}

#[test]
fn what_she_types_while_the_file_is_read_again_can_be_kept_over_the_other_text() -> Test {
    let mut part = read_again("saved-again")?;
    let id = "branches/part-1.md";
    let hers = part.hers.clone();
    let saved = part
        .engine
        .save_branch("work", id, hers, &part.theirs, true, None)?;
    assert_eq!(read(&part.root, "part-1.md")?, part.whole);
    // She goes on writing: the editor's blocks are those of the file from now on.
    if let Some(BlockEdit::Paragraph { runs, .. }) = part.hers.last_mut() {
        "La campana suena.".clone_into(&mut runs[0].text);
    }
    part.engine
        .save_branch("work", id, part.hers, &saved.revision, false, None)?;
    let whole = part.whole.replace("La campana.", "La campana suena.");
    assert_eq!(read(&part.root, "part-1.md")?, whole);
    Ok(())
}

#[test]
fn the_practice_guide_is_created_from_the_kit_and_read_for_its_line() -> Test {
    use crate::documents::space_documents::SpaceDocument::PracticeGuide;
    let (engine, _root) = space("practice", ["draft", "draft", "draft"])?;
    assert!(!engine.practice_guide()?.exists);
    let made = engine.create_space_document(PracticeGuide)?;
    assert!(made.can_create, "the guide can be created");
    assert_eq!(
        made.now.as_deref(),
        Some("Subtexto en el diálogo."),
        "the seed holds a line to keep or replace, not a comment"
    );
    assert_eq!(engine.practice_guide()?.now, made.now);
    Ok(())
}

#[test]
fn the_practice_log_exists_once_created() -> Test {
    use crate::documents::space_documents::SpaceDocument::PracticeLog;
    let (engine, _root) = space("practice-log", ["draft", "draft", "draft"])?;
    let log = engine.create_space_document(PracticeLog)?;
    assert!(log.exists);
    assert!(engine.practice_guide()?.log_exists);
    Ok(())
}
