//! The author's caps, the work's dialect, the repeated resources and the preference rules, on a real
//! author space: what is written, what is read, and what the assistants' tools answer.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_core::Learning;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::reads;
use crate::kit::payload::TypeInfo;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, files, opened, text};
use crate::team::payload::{CloseDecision, CloseProposal};
use crate::voice::preferences::{PreferenceEdit, learn, read_file as preferences_file};
use crate::voice::style::ResourceCard;

fn space_file(run: &Run, relative: &str) -> String {
    fs::read_to_string(run.space.path().join(relative)).unwrap_or_default()
}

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

fn append(run: &Run, relative: &str, extra: &str) -> Test {
    let path = run.space.path().join(WORK).join(relative);
    let mut source = fs::read_to_string(&path)?;
    source.push_str(extra);
    fs::write(path, source)?;
    Ok(())
}

#[test]
fn style_1_the_caps_are_written_apart_from_the_work_and_reported_with_quote_and_place() -> Test {
    let run = opened()?;
    let before = files(&run.space.path().join(WORK))?;
    let view = run.engine.edit_style_caps(
        None,
        "- Prohibido: gasóleo\n- Límite: Iris = 1\n- Comparaciones: 0",
    )?;
    assert_eq!(
        view.everywhere,
        "- Prohibido: gasóleo\n- Límite: Iris = 1\n- Comparaciones: 0"
    );
    let caps = space_file(&run, "voice/caps.md");
    assert!(caps.starts_with("---\ntype: Style\n---"), "{caps}");
    assert!(caps.contains("## Todas mis obras\n- Prohibido: gasóleo"));
    assert_eq!(
        before,
        files(&run.space.path().join(WORK))?,
        "the work's files are as they were"
    );

    let report = run.engine.style_report(WORK, PART_2)?;
    let forbidden = report.cards.iter().find(|card| card.kind == "forbidden");
    let forbidden = forbidden.ok_or("no forbidden card")?;
    assert_eq!(
        (forbidden.paragraph, forbidden.term.as_deref()),
        (1, Some("gasóleo"))
    );
    assert!(forbidden.quote.contains("gasóleo frío"));
    let limit = report
        .cards
        .iter()
        .find(|card| card.kind == "limit")
        .ok_or("no limit")?;
    assert!(limit.count > limit.limit && limit.quote.contains("Iris"));
    Ok(())
}

#[test]
fn style_2_a_line_that_means_nothing_changes_nothing() -> Test {
    let run = opened()?;
    run.engine.edit_style_caps(None, "- Comparaciones: 2")?;
    let before = space_file(&run, "voice/caps.md");
    for bad in [
        "- Frase larga: 3",
        "- Dialecto: klingon",
        "- Frase media: mucha",
    ] {
        let refused = run.engine.edit_style_caps(None, bad);
        assert!(matches!(refused, Err(EngineError::Invalid(_))), "{bad}");
    }
    assert_eq!(before, space_file(&run, "voice/caps.md"));
    Ok(())
}

#[test]
fn style_2_a_line_typed_outside_the_app_is_told_and_does_not_refuse_the_next_edit() -> Test {
    let run = opened()?;
    run.engine.edit_style_caps(None, "- Comparaciones: 2")?;
    let path = run.space.path().join("voice/caps.md");
    let typed = space_file(&run, "voice/caps.md").replace(
        "- Comparaciones: 2",
        "- Comparaciones: 2\n- Frase media: mucha",
    );
    fs::write(path, typed)?;
    let kept = "- Comparaciones: 0\n- Frase media: mucha";
    run.engine.edit_style_caps(None, kept)?;
    assert!(space_file(&run, "voice/caps.md").contains(kept));
    let report = run.engine.style_report(WORK, PART_2)?;
    assert!(report.cards.iter().all(|card| card.kind != "meanSentence"));
    let refused = run
        .engine
        .edit_style_caps(None, &format!("{kept}\n- Frase larga: 3"));
    assert!(matches!(refused, Err(EngineError::Invalid(_))));
    Ok(())
}

