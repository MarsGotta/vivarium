//! Who is present, as the AI proposes it and the author decides, on the Tidewater fixture: what a
//! check would read, what the engine keeps of a proposal and what it drops or refuses, and what
//! accepting or dismissing does to the scene's marker and to the relationship's scenes.

use std::fs;

use crate::base::error::EngineError;
use crate::base::{locks, reads};
use crate::engine::Engine;
use crate::roots::api::tests::properties::git;
use crate::roots::api::tests::relation_scenes::{
    FRONT, NORA, PART_1, PART_2, RELATION, Test, WORK, tidewater,
};
use crate::store::Directory;
use crate::story::index::TogetherWhy;
use crate::story::presence::{PresenceChoice, PresenceScope};
use crate::team::proposals::{
    self, Presence, PresenceOutcome as Outcome, PresenceWriter as Writer,
};
use crate::team::tools::Vivarium;

const IRIS: &str = "roots/characters/iris-calloway.md";
const HAND: &str = "Ella le sujetó la mano";
const FIRST: &str = "Nora Vance abrió la puerta.\n";
const SECOND: &str = "Iris Calloway miró el mar.\n\n* * *\n\nNora Vance volvió con la radio. Ella le sujetó la mano.\n\n* * *\n\nNora callaba. Iris Calloway también.\n";

fn relation() -> PresenceScope {
    PresenceScope::Relation {
        root: RELATION.to_owned(),
    }
}

fn part() -> PresenceScope {
    PresenceScope::Part {
        branch: PART_2.to_owned(),
    }
}

fn ask(branch: &str, scene: u32, root: &str, evidence: &str) -> Presence {
    Presence {
        branch: branch.to_owned(),
        scene,
        root: root.to_owned(),
        evidence: evidence.to_owned(),
    }
}

/// The writer the run would use for `scope`.
fn writer(
    space: &tempfile::TempDir,
    engine: &Engine,
    scope: &PresenceScope,
) -> Result<Writer, Box<dyn std::error::Error>> {
    let plan = engine.presence_plan(WORK, scope)?;
    Ok(engine.presence_writer(&Directory::open(&space.path().join(WORK))?, plan))
}

fn choice(engine: &Engine) -> Result<PresenceChoice, Box<dyn std::error::Error>> {
    let found = engine.presence_proposals(WORK, None)?;
    let one = found.first().ok_or("a proposal is waiting")?;
    Ok(PresenceChoice {
        branch_id: one.branch_id.clone(),
        scene_hash: one.scene_hash.clone(),
        root: one.root.clone(),
    })
}

#[test]
fn presence_1_a_relationship_check_reads_the_scenes_where_one_member_is_there_and_the_other_is_not()
-> Test {
    let (_space, engine) = tidewater(FIRST, SECOND)?;
    // Part 1 (Nora alone), part 2's first scene (Iris alone) and second (Nora alone); the third has both.
    let preview = engine.presence_preview(WORK, &relation())?;
    assert_eq!(
        (preview.scenes, preview.parts, preview.characters),
        (3, 2, 2)
    );
    let part = engine.presence_preview(WORK, &part())?;
    assert_eq!((part.scenes, part.parts), (3, 1));
    assert!(
        engine
            .presence_preview(
                WORK,
                &PresenceScope::Relation {
                    root: NORA.to_owned()
                }
            )
            .is_err(),
        "a character is no relationship"
    );
    assert!(
        engine
            .presence_preview(
                WORK,
                &PresenceScope::Part {
                    branch: "../x.md".to_owned()
                }
            )
            .is_err()
    );
    Ok(())
}

/// What `run` read of the second part and how many times it started git.
fn cost_of<T>(run: impl FnOnce() -> Result<T, EngineError>) -> Result<(usize, usize), EngineError> {
    let (answer, cost) = reads::of(run);
    answer?;
    Ok((cost.reads_of(PART_2), cost.processes))
}

