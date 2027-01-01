//! The scenes against the story's time and against who knows what, through the engine on a real author
//! space: the warnings Revisar shows, what the popover suggests, the reads the assistants have, and that
//! nothing the author wrote moves and nothing outside the work is read.

use std::fs;

use serde_json::{Value, json};

use crate::base::locks::lock;
use crate::story::story_scenes::{StoryWarning, StoryWarningKind};
use crate::team::api::tests::tool_server::{
    CHAPTER, EPISODE, PART_1, PART_2, Run, Test, WORK, opened, text,
};

fn put(run: &Run, relative: &str, source: &str) -> Test {
    let path = run.space.path().join(WORK).join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, source)?;
    Ok(())
}

/// The work's index as a work of the kit has it.
fn kit_index(run: &Run, more: &str) -> Test {
    put(
        run,
        "index.md",
        &format!(
            "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n{more}---\n"
        ),
    )
}

fn read(run: &Run, relative: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join(relative),
    )?)
}

fn part(order: u32, status: &str, body: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\ntitle: \"Parte {order}\"\nstatus: {status}\nx-vivarium-order: {order}\n---\n{body}"
    )
}

/// Two parts of one chapter: the first with a scene at 20:30 and one at 18:00 that says nothing of
/// looking back, the second with a later day and a scene that opens «Al día siguiente».
fn timed(run: &Run) -> Test {
    put(
        run,
        PART_1,
        &part(
            1,
            "stable",
            "\n<!-- scene: aaa111\nwhen: 2026-11-15 20:30\nplace: El puerto\npresent: Nora, Iris\n-->\n\nNora llegó al muelle.\n\n* * *\n<!-- scene: bbb222\nwhen: 2026-11-15 18:00\n-->\n\nIris esperaba desde la tarde.\n",
        ),
    )?;
    put(
        run,
        PART_2,
        &part(
            2,
            "draft",
            "\n<!-- scene: ccc333\nwhen: 2026-11-14 09:00\n-->\n\nAl día siguiente, Nora volvió. Nadie la esperaba.\n",
        ),
    )?;
    run.open_work()?;
    Ok(())
}

#[test]
fn a_scene_told_after_one_it_happens_before_is_a_warning_with_its_quote_and_place() -> Test {
    let run = opened()?;
    timed(&run)?;
    let before = read(&run, PART_1)?;
    let found = run.engine.story_warnings(WORK, PART_1)?;
    let out = found
        .iter()
        .find(|w| w.kind == StoryWarningKind::OutOfOrder)
        .ok_or("no out-of-order warning")?;
    assert_eq!(out.quote, "Iris esperaba desde la tarde.");
    assert_eq!(out.at.scene, 1);
    assert_eq!(out.scene_id.as_deref(), Some("bbb222"));
    let with = out.other.as_ref().ok_or("no scene to compare with")?;
    assert_eq!(
        (with.scene, with.when.as_deref()),
        (0, Some("2026-11-15 20:30"))
    );
    assert_eq!(read(&run, PART_1)?, before, "checking writes nothing");
    Ok(())
}

#[test]
fn an_opening_that_says_it_comes_after_while_its_date_comes_before_is_a_warning() -> Test {
    let run = opened()?;
    timed(&run)?;
    let found = run.engine.story_warnings(WORK, PART_2)?;
    let cue = found
        .iter()
        .find(|w| w.kind == StoryWarningKind::CueContradicts)
        .ok_or("no cue warning")?;
    assert_eq!(cue.quote, "Al día siguiente, Nora volvió.");
    assert_eq!(cue.cue.as_deref(), Some("al día siguiente"));
    assert!(
        found.iter().all(|w| w.at.branch_id == PART_2),
        "only the part asked for"
    );
    Ok(())
}

