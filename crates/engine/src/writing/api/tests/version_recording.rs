//! When what was saved goes into a version: after a pause, on closing and quitting, and what waits for another try when git
//! cannot take it.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::base::error::EngineError;
use crate::base::locks;
use crate::engine::EngineEvent;
use crate::library::space::Appearance;
use crate::store::payload::NamedOutcome;
use crate::store::{self, Moment, Outcome};
use crate::story::index::HealthFinding;
use crate::team::api::tests::tool_server::Test;
use crate::tree::draft::{TreeDetails, TreeDraft, Zeed};
use crate::writing::api::recorder::record_when_due;
use crate::writing::api::tests::support::{
    FRONT, PART, Space, answered, first_version, paragraph_edit, type_in, while_git_waits,
    write_space,
};
use crate::writing::event::WritingEvent;

#[test]
fn a_save_waits_for_its_pause_and_shares_a_version_with_what_is_saved_after_it() -> Test {
    let space = Space::open("pause", true)?;

    space.type_in("Una línea.")?;
    assert_eq!(
        space.engine.version(Moment::AfterPause),
        Outcome::Nothing,
        "a version was recorded before the pause without typing"
    );
    space.type_in("Otra línea.")?;
    assert!(space.engine.version(Moment::Now).is_recorded());

    assert_eq!(
        space.history()?,
        ["First", "Automática"],
        "both saves are in one version"
    );
    assert_eq!(space.read()?, format!("{FRONT}Otra línea.\n"));
    assert_eq!(
        space.engine.version(Moment::Now),
        Outcome::Nothing,
        "one save made two versions"
    );
    assert!(matches!(
        space.events.try_recv(),
        Ok(EngineEvent::Writing(WritingEvent::VersionsChanged))
    ));
    Ok(())
}

#[test]
fn versions_12_the_pause_counts_from_the_last_keystroke() -> Test {
    let space = Space::open("still-typing", true)?;
    space.type_in("Guardado.")?;
    {
        let _no_round_meanwhile = locks::lock(&space.engine.recording);
        space.engine.state().store.finish_pause();
        // The pause since the save is over, but she has typed since: nothing is due.
        space.engine.still_typing();
    }
    assert_eq!(space.engine.version(Moment::AfterPause), Outcome::Nothing);
    assert_eq!(space.history()?, ["First"]);
    // Closing records it at once all the same.
    assert!(space.engine.version(Moment::Now).is_recorded());
    Ok(())
}

#[test]
fn closing_the_work_records_what_was_saved_and_is_in_no_version() -> Test {
    let space = Space::open("close", true)?;

    space.type_in("Lo último.")?;
    space.engine.close_work();

    assert_eq!(space.history()?, ["First", "Automática"]);
    assert_eq!(
        space.engine.version(Moment::Now),
        Outcome::Nothing,
        "the close's version was asked for twice"
    );
    Ok(())
}

#[test]
fn quitting_the_app_records_what_was_saved_and_is_in_no_version() -> Test {
    let space = Space::open("quit", true)?;

    space.type_in("Antes de salir.")?;
    space.engine.record_version();

    assert_eq!(space.history()?, ["First", "Automática"]);
    Ok(())
}

#[test]
fn close_9_keeps_publication_and_pending_prose_out_of_automatic_versions() -> Test {
    let space = Space::open("publish-version", true)?;
    let head = space.git(&["rev-parse", "HEAD"])?;
    space.engine.publish_branch(
        "work",
        PART,
        Some(vec![paragraph_edit("The last edit before publication.")]),
        &space.revision,
        None,
    )?;
    let published = space.read()?;
    assert!(published.contains("The last edit before publication."));

    space.engine.close_work();

    assert_eq!(space.git(&["rev-parse", "HEAD"])?, head);
    assert_eq!(space.read()?, published);
    Ok(())
}

#[test]
fn a_space_that_keeps_no_versions_records_none_and_gets_no_repository() -> Test {
    let space = Space::open("plain", false)?;

    space.type_in("Texto sin versiones.")?;
    space.engine.record_version();
    space.engine.close_work();

    assert!(
        !space.root.join(".git").exists(),
        "a repository was created"
    );
    assert!(space.versions()?.is_empty());
    Ok(())
}