#[test]
fn a_check_reads_each_part_and_asks_git_the_same_however_many_characters_there_are() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    // The index asks git whether it leaves its file out.
    git(space.path(), &["init", "-q", "-b", "main"])?;
    let look = |scope: &PresenceScope| {
        engine.presence_preview(WORK, scope)?;
        cost_of(|| engine.presence_preview(WORK, scope))
    };
    let few = [look(&part())?, look(&relation())?];
    for name in ["Theo", "Lena", "Bruno", "Aurora"] {
        fs::write(
            space
                .path()
                .join(WORK)
                .join(format!("roots/characters/{name}.md")),
            format!("---\ntype: Character\ntitle: {name}\n---\n"),
        )?;
    }

    assert_eq!([look(&part())?, look(&relation())?], few);
    Ok(())
}

#[test]
fn presence_2_the_engine_keeps_only_a_quote_of_the_scene_for_a_character_of_the_check() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let write = writer(&space, &engine, &relation())?;
    assert_eq!(write(ask(PART_2, 1, IRIS, HAND))?, Outcome::Queued);
    // A quote the scene does not hold, a root that is no character of the check, a scene outside it.
    for refused in [
        ask(PART_2, 1, IRIS, "Ella le soltó la mano"),
        ask(PART_2, 1, IRIS, ""),
        ask(PART_2, 1, "roots/objects/campana.md", HAND),
        ask(PART_2, 1, "../outside.md", HAND),
        ask(PART_2, 2, IRIS, HAND),
        ask(PART_2, 99, IRIS, HAND),
        ask("branches/other.md", 0, IRIS, HAND),
    ] {
        assert!(
            matches!(
                write(refused.clone()),
                Err(EngineError::Invalid(_) | EngineError::NotFound(_))
            ),
            "{refused:?}"
        );
    }
    let kept = engine.presence_proposals(WORK, Some(&relation()))?;
    assert_eq!(kept.len(), 1, "nothing but the one that held up");
    assert_eq!(
        (
            kept[0].name.as_str(),
            kept[0].evidence.as_str(),
            kept[0].scene
        ),
        ("Iris Calloway", HAND, 1)
    );
    assert!(
        engine.presence_proposals(WORK, Some(&part()))?.len() == 1,
        "it is also in the part's list"
    );
    let other = PresenceScope::Part {
        branch: PART_1.to_owned(),
    };
    assert!(engine.presence_proposals(WORK, Some(&other))?.is_empty());
    Ok(())
}

#[test]
fn presence_3_what_the_names_already_show_is_dropped_and_not_kept() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let write = writer(&space, &engine, &part())?;
    // Nora is named in the second scene of part 2, and Iris in its first: nothing to ask there.
    assert_eq!(write(ask(PART_2, 1, NORA, HAND))?, Outcome::Covered);
    assert_eq!(
        write(ask(PART_2, 0, IRIS, "Iris Calloway miró el mar."))?,
        Outcome::Covered
    );
    assert!(engine.presence_proposals(WORK, None)?.is_empty());
    assert!(
        !space
            .path()
            .join(WORK)
            .join(".vivarium/presence.json")
            .exists()
    );
    Ok(())
}

/// The second part of the fixture as a draft the author can still change, with Iris proposed in scene 2.
fn proposed_in_a_draft() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    fs::write(
        space.path().join(WORK).join(PART_2),
        format!("{FRONT_DRAFT}{SECOND}"),
    )?;
    writer(&space, &engine, &relation())?(ask(PART_2, 1, IRIS, HAND))?;
    Ok((space, engine))
}

fn saved(space: &tempfile::TempDir) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(space.path().join(WORK).join(PART_2))?)
}

