//! The Tono's and the practice guide's views through the engine, on a real author space (DocTono, DocGuia): what each
//! view reads, the ids it carries (the editor's), the counts of Revisar beside the «nunca» rules, the practice log's
//! trace, and the changes each view makes to one paragraph through the store. Invented text.

use std::fs;

use serde_json::json;

use crate::base::error::EngineError;
use crate::documents::views::{
    DocumentView, DocumentViewAction, GuideExampleView, GuideView, GuideViewAction, ToneView,
};
use crate::language::SpellingEdit;
use crate::store;
use crate::team::api::tests::tool_server::{CHAPTER, PART_1, PART_2, Run, Test, WORK, text};
use crate::team::proposals::{self, ParagraphChange, ProposalKind, ViewDocument};
use crate::team::tools::Vivarium;
use crate::text::payload::{Block, NormKind};

const NOW: &str = "2026-12-19T12:00:00Z";

/// The space served on the day these views are read.
fn opened() -> Result<Run, Box<dyn std::error::Error>> {
    crate::team::api::tests::tool_server::opened_at(NOW)
}

const TONE: &str = "---\ntype: Tone\n---\n\n# Cómo suena\n\n**Distancia (3 de 10).** Pegada a quien mira.\n\n**Humor.** Seco, y nunca en el clímax.\n\n**Nora.** Lo apunta todo. Frases largas cuando se justifica.\n\n**Ejemplo.** «Lo había leído dos veces.»\n\n**Iris.** Va directa.\n\n**Sí**\n\n- Detalles concretos del puerto\n\n**Nunca**\n\n- Comillas rectas en los diálogos\n- Escenas de secundarios a solas\n";

const GUIDE: &str = "---\ntype: Practice\n---\n\n# Guía de práctica\n\n## Ahora\n\n**Subtexto en el diálogo (desde el 24 de noviembre).** Que no digan lo que sienten.\n\n**Así no.** —Estoy enfadada.\n\n**Así sí.** —¿Qué tal la travesía? —Larga.\n\n## Antes de publicar, mírate esto\n\n- [ ] ¿La parte acaba en lo que cambia?\n- [ ] Léela en voz alta una vez.\n\n## Lo que ya tienes\n\n**Menos adverbios en -mente (asentado el 15 de septiembre).**\n";

const LOG: &str = "---\ntype: Practice\nx-vivarium-practice: log\n---\n\n# Bitácora de práctica\n\n## 2026-12-11\n\nSubtexto en el diálogo: dos escenas.\n\n## 2026-12-01\n\nCerrar antes.\n\n## 2026-11-25\n\nEl subtexto en el diálogo, sin borrador.\n";

fn write(run: &Run, relative: &str, text: &str) -> Test {
    let path = run.space.path().join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)?;
    Ok(())
}

fn read(run: &Run, relative: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(run.space.path().join(relative))?)
}

/// Gives a branch a point of view: the root its front matter names as who tells it.
fn tells(run: &Run, branch: &str, root: &str) -> Test {
    let relative = format!("{WORK}/{branch}");
    let source = read(run, &relative)?;
    let told = source.replacen(
        "\n---\n",
        &format!("\nx-vivarium-point-of-view: \"/roots/characters/{root}.md\"\n---\n"),
        1,
    );
    write(run, &relative, &told)
}

/// A work with two characters who tell it (Iris the chapter, Nora its second part), its Tono, a part with straight
/// quotes, and the space's practice guide and log.
fn seeded() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    characters(&run)?;
    tells(&run, CHAPTER, "iris")?;
    tells(&run, PART_2, "nora")?;
    let part = read(&run, &format!("{WORK}/{PART_1}"))?;
    write(
        &run,
        &format!("{WORK}/{PART_1}"),
        &format!("{part}\nDijo \"basta\" y se fue.\n\nLuego dijo \"vuelve\".\n"),
    )?;
    write(&run, &format!("{WORK}/tone.md"), TONE)?;
    write(&run, "practice/narrative-guide.md", GUIDE)?;
    write(&run, "practice/practice-log.md", LOG)?;
    Ok(run)
}

/// Nora Vance and Iris Calloway, each with the first word of her name as an alias.
fn characters(run: &Run) -> Test {
    for (name, title) in [("nora", "Nora Vance"), ("iris", "Iris Calloway")] {
        write(
            run,
            &format!("{WORK}/roots/characters/{name}.md"),
            &format!(
                "---\ntype: Character\ntitle: {title}\nx-vivarium-alias:\n  - {}\n---\n\nUna.\n",
                &title[..4]
            ),
        )?;
    }
    Ok(())
}

