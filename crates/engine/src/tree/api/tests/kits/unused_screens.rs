//! The screens and reads a poem or a short text has nothing for answer calmly.

use super::*;

fn assert_calm(engine: &Engine, id: &str, first: &str) -> Test {
    let timeline = engine.work_timeline(id, None, None)?;
    assert!(!timeline.supported, "the timeline says so, calmly");
    assert!(timeline.events.is_empty() && timeline.threads.is_empty());
    assert_other_screens_calm(engine, id, first)
}

fn assert_other_screens_calm(engine: &Engine, id: &str, first: &str) -> Test {
    engine.work_map(id, None, None)?;
    assert!(engine.work_calendar(id)?.entries.is_empty());
    assert!(engine.story_setups(id)?.items.is_empty());
    engine.story_functions(id)?;
    assert!(
        engine
            .story_warnings(id, first)
            .map_or(true, |found| found.is_empty())
    );
    engine.work_metrics(id, None)?;
    engine.project_health(id)?;
    engine.notebook(id)?;
    assert!(engine.plot_decisions(id)?.is_empty());
    Ok(())
}

#[test]
fn the_screens_a_poem_has_nothing_for_stay_calm() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    engine.open_branch(&id, &file)?;
    assert_calm(&engine, &id, &file)?;
    if let Some(prepared) = engine.branch_preparation(&id, &file)? {
        assert!(prepared.plan.is_none(), "a poem has no plan to read");
    }
    let close = engine.cycle_close(&id, &file)?;
    assert!(close.plan_label.is_none(), "a poem has no plan to close");
    let notebook = engine.notebook(&id)?;
    let kinds: Vec<&str> = notebook
        .sections
        .iter()
        .map(|section| section.kind.as_str())
        .collect();
    assert_eq!(
        kinds,
        ["decision", "revision", "note"],
        "no ledger of who knows what"
    );
    Ok(())
}

#[test]
fn the_screens_a_short_text_has_nothing_for_stay_calm() -> Test {
    let (dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    fs::write(
        dir.path().join(&id).join(&file),
        "---\ntype: Branch\nx-vivarium-level: texto\nstatus: draft\ntitle: Nada\n---\n\nNora esperó.\n\n* * *\n\nLlegó la noche.\n",
    )?;
    engine.open_work(&id)?;
    let view = engine.open_branch(&id, &file)?;
    assert!(!view.level.verse && view.level.has_scenes);
    assert_eq!(view.scenes.len(), 2);
    assert_calm(&engine, &id, &file)?;
    let notebook = engine.notebook(&id)?;
    assert_eq!(notebook.sections.len(), 3);
    Ok(())
}

#[test]
fn a_work_reads_the_voice_of_its_own_kind_of_writing_from_the_space() -> Test {
    let (_dir, engine, id, _file) = poem_work()?;
    let work = engine.state().work(&id)?;
    assert_eq!(engine.voice_kind_for(&work).id, "poetry");
    assert_eq!(engine.voice_kind_for(Path::new("/no/work")).id, "narrative");
    Ok(())
}

const READS: [&str; 15] = [
    "search_work",
    "list_roots",
    "query_graph",
    "list_branches",
    "read_timeline",
    "read_story_state",
    "read_setups",
    "read_character_functions",
    "read_knowledge",
    "read_scene_checks",
    "read_decisions",
    "read_voice",
    "read_craft_metrics",
    "read_notebook",
    "read_where_we_are",
];

/// Every read an assistant may make of a work whose kit leaves out the story: answered, or refused in
/// words, and never a panic.
fn assert_agents_read_calmly(engine: &Engine, id: &str, branch: &str) -> Test {
    engine.serve_work(id);
    engine.open_branch(id, branch)?;
    let vivarium = lock(&engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    for name in READS {
        let answer = vivarium.try_tool(name, serde_json::Map::new());
        let said = crate::team::api::tests::tool_server::text(&answer);
        assert!(
            answer.is_error != Some(true) || !said.trim().is_empty(),
            "{name} refused without a word"
        );
    }
    Ok(())
}

#[test]
fn the_agents_read_a_poem_work_without_a_panic_or_an_empty_answer() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    assert_agents_read_calmly(&engine, &id, &file)
}

#[test]
fn the_agents_read_a_short_text_work_without_a_panic_or_an_empty_answer() -> Test {
    let (_dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    assert_agents_read_calmly(&engine, &id, &file)
}