#[test]
fn a_scene_that_looks_back_is_not_out_of_order() -> Test {
    let run = opened()?;
    timed(&run)?;
    let marked = read(&run, PART_1)?.replace(
        "when: 2026-11-15 18:00\n",
        "when: 2026-11-15 18:00\nkind: memory\n",
    );
    put(&run, PART_1, &marked)?;
    run.open_work()?;
    let found = run.engine.story_warnings(WORK, PART_1)?;
    assert!(
        found.iter().all(|w| w.kind != StoryWarningKind::OutOfOrder),
        "{found:?}"
    );
    Ok(())
}

/// Part 2 on a late day in the work's second week, with the work saying an episode covers a week.
fn late_chapter(run: &Run, days: &str) -> Test {
    timed(run)?;
    put(
        run,
        PART_2,
        &part(
            2,
            "draft",
            "\n<!-- scene: ccc333\nwhen: 2026-11-30\n-->\n\nPasó el tiempo.\n",
        ),
    )?;
    kit_index(run, days)?;
    run.open_work()?;
    Ok(())
}

fn span_warnings(run: &Run, part: &str) -> Result<Vec<StoryWarning>, Box<dyn std::error::Error>> {
    let mut found = run.engine.story_warnings(WORK, part)?;
    found.retain(|w| w.kind == StoryWarningKind::OutsideSpan);
    Ok(found)
}

#[test]
fn a_work_that_declares_no_span_has_no_span_warnings() -> Test {
    let run = opened()?;
    late_chapter(&run, "")?;
    assert!(span_warnings(&run, PART_2)?.is_empty());
    Ok(())
}

#[test]
fn a_chapter_outside_the_days_its_episode_covers_is_a_warning_when_the_work_says_so() -> Test {
    let run = opened()?;
    late_chapter(&run, "x-vivarium-episode-span-days: 7\n")?;
    let found = span_warnings(&run, PART_2)?;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].span_days, Some(7));
    assert_eq!(
        (found[0].span_from.as_deref(), found[0].span_to.as_deref()),
        (Some("2026-11-15"), Some("2026-11-21"))
    );
    Ok(())
}

#[test]
fn the_episode_may_say_where_it_starts() -> Test {
    let run = opened()?;
    late_chapter(&run, "x-vivarium-episode-span-days: 7\n")?;
    let episode = read(&run, EPISODE)?.replace(
        "status: stable",
        "status: stable\nx-vivarium-starts: 2026-11-28",
    );
    put(&run, EPISODE, &episode)?;
    run.open_work()?;
    let early = span_warnings(&run, PART_1)?;
    assert!(
        !early.is_empty(),
        "the chapter's first scenes are before the episode's start"
    );
    assert!(
        span_warnings(&run, PART_2)?.is_empty(),
        "the 30th is inside the week from the 28th"
    );
    Ok(())
}

#[test]
fn the_chronology_draws_the_scenes_under_their_parts_and_marks_the_warned() -> Test {
    let run = opened()?;
    kit_index(&run, "")?;
    timed(&run)?;
    let timeline = run.engine.work_timeline(WORK, None, None)?;
    assert!(timeline.supported);
    let first = timeline
        .scenes
        .iter()
        .find(|s| s.id.as_deref() == Some("aaa111"))
        .ok_or("no scene")?;
    assert!(first.placed && !first.warned);
    assert_eq!(first.place.as_deref(), Some("El puerto"));
    let second = timeline
        .scenes
        .iter()
        .find(|s| s.id.as_deref() == Some("bbb222"))
        .ok_or("no scene")?;
    assert!(second.warned);
    Ok(())
}