#[test]
fn a_new_branch_waits_for_the_next_version_with_the_rest() -> Test {
    let space = Space::open("added", true)?;

    let added = space.engine.add_branch("work", None, Some("part"))?;

    assert!(space.engine.version(Moment::Now).is_recorded());
    let path = format!("work/{}", added.id);
    assert_eq!(
        space
            .git(&["log", "--reverse", "--format=%s", "--", &path])?
            .lines()
            .collect::<Vec<_>>(),
        ["Automática"],
        "the new branch's file is not in the version"
    );
    Ok(())
}

#[test]
fn checking_and_copying_put_the_decision_log_in_the_next_version() -> Test {
    let space = Space::open("decisions-version", true)?;
    assert!(space.engine.check_norm("work", PART)?.recorded);
    let copied = space
        .engine
        .copy_for_publishing("work", PART, &space.revision, |_, _| Ok(()))?;
    assert!(copied.recorded);
    assert!(space.engine.version(Moment::Now).is_recorded());

    let log = "work/.vivarium/decisions.jsonl";
    let version = space.git(&["show", &format!("HEAD:{log}")])?;
    assert_eq!(version, fs::read_to_string(space.root.join(log))?);
    assert!(version.contains(r#""kind":"check""#));
    assert!(version.contains(r#""kind":"copy""#));
    assert_eq!(space.history()?, ["First"]);
    Ok(())
}

#[test]
fn a_pending_save_keeps_its_bytes_when_the_file_is_replaced_or_missing() -> Test {
    let space = Space::open("saved-snapshot", true)?;
    space.type_in("Saved in Vivarium.")?;
    fs::write(space.part(), format!("{FRONT}Outside edit.\n"))?;
    space.engine.open_branch("work", PART)?;
    let moved = space.part().with_extension("tmp");
    fs::rename(space.part(), &moved)?;

    assert!(space.engine.version(Moment::Now).is_recorded());

    assert_eq!(
        space.git(&["show", &format!("HEAD:work/{PART}")])?,
        format!("{FRONT}Saved in Vivarium.\n")
    );
    assert_eq!(
        fs::read_to_string(moved)?,
        format!("{FRONT}Outside edit.\n")
    );
    assert!(!space.part().exists());
    Ok(())
}

#[test]
fn versions_9_a_branch_switch_before_the_pause_records_on_the_branch_of_the_save() -> Test {
    let space = Space::open("switch-before-pause", true)?;
    let on_main = space.checked_out()?;
    space.type_in("Escrito en la rama de siempre.")?;
    let saved = space.read()?;
    space.git(&["switch", "-q", "-c", "otra"])?;
    let other_tip = space.git(&["rev-parse", "otra"])?;

    assert!(space.engine.version(Moment::Now).is_recorded());

    let version = space.git(&["show", &format!("{on_main}:work/{PART}")])?;
    assert_eq!(version, saved, "the bytes are on the branch of the save");
    assert_untouched(&space, &other_tip, &saved)
}

/// The branch the author has checked out is where it was, and so is her text.
fn assert_untouched(space: &Space, tip: &str, saved: &str) -> Test {
    assert_eq!(space.git(&["rev-parse", "otra"])?, tip);
    assert_eq!(space.checked_out()?, "otra");
    assert_eq!(space.read()?, saved, "her work tree is as she left it");
    Ok(())
}

#[test]
fn versions_10_saved_text_whose_branch_is_gone_is_left_out_and_versiones_says_so() -> Test {
    let space = Space::open("branch-gone", true)?;
    let on_main = space
        .git(&["symbolic-ref", "--short", "HEAD"])?
        .trim()
        .to_owned();
    space.type_in("Escrito en una rama que se borra.")?;
    space.git(&["switch", "-q", "-c", "otra"])?;
    space.git(&["branch", "-q", "-D", &on_main])?;

    assert_eq!(space.engine.version(Moment::Now), Outcome::Nothing);

    assert!(space.engine.branch_versions("work", PART)?.left_out);
    assert_eq!(
        space.git(&["branch", "--list"])?.trim(),
        "* otra",
        "no branch came back"
    );
    // A version recorded since ends the note.
    space.type_in("Ahora en la rama de ahora.")?;
    assert!(space.engine.version(Moment::Now).is_recorded());
    assert!(!space.engine.branch_versions("work", PART)?.left_out);
    Ok(())
}

#[test]
fn a_refused_version_never_holds_the_engine_and_waits_for_another_try() -> Test {
    let space = Space::open("refused", true)?;
    let lock = space.root.join(".git/refs/heads/main.lock");
    space.type_in("Lo que sea.")?;
    fs::write(&lock, "")?;
    let engine = space.engine.clone();

    let refused = answered(move || {
        record_when_due(
            &engine.state,
            &engine.recording,
            &engine.events,
            Moment::Now,
        )
    })?;

    assert_eq!(refused, Outcome::Failed);
    let engine = space.engine.clone();
    let saved = answered(move || type_in(&engine, "Y sigue escribiendo.").is_ok())?;
    assert!(
        saved,
        "the author's save was refused while a version waited"
    );
    assert_eq!(
        space.history()?,
        ["First"],
        "a version was recorded while the branch was locked"
    );

    fs::remove_file(lock)?;
    let engine = space.engine.clone();
    let retried = answered(move || {
        record_when_due(
            &engine.state,
            &engine.recording,
            &engine.events,
            Moment::Now,
        )
    })?;
    assert!(
        retried.is_recorded(),
        "what was refused is not recorded once the repository can be written to"
    );
    assert_eq!(
        space.read()?,
        format!("{FRONT}Y sigue escribiendo.\n"),
        "the version recorded afterwards is not the text on disk"
    );
    Ok(())
}

/// A program that holds the history for a moment is no news. One that never lets go of it, or that was cut while it held it, is.
#[test]
fn versions_that_git_keeps_refusing_are_in_the_health_until_one_is_made() -> Test {
    let space = Space::open("refused-versions", true)?;
    let told = || -> Result<bool, EngineError> {
        let findings = space.engine.project_health("work")?;
        Ok(findings
            .iter()
            .any(|found| matches!(found, HealthFinding::VersionsRefused)))
    };
    let held = space.root.join(".git/index.lock");
    fs::write(&held, "")?;
    space.type_in("Written while another program holds the history.")?;
    assert_eq!(space.engine.version(Moment::Now), Outcome::Failed);
    assert!(!told()?, "it may be a moment");

    space.engine.state().store.finish_pause();
    while space.events.try_recv().is_ok() {}
    assert_eq!(space.engine.version(Moment::AfterPause), Outcome::Failed);
    assert!(told()?, "nothing says it");
    // No file changes when git refuses: the screens that show the health are told.
    assert!(matches!(
        space.events.try_recv(),
        Ok(EngineEvent::Writing(WritingEvent::VersionsChanged))
    ));

    fs::remove_file(&held)?;
    assert!(space.engine.version(Moment::Now).is_recorded());
    assert!(!told()?, "it is said when it is over");
    Ok(())
}

#[test]
fn a_repository_unreadable_at_opening_keeps_saved_bytes_pending_for_the_next_pause() -> Test {
    let root = tempfile::tempdir()?;
    let root = root.path().canonicalize()?;
    write_space(&root)?;
    first_version(&root)?;
    let repo = root.join(".git");
    let permissions = fs::metadata(&repo)?.permissions();
    fs::set_permissions(&repo, fs::Permissions::from_mode(0o000))?;
    let space = Space::started(root, false)?;
    space.type_in("Save with the repository unreadable.")?;
    let outcome = space.engine.version(Moment::Now);
    fs::set_permissions(&repo, permissions)?;

    assert_eq!(outcome, Outcome::Failed);
    assert_retry_records_saved_bytes(&space)
}

#[test]
fn a_repository_missing_after_opening_keeps_saved_bytes_pending_for_the_next_pause() -> Test {
    let space = Space::open("unavailable-repository", true)?;
    let repo = space.root.join(".git");
    let unavailable = space.root.join(".git-away");
    space.type_in("Save while the repository is unavailable.")?;
    fs::rename(&repo, &unavailable)?;

    assert_eq!(space.engine.version(Moment::Now), Outcome::Failed);
    fs::rename(&unavailable, &repo)?;
    assert_retry_records_saved_bytes(&space)
}

fn assert_retry_records_saved_bytes(space: &Space) -> Test {
    assert_eq!(space.history()?, ["First"]);
    assert!(space.engine.state().due(Moment::AfterPause).is_none());

    let outcome = space.engine.version_once_paused();

    assert!(outcome.is_recorded());
    assert_eq!(
        space.git(&["show", &format!("HEAD:work/{PART}")])?,
        space.read()?
    );
    Ok(())
}

/// Naming a version runs git: a save is taken meanwhile, and it still waits for a version of its own.
#[test]
fn a_save_made_while_a_named_version_is_recorded_is_taken_and_gets_its_version() -> Test {
    let space = Space::open("named-slow", true)?;
    space.type_in("La que tiene nombre.")?;
    let (naming, saving) = (space.engine.clone(), space.engine.clone());

    let (named, saved) = while_git_waits(
        (&space.root, "commit-tree"),
        move || naming.save_named_version("work", PART, "Antes del cambio"),
        move || type_in(&saving, "Escrito mientras tanto."),
    )?;

    saved?;
    assert!(matches!(named?, NamedOutcome::Saved));
    assert!(space.engine.version(Moment::Now).is_recorded());
    let versions = space.versions()?;
    assert_eq!(space.prose_of(&versions[0])?, ["Escrito mientras tanto."]);
    assert_eq!(space.prose_of(&versions[1])?, ["La que tiene nombre."]);
    Ok(())
}

/// A version that holds the space's settings keeps their lock until it is in its branch: they are read without it.
#[test]
fn a_setting_is_read_while_git_records_the_version_that_holds_the_settings() -> Test {
    let space = Space::open("settings-read", true)?;
    space.engine.appearance(Some(Appearance::Dark))?;
    let (recording, reading) = (space.engine.clone(), space.engine.clone());

    let (recorded, read) = while_git_waits(
        (&space.root, "commit-tree"),
        move || recording.version(Moment::Now),
        move || reading.appearance(None).map_err(|error| error.to_string()),
    )?;

    assert!(recorded.is_recorded());
    assert_eq!(read?, Appearance::Dark);
    Ok(())
}

#[test]
fn a_save_is_taken_while_the_first_version_of_a_new_tree_is_recorded() -> Test {
    let space = Space::open("tree-made", true)?;
    let (making, typing) = (space.engine.clone(), space.engine.clone());
    let draft = TreeDraft {
        id: "draft".to_owned(),
        details: TreeDetails {
            name: "Faro".to_owned(),
            kit_id: "long-form-narrative".to_owned(),
            form: "novel".to_owned(),
            levels: None,
        },
        zeed: Zeed::default(),
        turns: Vec::new(),
        authored: Vec::new(),
        roots: Vec::new(),
        saved: None,
    };

    let (made, typed) = while_git_waits(
        (&space.root, "commit-tree"),
        move || {
            making
                .create_tree(&draft)
                .map_err(|error| error.to_string())
        },
        move || type_in(&typing, "Mientras.").map_err(|error| error.to_string()),
    )?;

    typed?;
    assert!(!made?.version_pending);
    assert!(space.git(&["show", "HEAD:faro/index.md"])?.contains("Faro"));
    Ok(())
}

/// How many objects of the space lie each in a file of its own, in one of the 256 folders git keeps them in.
fn loose(space: &Space) -> usize {
    fs::read_dir(space.root.join(".git/objects/17")).map_or(0, Iterator::count)
}

/// Every look at the repository walks each file under `.git`, and Vivarium's versions never make git pack them by itself.
#[test]
fn the_objects_the_versions_leave_loose_are_packed_in_a_pause() -> Test {
    let space = Space::open("packing", true)?;
    // Six texts that are in no version, whose ids all begin with 17: none of them may be lost.
    let mut ids = Vec::new();
    for number in [160, 194, 661, 712, 1189, 1195] {
        let file = space.root.join(".git/written");
        fs::write(&file, format!("Nora, {number}.\n"))?;
        ids.push(space.git(&["hash-object", "-w", ".git/written"])?);
    }
    assert_eq!(loose(&space), 6);

    space.type_in("Otra línea.")?;
    assert!(space.engine.version_once_paused().is_recorded());

    assert_eq!(loose(&space), 0);
    for id in ids {
        space.git(&["cat-file", "-e", id.trim()])?;
    }
    assert!(space.engine.version(Moment::Now) == Outcome::Nothing);
    assert!(
        store::keeps(&space.root),
        "the packed repository is refused"
    );
    Ok(())
}