#[test]
fn style_3_a_works_section_wins_over_the_shared_one_and_the_dialect_is_the_works() -> Test {
    let run = opened()?;
    run.engine
        .edit_style_caps(None, "- Dialecto: rioplatense\n- Comparaciones: 5")?;
    append(
        &run,
        PART_2,
        "\n—Vos tenés razón, Nora —dijo Iris—. Vosotros tenéis prisa.\n\nTenés razón, pensó.\n",
    )?;
    let river = run.engine.style_report(WORK, PART_2)?;
    assert_eq!(river.dialect.as_deref(), Some("rioplatense"));
    let forms: Vec<_> = river
        .dialect_slips
        .iter()
        .map(|s| s.form.as_str())
        .collect();
    assert_eq!(
        forms,
        ["Vosotros", "tenéis"],
        "voseo is the work's own, vosotros is not"
    );

    let view = run
        .engine
        .edit_style_caps(Some(WORK), "- Dialecto: neutro")?;
    assert_eq!(view.works[0].dialect.as_deref(), Some("neutro"));
    assert_eq!(view.works[0].text, "- Dialecto: neutro");
    let neutral = run.engine.style_report(WORK, PART_2)?;
    let found: Vec<_> = neutral
        .dialect_slips
        .iter()
        .map(|s| (s.form.as_str(), s.suggestion.as_deref()))
        .collect();
    assert_eq!(found[..2], [("Vos", Some("tú")), ("tenés", Some("tienes"))]);
    assert!(
        neutral
            .dialect_slips
            .iter()
            .all(|slip| slip.quote.starts_with('—')),
        "only dialogue lines"
    );
    assert!(
        space_file(&run, "voice/caps.md").contains("## Todas mis obras\n- Dialecto: rioplatense")
    );
    Ok(())
}

/// Two characters and three parts that tell the same phrase and give insomnia to both.
fn repeating_work(run: &Run) -> Test {
    let work = run.space.path().join(WORK);
    for (name, title) in [("nora", "Nora"), ("iris", "Iris")] {
        let path = work.join(format!("roots/characters/{name}.md"));
        fs::create_dir_all(path.parent().ok_or("no parent")?)?;
        fs::write(
            path,
            format!("---\ntype: Character\ntitle: {title}\n---\n\n{title}.\n"),
        )?;
    }
    run.open_work()?;
    let part_3 = "branches/ep3-harvest-festival/ch-05-iris/part-3.md";
    fs::write(work.join(part_3), fs::read_to_string(work.join(PART_1))?)?;
    for part in [PART_1, PART_2, part_3] {
        append(
            run,
            part,
            "\nSentía la mano en la nuca. Iris no podía dormir esa noche. Nora, con insomnio, miraba el techo.\n",
        )?;
    }
    Ok(())
}

#[test]
fn style_4_a_phrase_told_in_three_parts_and_a_trait_given_to_two_characters_are_found() -> Test {
    let run = opened()?;
    repeating_work(&run)?;
    run.engine
        .edit_style_caps(None, "- Rasgo: insomnio = insomnio, no podía dormir")?;
    let resources = run.engine.style_report(WORK, PART_2)?.resources;
    let told = |r: &&ResourceCard| {
        r.kind == "phrase" && (r.name.contains("nuca") || r.name.contains("mano"))
    };
    assert_eq!(resources.iter().find(told).map(|r| r.parts.len()), Some(3));
    let insomnia = resources
        .iter()
        .find(|r| r.kind == "trait")
        .ok_or("no trait")?;
    assert_eq!(insomnia.name, "insomnio");
    let who: Vec<_> = insomnia.holders.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(who, ["Iris", "Nora"]);
    assert!(
        insomnia
            .holders
            .iter()
            .all(|h| !h.quote.is_empty() && !h.label.is_empty())
    );
    Ok(())
}

/// The three parts of [`repeating_work`], given a type of her own that is published too.
fn of_a_type_of_hers(run: &Run) -> Test {
    let types = run.engine.open_work(WORK)?.types;
    let part = types.into_iter().find(|kind| kind.id == "part");
    let hers = TypeInfo {
        id: String::new(),
        label: "Trozo".to_owned(),
        noun: "trozo".to_owned(),
        plural: "trozos".to_owned(),
        ..part.ok_or("no part")?
    };
    let (id, _) = run.engine.save_work_type(WORK, &hers)?;
    let chapter = Path::new(PART_1).parent().ok_or("no chapter")?;
    for part in ["part-1.md", "part-2.md", "part-3.md"] {
        let path = run.space.path().join(WORK).join(chapter).join(part);
        let source = fs::read_to_string(&path)?;
        fs::write(path, source.replace("level: part", &format!("level: {id}")))?;
    }
    Ok(())
}