#[test]
fn the_popover_suggests_the_places_and_the_characters_the_scene_names() -> Test {
    let run = opened()?;
    kit_index(&run, "")?;
    put(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n\nNora.\n",
    )?;
    put(
        &run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\nx-vivarium-alias: [La vigía]\n---\n\nIris.\n",
    )?;
    put(
        &run,
        "roots/places/puerto.md",
        "---\ntype: Place\ntitle: El puerto\n---\n\nEl puerto.\n",
    )?;
    put(
        &run,
        "roots/objects/campana.md",
        "---\ntype: Object\ntitle: La campana\n---\n\nLa campana.\n",
    )?;
    put(
        &run,
        PART_2,
        &part(
            2,
            "draft",
            "\nEn El puerto, Nora miró a La vigía. Nora calló; Iris no. La campana sonó en El puerto.\n",
        ),
    )?;
    run.open_work()?;
    let found = run.engine.scene_suggestions(WORK, PART_2, 0)?;
    assert_eq!(found.places, ["El puerto"]);
    assert_eq!(
        found.present,
        ["Nora", "Iris"],
        "the most named first; objects are neither"
    );
    assert!(run.engine.scene_suggestions(WORK, PART_2, 9).is_err());
    Ok(())
}

// ── The ledger ──────────────────────────────────────────────────────────────────────────────────

/// Nora, Iris and Theo; Theo and Nora may say «Ris»; the cartas are known by Nora since the second scene
/// of the second part and not by Iris.
fn ledger(run: &Run) -> Test {
    kit_index(run, "")?;
    put(
        run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n\nNora.\n",
    )?;
    put(
        run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\nx-vivarium-alias-used-by:\n  - who: nora.md\n    since: ''\n    alias: Ris\n  - who: theo.md\n    since: ''\n    alias: Ris\n---\n\nIris.\n",
    )?;
    put(
        run,
        "roots/characters/theo.md",
        "---\ntype: Character\ntitle: Theo\n---\n\nTheo.\n",
    )?;
    put(
        run,
        "roots/secrets/cartas.md",
        &format!(
            "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-alias: [el fajo]\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n    since: ../../{PART_2}#sc2\nx-vivarium-unknown-by: [../characters/iris.md]\n---\n\nEl fajo.\n"
        ),
    )?;
    put(
        run,
        PART_1,
        &part(
            1,
            "stable",
            "\n<!-- scene: sc1 -->\n\n—Ven, Ris —dijo Theo—. Nora ya está aquí.\n\n—¿Dónde están las cartas? —preguntó Nora.\n\n—Dame el fajo —dijo Iris.\n\n—Ya basta, Ris —dijo Nora.\n\n—Soy Iris, no Ris —dijo Iris.\n",
        ),
    )?;
    put(
        run,
        PART_2,
        &part(
            2,
            "draft",
            "\n<!-- scene: sc0 -->\n\nNada.\n\n* * *\n<!-- scene: sc2 -->\n\n—Aquí están las cartas —dijo Nora.\n",
        ),
    )?;
    run.open_work()?;
    Ok(())
}

#[test]
fn a_nickname_only_some_say_is_a_warning_when_another_character_says_it() -> Test {
    let run = opened()?;
    put(
        &run,
        "roots/characters/mara.md",
        "---\ntype: Character\ntitle: Mara\n---\n\nMara.\n",
    )?;
    ledger(&run)?;
    put(
        &run,
        PART_1,
        &part(
            1,
            "stable",
            "\n<!-- scene: sc1 -->\n\n—Ven, Ris —dijo Theo.\n\n—Ya basta, Ris —dijo Mara.\n\n—No soy Ris —dijo Iris.\n",
        ),
    )?;
    run.open_work()?;
    let found = run.engine.story_warnings(WORK, PART_1)?;
    let aliases: Vec<_> = found
        .iter()
        .filter(|w| w.kind == StoryWarningKind::RestrictedAlias)
        .collect();
    assert_eq!(aliases.len(), 1, "{found:?}");
    assert_eq!(aliases[0].speaker_name.as_deref(), Some("Mara"));
    assert_eq!(aliases[0].root_name.as_deref(), Some("Iris"));
    assert_eq!(aliases[0].word.as_deref(), Some("Ris"));
    assert_eq!(aliases[0].quote, "Ya basta, Ris");
    Ok(())
}