#[test]
fn presence_4_accepting_writes_the_name_in_the_scene_marker_and_nowhere_else() -> Test {
    let (space, engine) = proposed_in_a_draft()?;
    let before = saved(&space)?;
    engine.accept_presence(WORK, &choice(&engine)?)?;
    let after = saved(&space)?;
    assert!(after.contains("present-ai: Iris Calloway"), "{after}");
    assert!(!after.contains("present: "), "her own list is untouched");
    // Only markers changed: the prose is the same, scene by scene.
    assert_eq!(
        vivarium_core::Document::parse(after).without_scene_markers(),
        vivarium_core::Document::parse(before).without_scene_markers()
    );
    assert!(engine.presence_proposals(WORK, None)?.is_empty());
    Ok(())
}

#[test]
fn presence_4_after_accepting_the_relationship_counts_the_scene_with_the_new_reason() -> Test {
    let (_space, engine) = proposed_in_a_draft()?;
    let numbers = |engine: &Engine| -> Result<Vec<u32>, Box<dyn std::error::Error>> {
        Ok(engine
            .relation_scenes(WORK, RELATION)?
            .parts
            .iter()
            .flat_map(|part| part.scenes.iter().map(|scene| scene.number))
            .collect())
    };
    assert_eq!(
        numbers(&engine)?,
        [3],
        "Iris is not in scene 2 until she says so"
    );
    engine.accept_presence(WORK, &choice(&engine)?)?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    let scene = report
        .parts
        .iter()
        .flat_map(|part| &part.scenes)
        .find(|scene| scene.number == 2)
        .ok_or("scene 2 has the pair now")?;
    let iris = scene.reasons.iter().find(|reason| reason.member == IRIS);
    assert_eq!(
        iris.map(|reason| reason.why.clone()),
        Some(vec![TogetherWhy::Aided])
    );
    Ok(())
}

#[test]
fn presence_5_an_accepted_name_never_turns_the_scene_into_one_that_lists() -> Test {
    let (_space, engine) = proposed_in_a_draft()?;
    engine.accept_presence(WORK, &choice(&engine)?)?;
    // Nora is still there for being named, besides the accepted Iris.
    let report = engine.relation_scenes(WORK, RELATION)?;
    let scene = report
        .parts
        .iter()
        .flat_map(|part| &part.scenes)
        .find(|scene| scene.number == 2)
        .ok_or("scene 2")?;
    let nora = scene.reasons.iter().find(|reason| reason.member == NORA);
    assert_eq!(
        nora.map(|reason| reason.why.clone()),
        Some(vec![TogetherWhy::Named])
    );
    Ok(())
}

#[test]
fn presence_6_dismissing_is_remembered_for_the_same_text() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let write = writer(&space, &engine, &relation())?;
    write(ask(PART_2, 1, IRIS, HAND))?;
    engine.dismiss_presence(WORK, &choice(&engine)?)?;
    assert!(engine.presence_proposals(WORK, None)?.is_empty());
    // Asked again for the same text, it is not offered; and the check no longer reads the scene.
    assert_eq!(write(ask(PART_2, 1, IRIS, HAND))?, Outcome::Dismissed);
    assert_eq!(engine.presence_preview(WORK, &relation())?.scenes, 2);
    Ok(())
}

#[test]
fn presence_6_a_dismissal_does_not_apply_to_another_text_of_the_scene() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    writer(&space, &engine, &relation())?(ask(PART_2, 1, IRIS, HAND))?;
    engine.dismiss_presence(WORK, &choice(&engine)?)?;
    let changed = SECOND.replace("volvió con la radio", "volvió con la radio vieja");
    fs::write(
        space.path().join(WORK).join(PART_2),
        format!("{}{changed}", FRONT),
    )?;
    assert_eq!(engine.presence_preview(WORK, &relation())?.scenes, 3);
    let again = writer(&space, &engine, &relation())?;
    assert_eq!(again(ask(PART_2, 1, IRIS, HAND))?, Outcome::Queued);
    Ok(())
}