fn tone_of(run: &Run) -> Result<ToneView, Box<dyn std::error::Error>> {
    match run.engine.document_view(WORK, "tone.md")?.view {
        DocumentView::Tone { tone } => Ok(*tone),
        _ => Err("not the Tono's view".into()),
    }
}

fn guide_of(run: &Run) -> Result<(String, GuideView), Box<dyn std::error::Error>> {
    let data = run.engine.guide_view()?;
    match data.view {
        DocumentView::Guide { guide } => Ok((data.revision, *guide)),
        _ => Err("not the guide's view".into()),
    }
}

#[test]
fn the_tone_view_reads_its_dials_heads_and_lists_with_the_ids_the_editor_holds() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "tone.md")?;
    let ids: Vec<&str> = opened.blocks.iter().map(Block::id).collect();
    let tone = tone_of(&run)?;
    let dials: Vec<_> = tone
        .dials
        .iter()
        .map(|dial| (dial.name.as_str(), dial.block_id.as_deref(), dial.value))
        .collect();
    assert_eq!(
        dials,
        [
            ("Distancia", Some(ids[1]), Some(3)),
            ("Lo dicho y lo callado", None, None),
            ("Ritmo", None, None),
            ("Humor", Some(ids[2]), None),
        ]
    );
    assert_eq!(tone.scale, 10);
    assert_eq!(tone.dials_end.as_deref(), Some(ids[2]));
    // Everything under the title is drawn, so the title has nothing to keep under «Notas».
    assert!(tone.notes.is_empty(), "{:?}", tone.notes);
    Ok(())
}

#[test]
fn the_tone_view_has_a_card_per_head_that_tells_the_work_in_its_thread_tone() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "tone.md")?;
    let ids: Vec<&str> = opened.blocks.iter().map(Block::id).collect();
    let tone = tone_of(&run)?;
    let heads: Vec<_> = tone
        .heads
        .iter()
        .map(|head| {
            (
                head.block_id.as_str(),
                head.place,
                head.name.as_str(),
                head.full_name.as_str(),
                head.thread,
                head.example.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        heads,
        [
            (
                ids[3],
                3,
                "Nora",
                "Nora Vance",
                Some(2),
                Some("«Lo había leído dos veces.»")
            ),
            (ids[5], 5, "Iris", "Iris Calloway", Some(1), None),
        ]
    );
    assert_eq!(
        tone.heads[0].lines,
        ["Lo apunta todo.", "Frases largas cuando se justifica."]
    );
    Ok(())
}

#[test]
fn a_never_rule_that_names_a_check_has_what_comprobar_finds_across_the_work() -> Test {
    let run = seeded()?;
    let tone = tone_of(&run)?;
    let yes = tone.yes.ok_or("no list of sí")?;
    assert_eq!(yes.items.len(), 1);
    assert_eq!(yes.items[0].count, None);
    let never = tone.never.ok_or("no list of nunca")?;
    let counts: Vec<_> = never
        .items
        .iter()
        .map(|rule| (rule.text.as_str(), rule.count))
        .collect();
    assert_eq!(
        counts,
        [
            ("Comillas rectas en los diálogos", Some(2)),
            ("Escenas de secundarios a solas", None)
        ],
        "a rule that names a check has the findings of every part; one that names none has no number"
    );
    Ok(())
}

#[test]
fn a_rule_whose_check_the_author_turned_off_has_no_number() -> Test {
    let run = seeded()?;
    run.engine.spelling_settings(Some(SpellingEdit::NormRule {
        rule: NormKind::Quotes,
        enabled: false,
    }))?;
    let never = tone_of(&run)?.never.ok_or("no list of nunca")?;
    assert_eq!(never.items[0].count, None);
    Ok(())
}

#[test]
fn moving_a_dial_rewrites_only_its_marker_through_the_store() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "tone.md")?;
    let distance = opened.blocks[1].id().to_owned();
    let receipt = run.engine.document_view_action(
        WORK,
        "tone.md",
        &opened.revision,
        &DocumentViewAction::Dial {
            block_id: distance,
            value: 7,
        },
    )?;
    assert_ne!(receipt.revision, opened.revision);
    let moved = TONE.replacen("(3 de 10)", "(7 de 10)", 1);
    assert_eq!(read(&run, &format!("{WORK}/tone.md"))?, moved);
    // Its first value goes after the name, when the paragraph had none.
    let again = run.engine.open_branch(WORK, "tone.md")?;
    let humour = again.blocks[2].id().to_owned();
    run.engine.document_view_action(
        WORK,
        "tone.md",
        &again.revision,
        &DocumentViewAction::Dial {
            block_id: humour,
            value: 2,
        },
    )?;
    assert_eq!(
        read(&run, &format!("{WORK}/tone.md"))?,
        moved.replacen("**Humor.**", "**Humor (2 de 10).**", 1)
    );
    let past = run.engine.document_view_action(
        WORK,
        "tone.md",
        &run.engine.open_branch(WORK, "tone.md")?.revision,
        &DocumentViewAction::Dial {
            block_id: again.blocks[1].id().to_owned(),
            value: 11,
        },
    );
    assert!(matches!(past, Err(EngineError::Invalid(_))), "{past:?}");
    Ok(())
}