#[test]
fn a_character_who_refers_to_a_fact_before_the_scene_that_tells_it_is_a_warning() -> Test {
    let run = opened()?;
    ledger(&run)?;
    let found = run.engine.story_warnings(WORK, PART_1)?;
    let facts: Vec<_> = found
        .iter()
        .filter(|w| w.kind == StoryWarningKind::UnknownFact)
        .collect();
    let speakers: Vec<_> = facts
        .iter()
        .map(|w| w.speaker_name.clone().unwrap_or_default())
        .collect();
    assert_eq!(speakers, ["Nora", "Iris"], "{found:?}");
    let nora = facts[0];
    let learns = nora.other.as_ref().ok_or("no place where she learns it")?;
    assert_eq!((learns.branch_id.as_str(), learns.scene), (PART_2, 1));
    assert!(
        facts[1].other.is_none(),
        "the author says Iris never learns it"
    );
    let later = run.engine.story_warnings(WORK, PART_2)?;
    assert!(
        later
            .iter()
            .all(|w| w.kind != StoryWarningKind::UnknownFact),
        "in the scene where she learns it she may say it"
    );
    Ok(())
}

#[test]
fn a_chapter_given_instead_of_a_scene_means_since_its_first_part() -> Test {
    let run = opened()?;
    ledger(&run)?;
    let letters = read(&run, "roots/secrets/cartas.md")?.replace(
        &format!("../../{PART_2}#sc2"),
        "../../branches/ep3-harvest-festival/ch-05-iris/branch.md",
    );
    put(&run, "roots/secrets/cartas.md", &letters)?;
    run.open_work()?;
    let found = run.engine.story_warnings(WORK, PART_1)?;
    assert!(
        found
            .iter()
            .all(|w| w.speaker_name.as_deref() != Some("Nora")
                || w.kind != StoryWarningKind::UnknownFact)
    );
    let _ = CHAPTER;
    Ok(())
}

#[test]
fn a_since_that_names_a_scene_still_reads_as_its_part_in_the_chapter_view() -> Test {
    let run = opened()?;
    ledger(&run)?;
    let rows = run.engine.root_knowledge(WORK, "roots/secrets/cartas.md")?;
    let last = rows.last().ok_or("no chapter")?;
    assert!(last.declares);
    assert_eq!(
        last.knows
            .iter()
            .map(|fact| fact.name.as_str())
            .collect::<Vec<_>>(),
        ["Nora"]
    );
    Ok(())
}

// ── What the assistants read ────────────────────────────────────────────────────────────────────────

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    let said = text(&answer);
    assert_ne!(answer.is_error, Some(true), "{name}: {said}");
    Ok(serde_json::from_str(&said)?)
}