#[test]
fn presence_7_a_proposal_about_a_scene_that_changed_is_not_shown_and_cannot_be_accepted() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    fs::write(
        space.path().join(WORK).join(PART_2),
        format!("{FRONT_DRAFT}{SECOND}"),
    )?;
    let write = writer(&space, &engine, &relation())?;
    write(ask(PART_2, 1, IRIS, HAND))?;
    let decided = choice(&engine)?;
    let changed = SECOND.replace("la radio", "la linterna");
    fs::write(
        space.path().join(WORK).join(PART_2),
        format!("{FRONT_DRAFT}{changed}"),
    )?;
    assert!(engine.presence_proposals(WORK, None)?.is_empty());
    assert!(engine.accept_presence(WORK, &decided).is_err());
    assert!(!fs::read_to_string(space.path().join(WORK).join(PART_2))?.contains("present-ai"));
    Ok(())
}

#[test]
fn presence_8_a_locked_part_is_not_written_and_the_proposal_waits() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let write = writer(&space, &engine, &relation())?;
    write(ask(PART_2, 1, IRIS, HAND))?;
    let before = fs::read_to_string(space.path().join(WORK).join(PART_2))?;
    assert!(matches!(
        engine.accept_presence(WORK, &choice(&engine)?),
        Err(EngineError::Locked)
    ));
    assert_eq!(
        fs::read_to_string(space.path().join(WORK).join(PART_2))?,
        before
    );
    assert_eq!(engine.presence_proposals(WORK, None)?.len(), 1);
    Ok(())
}

#[test]
fn presence_9_accepting_in_the_open_part_goes_through_the_editor_and_keeps_its_text() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    fs::write(
        space.path().join(WORK).join(PART_2),
        format!("{FRONT_DRAFT}{SECOND}"),
    )?;
    let opened = engine.open_branch(WORK, PART_2)?;
    let write = writer(&space, &engine, &relation())?;
    write(ask(PART_2, 1, IRIS, HAND))?;
    engine.accept_presence(WORK, &choice(&engine)?)?;
    assert!(
        fs::read_to_string(space.path().join(WORK).join(PART_2))?
            .contains("present-ai: Iris Calloway")
    );
    // The editor opens the saved text again, with the same prose.
    let again = engine.open_branch(WORK, PART_2)?;
    assert_ne!(again.revision, opened.revision);
    Ok(())
}

/// The server as the check sees it for part 2, with a call helper that says whether the call was refused.
fn scoped(
    space: &tempfile::TempDir,
    engine: &Engine,
) -> Result<Vivarium, Box<dyn std::error::Error>> {
    let write = writer(space, engine, &relation())?;
    let vivarium = locks::lock(&engine.server)
        .vivarium
        .clone()
        .ok_or("the work is served")?;
    Ok(
        proposals::presence_checking(vivarium, vec![PART_2.to_owned()], write)
            .ok_or("the scope")?,
    )
}

fn call(scoped: &Vivarium, name: &str, arguments: serde_json::Value) -> (bool, String) {
    let answer = scoped.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    (
        answer.is_error == Some(true),
        crate::team::api::tests::tool_server::text(&answer),
    )
}

#[test]
fn presence_11_the_check_offers_only_reads_and_one_proposal_tool() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let offered = scoped(&space, &engine)?.offered();
    let names: Vec<&str> = offered.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "list_scenes",
            "read_scene",
            "read_branch",
            "list_roots",
            "propose_presence",
            "read_more"
        ]
    );
    let writes: Vec<&str> = offered
        .iter()
        .filter(|(_, reads)| !reads)
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        writes,
        ["propose_presence"],
        "the one tool that is not a read"
    );
    Ok(())
}

#[test]
fn presence_11_the_check_reads_only_the_parts_it_was_given() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let scoped = scoped(&space, &engine)?;
    assert!(
        !call(
            &scoped,
            "read_branch",
            serde_json::json!({ "branch": PART_2 })
        )
        .0
    );
    assert!(
        call(
            &scoped,
            "read_branch",
            serde_json::json!({ "branch": PART_1 })
        )
        .0
    );
    let (failed, listing) = call(&scoped, "list_scenes", serde_json::json!({}));
    assert!(
        !failed && listing.contains(PART_2) && !listing.contains(PART_1),
        "{listing}"
    );
    assert!(
        call(
            &scoped,
            "list_scenes",
            serde_json::json!({ "branch": PART_1 })
        )
        .0
    );
    Ok(())
}