#[test]
fn what_the_work_repeats_is_looked_for_in_the_types_she_added() -> Test {
    let run = opened()?;
    repeating_work(&run)?;
    of_a_type_of_hers(&run)?;
    let resources = run.engine.style_report(WORK, PART_2)?.resources;
    let phrase = resources.iter().find(|found| found.kind == "phrase");
    let parts = &phrase.ok_or("nothing repeats")?.parts;
    assert_eq!(parts.len(), 3);
    assert!(parts.iter().all(|part| part.label.starts_with("Trozo")));
    Ok(())
}

#[test]
fn style_5_the_tools_the_agents_read_answer_with_the_caps_the_dialect_and_the_rules() -> Test {
    let run = opened()?;
    run.engine
        .edit_style_caps(None, "- Prohibido: gasóleo\n- Dialecto: neutro")?;
    let style = ask(&run, "read_style", json!({"branch": PART_2}))?;
    assert_eq!(style["caps"]["dialogueDialect"], "neutro");
    assert_eq!(style["pastTheCaps"][0]["cap"], "forbidden");
    let bare = ask(&run, "read_style", json!({}))?;
    assert!(bare.get("pastTheCaps").is_none());

    run.engine.add_preference(&PreferenceEdit {
        rule: "Nada de reproches fuera de lugar".into(),
        scene: "intimidad".into(),
        before: "Siempre llegas tarde".into(),
        after: "Se quedó mirando la puerta".into(),
    })?;
    run.engine.add_preference(&PreferenceEdit {
        rule: "Diálogo que se entienda".into(),
        scene: String::new(),
        before: String::new(),
        after: String::new(),
    })?;
    run.engine.add_preference(&PreferenceEdit {
        rule: "Golpes cortos".into(),
        scene: "pelea".into(),
        before: String::new(),
        after: String::new(),
    })?;
    let rules = ask(&run, "read_preferences", json!({"scene": "Intimidad"}))?;
    let said: Vec<_> = rules["rules"].as_array().map_or_else(Vec::new, |all| {
        all.iter()
            .filter_map(|rule| rule["rule"].as_str())
            .collect()
    });
    assert_eq!(
        said,
        [
            "Nada de reproches fuera de lugar",
            "Diálogo que se entienda"
        ]
    );
    assert_eq!(rules["rules"][0]["after"], "Se quedó mirando la puerta");
    let every = ask(&run, "read_preferences", json!({}))?;
    assert_eq!(every["rules"].as_array().map(Vec::len), Some(3));
    Ok(())
}

fn teach(run: &Run, learning: &Learning) -> Test {
    let root = run.space.path().to_path_buf();
    let mut state = run.engine.state();
    learn(&mut state.store, &root, learning)?;
    Ok(())
}

fn cryptic() -> Learning {
    Learning {
        scene: String::new(),
        before: "Eso lo sabes.".into(),
        after: "Ya sabes lo que pasó con Marc.".into(),
        reason: "Diálogo críptico que no se entiende".into(),
        date: "2026-12-12".into(),
        origin: "Cierre de la parte 2".into(),
    }
}

#[test]
fn preferences_1_a_correction_becomes_a_proposal_the_author_accepts_or_discards() -> Test {
    let run = opened()?;
    teach(&run, &cryptic())?;
    teach(&run, &cryptic())?;
    let view = run.engine.preferences()?;
    assert!(
        view.rules.is_empty(),
        "a correction is never a rule on its own"
    );
    assert_eq!(
        view.proposals.len(),
        1,
        "the same correction is proposed once"
    );
    assert_eq!(view.proposals[0].after, "Ya sabes lo que pasó con Marc.");
    assert_eq!(view.scene_kinds[0], "intimidad");
    assert!(
        preferences_file(run.space.path()).is_empty(),
        "nothing waiting is written to the author's voice folder"
    );
    assert!(
        run.space
            .path()
            .join(".vivarium/preferences-proposals.md")
            .is_file()
    );
    let id = view.proposals[0].id.clone();
    let accepted = run
        .engine
        .decide_preference(&id, true, Some("conversación"))?;
    assert_eq!(accepted.rules.len(), 1);
    assert_eq!(accepted.rules[0].scene, "conversación");
    assert!(accepted.proposals.is_empty());
    assert!(!preferences_file(run.space.path()).contains("Estado: propuesta"));
    Ok(())
}