#[test]
fn the_agents_read_the_scenes_in_story_order() -> Test {
    let run = opened()?;
    kit_index(&run, "")?;
    timed(&run)?;
    let checks = ask(&run, "read_scene_checks", json!({}))?;
    let order: Vec<_> = checks["storyOrder"]
        .as_array()
        .ok_or("no order")?
        .iter()
        .map(|scene| scene["id"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(order, ["ccc333", "bbb222", "aaa111"]);
    let timeline = ask(&run, "read_timeline", json!({}))?;
    assert_eq!(timeline["supported"], json!(true));
    assert!(timeline["scenesTotal"].as_u64().is_some_and(|n| n >= 3));
    Ok(())
}

#[test]
fn the_agents_read_the_warnings_with_a_quote_and_a_proposed_fix() -> Test {
    let run = opened()?;
    kit_index(&run, "")?;
    timed(&run)?;
    let checks = ask(&run, "read_scene_checks", json!({}))?;
    let warnings = checks["warnings"].as_array().ok_or("no warnings")?;
    let kinds: Vec<_> = warnings
        .iter()
        .map(|w| w["kind"].as_str().unwrap_or_default())
        .collect();
    assert!(kinds.contains(&"outOfOrder") && kinds.contains(&"cueContradicts"));
    assert!(
        warnings
            .iter()
            .all(|w| !w["quote"].as_str().unwrap_or_default().is_empty()
                && !w["proposedFix"].as_str().unwrap_or_default().is_empty())
    );
    let one = ask(&run, "read_scene_checks", json!({ "branch": PART_2 }))?;
    let only = one["warnings"].as_array().ok_or("no warnings")?;
    assert!(only.iter().all(|w| w["branch"] == json!(PART_2)));
    Ok(())
}

#[test]
fn read_knowledge_at_a_scene_tells_who_knows_what_by_then() -> Test {
    let run = opened()?;
    ledger(&run)?;
    let early = ask(&run, "read_knowledge", json!({ "scene": "sc1" }))?;
    let fact = early["facts"]
        .as_array()
        .ok_or("no facts")?
        .iter()
        .find(|fact| fact["name"] == json!("Las cartas"))
        .ok_or("no cartas")?;
    assert_eq!(fact["knowsByNow"], json!([]));
    assert_eq!(fact["learnsLater"][0]["name"], json!("Nora"));
    assert_eq!(fact["notKnownBy"], json!(["Iris"]));
    assert_eq!(early["restrictedNicknames"][0]["alias"], json!("Ris"));
    let late = ask(
        &run,
        "read_knowledge",
        json!({ "branch": PART_2, "index": 1 }),
    )?;
    assert_eq!(late["facts"][0]["knowsByNow"], json!(["Nora"]));
    Ok(())
}

#[test]
fn nothing_outside_the_work_is_read_for_the_scene_checks() -> Test {
    let run = opened()?;
    timed(&run)?;
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    for bad in [
        "../vivarium.yml",
        "/etc/passwd",
        "branches/../../vivarium.yml",
    ] {
        for (tool, arguments) in [
            ("read_scene_checks", json!({ "branch": bad })),
            ("read_knowledge", json!({ "branch": bad, "index": 0 })),
            ("read_knowledge", json!({ "scene": bad })),
        ] {
            let answer =
                vivarium.try_tool(tool, arguments.as_object().cloned().unwrap_or_default());
            assert_eq!(answer.is_error, Some(true), "{tool} accepted {bad}");
        }
        assert!(
            run.engine.story_warnings(WORK, bad).is_err(),
            "warnings of {bad}"
        );
        assert!(
            run.engine.scene_suggestions(WORK, bad, 0).is_err(),
            "suggestions of {bad}"
        );
    }
    Ok(())
}

#[test]
fn a_review_of_one_part_reads_the_warnings_and_the_ledger_of_that_part_only() -> Test {
    let run = opened()?;
    timed(&run)?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_1).ok_or("no review server")?;
    let call = |tool: &str, arguments: Value| {
        reviewing.try_tool(tool, arguments.as_object().cloned().unwrap_or_default())
    };
    let checks: Value = serde_json::from_str(&text(&call("read_scene_checks", json!({}))))?;
    assert!(
        checks["warnings"]
            .as_array()
            .ok_or("no warnings")?
            .iter()
            .all(|w| w["branch"] == json!(PART_1))
    );
    assert!(
        checks["storyOrder"]
            .as_array()
            .ok_or("no order")?
            .iter()
            .all(|s| s["branch"] == json!(PART_1))
    );
    assert_eq!(
        call("read_scene_checks", json!({ "branch": PART_2 })).is_error,
        Some(true)
    );
    assert_eq!(
        call("read_knowledge", json!({ "scene": "ccc333" })).is_error,
        Some(true)
    );
    assert_eq!(
        call("read_knowledge", json!({ "branch": PART_2, "index": 0 })).is_error,
        Some(true)
    );
    assert_ne!(
        call("read_knowledge", json!({ "scene": "aaa111" })).is_error,
        Some(true)
    );
    Ok(())
}