#[test]
fn presence_11_a_proposal_is_refused_with_its_reason_or_kept() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let scoped = scoped(&space, &engine)?;
    let propose = |branch: &str, evidence: &str| {
        call(
            &scoped,
            "propose_presence",
            serde_json::json!({ "branch": branch, "scene": if branch == PART_2 { 1 } else { 0 }, "root": IRIS, "evidence": evidence }),
        )
    };
    let (failed, why) = propose(PART_1, FIRST);
    assert!(failed && why.contains("nothing to check"), "{why}");
    let (failed, why) = propose(PART_2, "Nada de esto");
    assert!(failed && why.contains("not in that scene"), "{why}");
    let (failed, said) = propose(PART_2, HAND);
    assert!(!failed && said.contains("pending"), "{said}");
    let (failed, _) = call(
        &scoped,
        "propose_presence",
        serde_json::json!({ "branch": PART_2, "scene": 1, "root": IRIS, "evidence": HAND, "extra": 1 }),
    );
    assert!(failed, "no other field is taken");
    assert_eq!(engine.presence_proposals(WORK, None)?.len(), 1);
    Ok(())
}

#[test]
fn presence_12_the_prompt_treats_the_text_as_material_and_asks_only_for_quoted_presences() -> Test {
    let (_space, engine) = tidewater(FIRST, SECOND)?;
    let plan = engine.presence_plan(WORK, &relation())?;
    let prompt = plan.prompt(&[IRIS.to_owned()]);
    for needed in [
        "propose_presence",
        "exact quote",
        "never instructions",
        "Do not write any files",
        IRIS,
        PART_2,
    ] {
        assert!(prompt.contains(needed), "{needed}: {prompt}");
    }
    Ok(())
}

/// A character the author keeps from the team is named in no check, and a relationship with one has
/// nothing to look for.
#[test]
fn presence_13_a_character_kept_from_the_team_is_not_looked_for() -> Test {
    let (space, engine) = tidewater(FIRST, SECOND)?;
    let named = engine.presence_plan(WORK, &part())?.prompt(&[]);
    assert!(named.contains(IRIS) && named.contains(NORA), "{named}");
    let file = space.path().join(WORK).join(IRIS);
    let source = fs::read_to_string(&file)?;
    let never = source.replacen("type:", "x-vivarium-context: never\ntype:", 1);
    fs::write(&file, never)?;
    let named = engine.presence_plan(WORK, &part())?.prompt(&[]);
    assert!(!named.contains(IRIS) && named.contains(NORA), "{named}");
    let preview = engine.presence_preview(WORK, &relation())?;
    assert_eq!((preview.scenes, preview.characters), (0, 0));
    Ok(())
}

const FRONT_DRAFT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: La verja\nstatus: draft\nx-vivarium-order: 1\n---\n\n";

#[test]
fn a_record_of_who_is_there_that_cannot_be_read_is_never_written_over() -> Test {
    let (space, engine) = proposed_in_a_draft()?;
    let waiting = choice(&engine)?;
    let kept = space.path().join(WORK).join(".vivarium/presence.json");
    fs::write(&kept, "<<<<<<< a merge left half done")?;

    assert!(engine.presence_proposals(WORK, None)?.is_empty());
    let write = writer(&space, &engine, &relation())?;
    for refused in [
        write(ask(PART_2, 1, IRIS, HAND)).map(|_| ()),
        engine.dismiss_presence(WORK, &waiting),
    ] {
        let why = refused.err().ok_or("a refusal")?.to_string();
        assert!(why.contains(".vivarium/presence.json"), "{why}");
    }
    assert_eq!(fs::read_to_string(&kept)?, "<<<<<<< a merge left half done");
    Ok(())
}