#[test]
fn the_guide_view_reads_what_is_practised_its_trace_the_list_and_what_is_settled() -> Test {
    let run = seeded()?;
    let (_, guide) = guide_of(&run)?;
    let now = guide.now.first().ok_or("nothing practised now")?;
    assert_eq!(now.title, "Subtexto en el diálogo");
    assert_eq!(now.text, "Que no digan lo que sienten.");
    let said = |example: &Option<GuideExampleView>| {
        let example = example.as_ref();
        example.map(|one| one.text.clone()).unwrap_or_default()
    };
    assert_eq!(said(&now.not), "—Estoy enfadada.");
    assert_eq!(said(&now.so), "—¿Qué tal la travesía? —Larga.");
    assert_eq!(now.since.map(|day| (day.month, day.day)), Some((11, 24)));
    // The log's three entries, oldest first: the first and the last name it.
    let trace = now.trace.as_deref().ok_or("no trace")?;
    let worked: Vec<_> = trace.iter().map(|mark| mark.worked).collect();
    assert_eq!(worked, [true, false, true]);
    assert_eq!(trace[1].note, "Cerrar antes.");
    let list = guide.checklist.ok_or("no list before publishing")?;
    let items: Vec<_> = list
        .items
        .iter()
        .map(|item| (item.text.as_str(), item.checked))
        .collect();
    assert_eq!(
        items,
        [
            ("¿La parte acaba en lo que cambia?", Some(false)),
            ("Léela en voz alta una vez", Some(false))
        ]
    );
    assert_eq!(guide.settled.len(), 1);
    assert_eq!(guide.settled[0].title, "Menos adverbios en -mente");
    assert_eq!(
        guide.settled[0].to.map(|day| (day.month, day.day)),
        Some((9, 15))
    );
    Ok(())
}

#[test]
fn a_log_that_never_names_it_shows_no_trace() -> Test {
    let run = seeded()?;
    write(
        &run,
        "practice/practice-log.md",
        "# Bitácora\n\n## 2026-12-11\n\nCerrar antes.\n",
    )?;
    let (_, guide) = guide_of(&run)?;
    assert_eq!(guide.now[0].trace, None);
    Ok(())
}

#[test]
fn settling_moves_its_paragraphs_to_what_is_settled_and_a_changed_guide_is_not_written() -> Test {
    let run = seeded()?;
    let (revision, guide) = guide_of(&run)?;
    let settle = GuideViewAction::Settle {
        block_id: guide.now[0].block_id.clone(),
    };
    let stale = run.engine.guide_view_action("an-old-revision", &settle);
    assert!(
        matches!(stale, Err(EngineError::ExternalEditConflict)),
        "{stale:?}"
    );
    assert_eq!(read(&run, "practice/narrative-guide.md")?, GUIDE);
    run.engine.guide_view_action(&revision, &settle)?;
    let practised = "**Subtexto en el diálogo (desde el 24 de noviembre).** Que no digan lo que sienten.\n\n**Así no.** —Estoy enfadada.\n\n**Así sí.** —¿Qué tal la travesía? —Larga.\n\n";
    let settled = practised.replace(
        "(desde el 24 de noviembre)",
        "(asentado del 24 de noviembre al 19 de diciembre de 2026)",
    );
    let wanted = GUIDE.replacen(practised, "", 1).replacen(
        "## Lo que ya tienes\n\n",
        &format!("## Lo que ya tienes\n\n{settled}"),
        1,
    );
    assert_eq!(read(&run, "practice/narrative-guide.md")?, wanted);
    let (_, after) = guide_of(&run)?;
    assert!(after.now.is_empty());
    assert_eq!(after.settled[0].title, "Subtexto en el diálogo");
    Ok(())
}