#[test]
fn preferences_3_a_like_correction_strengthens_the_rule_and_a_discard_leaves_it_alone() -> Test {
    let run = opened()?;
    teach(&run, &cryptic())?;
    let id = run.engine.preferences()?.proposals[0].id.clone();
    let rule = run.engine.decide_preference(&id, true, None)?.rules[0]
        .id
        .clone();
    let again = Learning {
        before: "Lo de siempre.".into(),
        after: "Lo que pasó con Marc en el muelle.".into(),
        reason: "Diálogo críptico, que se entienda".into(),
        ..cryptic()
    };
    teach(&run, &again)?;
    let waiting = run.engine.preferences()?.proposals;
    assert_eq!(waiting[0].strengthens.as_deref(), Some(rule.as_str()));
    let done = run.engine.decide_preference(&waiting[0].id, true, None)?;
    assert_eq!(done.rules.len(), 1);
    assert_eq!(done.rules[0].times, 2);
    assert_eq!(done.rules[0].more.len(), 1);
    Ok(())
}

#[test]
fn preferences_4_a_discarded_proposal_leaves_the_rules_alone() -> Test {
    let run = opened()?;
    teach(&run, &cryptic())?;
    let id = run.engine.preferences()?.proposals[0].id.clone();
    run.engine.decide_preference(&id, true, None)?;
    let other = Learning {
        before: "x".into(),
        after: "y".into(),
        reason: "Otra cosa sin relación".into(),
        ..cryptic()
    };
    teach(&run, &other)?;
    let last = run.engine.preferences()?.proposals[0].id.clone();
    let gone = run.engine.decide_preference(&last, false, None)?;
    assert!(gone.proposals.is_empty());
    assert_eq!(gone.rules.len(), 1);
    Ok(())
}

#[test]
fn preferences_2_only_an_edit_or_a_reason_teaches_something() -> Test {
    let run = opened()?;
    let proposal: CloseProposal = serde_json::from_value(json!({
        "id": "c1", "target": "where-we-are.md", "quote": "Iris dudó.", "replacement": "Iris vaciló un momento.",
        "edited": null, "status": "pending"
    }))?;
    let accept = |edited: Option<&str>| CloseDecision::Accept {
        edited: edited.map(str::to_owned),
    };
    let reject = |reason: Option<&str>| CloseDecision::Reject {
        reason: reason.map(str::to_owned),
    };
    let taught = |choice| run.engine.correction(&proposal, &choice, "part-2.md");
    assert!(taught(accept(None)).is_none());
    assert!(taught(accept(Some("Iris vaciló un momento."))).is_none());
    assert!(taught(reject(None)).is_none());
    assert!(taught(reject(Some("  "))).is_none());
    let edit = taught(accept(Some("Iris dudó un segundo.")));
    assert_eq!(
        edit.as_ref().map(|l| (l.before.as_str(), l.after.as_str())),
        Some(("Iris vaciló un momento.", "Iris dudó un segundo."))
    );
    let refusal = taught(reject(Some("Demasiado literario"))).ok_or("no learning")?;
    assert_eq!(
        (refusal.after.as_str(), refusal.reason.as_str()),
        ("Iris dudó.", "Demasiado literario")
    );
    Ok(())
}

#[test]
fn style_6_a_branch_that_is_not_one_of_the_works_is_refused() -> Test {
    let run = opened()?;
    let outside = run.space.path().join("secret.md");
    fs::write(&outside, "---\ntype: Part\n---\n\nNo debe leerse.\n")?;
    for id in [
        "../secret.md".to_owned(),
        "../../secret.md".to_owned(),
        outside.display().to_string(),
        "/etc/hosts".to_owned(),
        "branches/../../secret.md".to_owned(),
        "index.md".to_owned(),
    ] {
        assert!(run.engine.style_report(WORK, &id).is_err(), "{id}");
        let vivarium = lock(&run.engine.server).vivarium.clone().ok_or("no work")?;
        let answer = vivarium.try_tool(
            "read_style",
            json!({"branch": id})
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        assert_eq!(answer.is_error, Some(true), "{id}");
        assert!(!text(&answer).contains("No debe leerse"));
    }
    assert!(run.engine.style_caps().is_ok());
    assert!(
        run.engine
            .edit_style_caps(Some("../x"), "- Frase media: 3")
            .is_err()
    );
    Ok(())
}

#[test]
fn the_style_report_of_a_part_reads_each_file_once() -> Test {
    let run = opened()?;
    let work = fs::canonicalize(run.space.path())?.join(WORK);

    let (report, read) = reads::under(&work, || run.engine.style_report(WORK, PART_2));

    report?;
    let again: Vec<_> = read.iter().filter(|(_, times)| *times > 1).collect();
    assert!(again.is_empty(), "{again:?}");
    Ok(())
}