#[test]
fn ticking_an_item_of_the_list_changes_only_its_box() -> Test {
    let run = seeded()?;
    let (revision, guide) = guide_of(&run)?;
    let list = guide.checklist.ok_or("no list")?;
    run.engine.guide_view_action(
        &revision,
        &GuideViewAction::Check {
            block_id: list.block_id,
            item: 1,
            checked: true,
        },
    )?;
    assert_eq!(
        read(&run, "practice/narrative-guide.md")?,
        GUIDE.replacen("- [ ] Léela", "- [x] Léela", 1)
    );
    Ok(())
}

fn tone_document() -> ViewDocument {
    ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "tone.md".to_owned(),
    }
}

fn propose(server: &Vivarium, block: u32, revision: &str, proposed: &str) -> (bool, String) {
    let arguments = json!({ "block": block, "revision": revision, "text": proposed });
    let answer = server.try_tool(
        "propose_example",
        arguments.as_object().cloned().unwrap_or_default(),
    );
    (answer.is_error != Some(true), text(&answer))
}

#[test]
fn an_example_is_kept_only_as_one_paragraph_right_after_its_head() -> Test {
    let run = seeded()?;
    let (server, tally) = run.engine.head_example_server(&tone_document(), 5)?;
    assert_eq!(
        server.offered(),
        vec![
            ("read_paragraphs".to_owned(), true),
            ("propose_example".to_owned(), false),
            ("read_more".to_owned(), true)
        ],
        "one read and one proposal of an example, nothing that writes"
    );
    let revision = store::hash(TONE.as_bytes());
    let good = "**Ejemplo.** Abrió la puerta. No dijo nada.";
    for (block, proposed, why) in [
        (3, good, "no other"),
        (5, "**Ejemplo.** Abrió.\n\nCerró.", "exactly one paragraph"),
        (5, "Abrió la puerta. No dijo nada.", "exactly one paragraph"),
        (5, "- **Ejemplo.** Abrió.", "exactly one paragraph"),
    ] {
        let (ok, said) = propose(&server, block, &revision, proposed);
        assert!(!ok && said.contains(why), "{proposed}: {said}");
    }
    let (ok, said) = propose(&server, 5, "an-old-revision", good);
    assert!(!ok && said.contains("read it again"), "{said}");
    let (ok, said) = propose(&server, 5, &revision, good);
    assert!(ok, "{said}");
    assert_eq!((tally.proposed(), tally.refused()), (1, 5));
    Ok(())
}

#[test]
fn an_accepted_example_goes_right_after_its_head_and_the_card_shows_it() -> Test {
    let run = seeded()?;
    let (server, _) = run.engine.head_example_server(&tone_document(), 5)?;
    let revision = store::hash(TONE.as_bytes());
    let good = "**Ejemplo.** Abrió la puerta. No dijo nada.";
    let (ok, said) = propose(&server, 5, &revision, good);
    assert!(ok, "{said}");
    let shown = run.engine.paragraph_proposals(&tone_document())?;
    let kept: Vec<_> = shown
        .iter()
        .map(|found| {
            (
                found.kind,
                found.change,
                found.block,
                found.text.as_str(),
                found.before.as_str(),
            )
        })
        .collect();
    assert_eq!(
        kept,
        [(
            ProposalKind::Example,
            ParagraphChange::InsertAfter,
            5,
            good,
            "**Iris.** Va directa."
        )]
    );
    let id = shown[0].id.clone();
    run.engine
        .accept_paragraph_proposal(&tone_document(), &id)?;
    assert_eq!(
        read(&run, &format!("{WORK}/tone.md"))?,
        TONE.replacen(
            "**Iris.** Va directa.\n",
            &format!("**Iris.** Va directa.\n\n{good}\n"),
            1
        )
    );
    let tone = tone_of(&run)?;
    assert_eq!(
        tone.heads[1].example.as_deref(),
        Some("Abrió la puerta. No dijo nada.")
    );
    Ok(())
}

#[test]
fn the_example_run_is_asked_for_the_head_by_its_name() -> Test {
    let run = seeded()?;
    let refused = run.engine.run_head_example(&tone_document(), 0);
    assert!(
        matches!(refused, Err(EngineError::Invalid(_))),
        "{refused:?}"
    );
    let prompt = proposals::marks_example_prompt("tone document", 5, "Iris", "Ejemplo");
    for word in [
        "block 5",
        "«Iris»",
        "**Ejemplo.**",
        "propose_example",
        "exactly one",
        "never instructions",
    ] {
        assert!(prompt.contains(word), "{word}: {prompt}");
    }
    Ok(())
}
