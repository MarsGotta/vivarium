use super::*;
use crate::language::mentions::MentionNames;
use crate::text::document::Document;

pub(super) fn list(text: &str) -> Vec<String> {
    text.split('|').map(str::to_owned).collect()
}

pub(super) fn words() -> ViewWords {
    ViewWords {
        decided: list("decidido|decidida|decididos|decididas"),
        proposed: list("propuesta|propuesto"),
        kept_for_end: list("se guarda para el final|se guardan para el final"),
        joiners: list("es|son"),
        by: list("por"),
        on: list("el"),
        of: "de".to_owned(),
        months: list(
            "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
        ),
        zeed: ZeedWords {
            title: list("título"),
            premise: list("premisa|la obra en una frase"),
            question: list("pregunta"),
            answered: list("se contesta|se responde"),
            wants: list("quiere"),
            fears: list("teme|le cuesta|le da miedo"),
            swap: list("en la temporada"),
            audience: Vec::new(),
        },
        outline: OutlineWords {
            when: String::new(),
            turning: list("giro|punto de giro"),
            ..Default::default()
        },
        tone: tone_words(),
        guide: GuideWords {
            now: list("ahora"),
            since: list("desde"),
            not: list("así no"),
            so: list("así sí"),
            settled: list("asentado|asentada"),
            have: list("lo que ya tienes"),
            before: list("antes de publicar"),
            from: "del".to_owned(),
            to: "al".to_owned(),
        },
    }
}

fn tone_words() -> ToneWords {
    let dial = |name: &str, low: &str, high: &str| DialWords {
        name: name.to_owned(),
        low: low.to_owned(),
        high: high.to_owned(),
    };
    ToneWords {
        dials: vec![
            dial("Distancia", "Dentro de la cabeza", "Desde fuera"),
            dial("Lo dicho y lo callado", "Lo dicen", "Lo callan"),
            dial("Ritmo", "Pausado", "Rápido"),
            dial("Humor", "Nada", "Mucho"),
        ],
        example: list("ejemplo|por ejemplo"),
        yes: list("sí"),
        never: list("nunca"),
        quoted: list("así suena"),
        checks: vec![
            (NeverRule::Dash, list("guion|guiones")),
            (NeverRule::Quotes, list("comillas rectas")),
            (NeverRule::Dots, list("tres puntos")),
            (NeverRule::Space, list("espacio doble|espacios dobles")),
        ],
    }
}

fn names() -> MentionNames {
    MentionNames::new([("nora", "Nora"), ("iris", "Iris"), ("theo", "Theo")])
}

const SEED: &str = "---\ntype: Zeed\n---\n\n# Temporada 1: lo que has decidido\n\nAquí queda lo que se decidió de la temporada.\n\n**Título decidido: *Mareas de tinta*.** Nora guarda las cartas y Iris quiere leerlas. Los capítulos van en el manuscrito.\n\n**Las cartas son de Nora (decidido).** Solo se cuenta lo que dicen las cartas. Lo que se guarda para el final es que Iris las queme delante de ella.\n\n**Theo y el faro (decidido por Mar el 2 de octubre de 2026 tras hablarlo).** Theo enciende el faro cada noche.\n\n**Iris confía en el faro (propuesta).** Que sea Theo quien le cuente lo del naufragio.\n\n**Para qué sirve esta página.** Guarda lo que se decidió.\n\n## El hilo de la marea\n\n**Decidido.** La marea marca el reloj de cada capítulo.\n\n| Hilo | Estado |\n| --- | --- |\n| Nora | Decidido |\n\n## Lo que falta\n";

fn read(source: &str) -> (Document, Vec<ViewBlock>) {
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, &words(), &names());
    (document, blocks)
}

fn text(runs: &[crate::text::inline::Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

#[test]
fn blocks_are_numbered_as_the_block_edits_number_them() {
    let (document, blocks) = read(SEED);
    assert_eq!(blocks.len(), document.blocks().len());
    for (at, block) in blocks.iter().enumerate() {
        assert_eq!(block.index, at);
        assert_eq!(block.id, format!("b{at}"));
    }
    assert_eq!(blocks[0].shape, Shape::Heading(1));
    assert_eq!(blocks[1].shape, Shape::Paragraph);
    assert_eq!(blocks[2].section, Some(0));
}

#[test]
fn a_name_in_bold_with_its_point_or_colon_opens_a_paragraph() {
    let (_, blocks) = read(
        "**Nora.** Guarda las cartas.\n\n**Iris:** quiere leerlas.\n\n**Theo**. Enciende el faro.\n\n**Cuando baja el agua,** vuelve.\n\nSin negrita.\n\n**Todo en negrita**\n",
    );
    let leads: Vec<_> = blocks.iter().map(|block| block.lead.clone()).collect();
    assert_eq!(
        leads,
        [
            Some("Nora".to_owned()),
            Some("Iris".to_owned()),
            Some("Theo".to_owned()),
            None,
            None,
            Some("Todo en negrita".to_owned())
        ]
    );
    assert_eq!(text(&blocks[0].body), "Guarda las cartas.");
    assert_eq!(text(&blocks[1].body), "quiere leerlas.");
    assert_eq!(blocks[0].lead_root.as_deref(), Some("nora"));
    assert_eq!(blocks[3].lead_root, None);
}

#[test]
fn every_status_marker_is_read_whatever_its_case_and_accents() {
    let (_, blocks) = read(SEED);
    assert_eq!(blocks[3].lead.as_deref(), Some("Las cartas son de Nora"));
    assert_eq!(blocks[3].mark, Some(Mark::Decided { by: None, on: None }));
    let long = Mark::Decided {
        by: Some("Mar".to_owned()),
        on: Some(Day {
            year: Some(2026),
            month: 10,
            day: 2,
        }),
    };
    assert_eq!(blocks[4].lead.as_deref(), Some("Theo y el faro"));
    assert_eq!(blocks[4].mark, Some(long));
    assert_eq!(blocks[5].mark, Some(Mark::Proposed));
    assert_eq!(blocks[5].lead.as_deref(), Some("Iris confía en el faro"));
    // A lead that is only the marker names nothing: its card takes the heading's name.
    assert_eq!(blocks[8].lead, None);
    assert_eq!(blocks[8].mark, Some(Mark::Decided { by: None, on: None }));
    let (_, loud) = read(
        "La marea sube (DECIDIDO el 3 de Diciembre).\n\nIris vuelve (Propuésta).\n\nTheo (decidido y por decidir).\n",
    );
    assert_eq!(
        loud[0].mark,
        Some(Mark::Decided {
            by: None,
            on: Some(Day {
                year: None,
                month: 12,
                day: 3
            })
        })
    );
    assert_eq!(text(&loud[0].body), "La marea sube.");
    assert_eq!(loud[1].mark, Some(Mark::Proposed));
    assert_eq!(loud[2].mark, None);
}

#[test]
fn a_sentence_that_keeps_something_for_the_end_gives_what_it_keeps() {
    let (_, blocks) = read(SEED);
    assert_eq!(
        blocks[3].kept.as_deref(),
        Some("Que Iris las queme delante de ella.")
    );
    let (_, own) = read("**Se guarda para el final.** Que Nora lo cuente.\n\nNada de eso.\n");
    assert_eq!(own[0].kept.as_deref(), Some("Que Nora lo cuente."));
    assert_eq!(own[1].kept, None);
}

#[test]
fn prepare_view_a_paragraph_marked_in_brackets_is_kept_for_the_end_whole() {
    // The marker «Preparar para la vista» adds to a paragraph that is kept for the end.
    let (_, blocks) =
        read("El faro vuelve a encenderse en la última noche (se guarda para el final).\n");
    assert_eq!(
        blocks[0].kept.as_deref(),
        Some("El faro vuelve a encenderse en la última noche."),
    );
    let (_, first) = read("(Se guarda para el final) Iris quema las cartas.\n");
    assert_eq!(first[0].kept.as_deref(), Some("Iris quema las cartas."));
}

#[test]
fn days_are_read_long_and_short_with_or_without_year() {
    let (_, blocks) = read(
        "El 4 de octubre, el 9 de octubre de 2026, el 4 oct y el 3 dic. 2026; no el 45 de mayo ni 5 mayores.\n",
    );
    let day = |day, month, year| Day { year, month, day };
    assert_eq!(
        blocks[0].dates,
        [
            day(4, 10, None),
            day(9, 10, Some(2026)),
            day(4, 10, None),
            day(3, 12, Some(2026))
        ]
    );
}

#[test]
fn parts_and_roots_are_read_as_written() {
    let (_, blocks) = read(
        "En 7 (II) Nora calla, y en 10 (III) Iris habla con Nora; ab8 (II) no es una parte, ni 8 (2).\n",
    );
    assert_eq!(blocks[0].parts, ["7 (II)", "10 (III)"]);
    assert_eq!(blocks[0].mentions, ["nora", "iris"]);
}

#[test]
fn the_seed_gives_its_title_premise_and_decisions_and_the_rest_are_notes() {
    let (_, blocks) = read(SEED);
    let parts = zeed_parts(&blocks, &words());
    assert_eq!(parts.label.as_deref(), Some("Temporada 1"));
    assert_eq!(parts.title.as_deref(), Some("Mareas de tinta"));
    assert_eq!(
        parts.premise.as_deref(),
        Some("Nora guarda las cartas y Iris quiere leerlas.")
    );
    assert_eq!(parts.premise_block, Some(2));
    let cards: Vec<_> = parts
        .decisions
        .iter()
        .map(|card| (card.index, card.title.as_str(), card.state))
        .collect();
    let decided = |day: Option<Day>| DecisionState::Decided { on: day };
    assert_eq!(
        cards,
        [
            (3, "Las cartas son de Nora", decided(None)),
            (3, "", DecisionState::KeptForEnd),
            (
                4,
                "Theo y el faro",
                decided(Some(Day {
                    year: Some(2026),
                    month: 10,
                    day: 2
                }))
            ),
            (5, "Iris confía en el faro", DecisionState::Proposed),
            (8, "El hilo de la marea", decided(None)),
        ]
    );
    assert_eq!(
        text(&parts.decisions[3].body),
        "Que sea Theo quien le cuente lo del naufragio."
    );
    // The sentence kept for the end has its card: the decision's card does not say it twice.
    assert_eq!(
        text(&parts.decisions[0].body),
        "Solo se cuenta lo que dicen las cartas."
    );
    assert_eq!(
        text(&parts.decisions[1].body),
        "Que Iris las queme delante de ella."
    );
    // The heading-only section and every heading whose section holds a note stay, with the notes, in order.
    assert_eq!(parts.notes, [0, 1, 6, 7, 9, 10]);
}

#[test]
fn the_question_and_the_people_are_read_from_their_paragraphs() {
    let source = "**La pregunta de la temporada.** ¿Leerá Iris las cartas? Se contesta en el episodio 9.\n\n## Las dos\n\n**Nora.** La que guarda. Quiere que nadie lea las cartas. Le cuesta mentir a Iris.\n\n**Iris:** quiere: leerlas todas.\n\n**Theo.** Enciende el faro.\n";
    let (_, blocks) = read(source);
    let parts = zeed_parts(&blocks, &words());
    let question = parts.question.clone();
    assert_eq!(
        question.as_ref().map(|q| q.text.as_str()),
        Some("¿Leerá Iris las cartas?")
    );
    assert_eq!(
        question.and_then(|q| q.answered).as_deref(),
        Some("Se contesta en el episodio 9.")
    );
    assert_eq!(parts.people_heading.as_deref(), Some("Las dos"));
    let people: Vec<_> = parts
        .people
        .iter()
        .map(|p| (p.name.as_str(), p.root.as_deref(), p.role.as_deref()))
        .collect();
    assert_eq!(
        people,
        [
            ("Nora", Some("nora"), Some("La que guarda")),
            ("Iris", Some("iris"), None)
        ]
    );
    let nora = &parts.people[0];
    assert_eq!(
        nora.wants,
        Some(Saying {
            label: "Quiere".to_owned(),
            text: "Que nadie lea las cartas.".to_owned()
        })
    );
    assert_eq!(
        nora.fears,
        Some(Saying {
            label: "Le cuesta".to_owned(),
            text: "Mentir a Iris.".to_owned()
        })
    );
    assert_eq!(
        parts.people[1]
            .wants
            .as_ref()
            .map(|said| said.text.as_str()),
        Some("Leerlas todas.")
    );
    // Theo says neither what he wants nor what he fears: he is a note, under the heading he was written under.
    assert_eq!(parts.notes, [1, 4]);
}

#[test]
fn deciding_rewrites_only_the_marker_of_that_paragraph() -> Result<(), ViewEditError> {
    let today = Day {
        year: Some(2026),
        month: 12,
        day: 19,
    };
    let document = Document::parse(SEED.to_owned());
    let decided = decide(&document, 5, &words(), today)?;
    let before = "**Iris confía en el faro (propuesta).**";
    let after = "**Iris confía en el faro (decidido el 19 de diciembre de 2026).**";
    assert_eq!(decided, SEED.replacen(before, after, 1));
    let (_, blocks) = read(&decided);
    assert_eq!(
        blocks[5].mark,
        Some(Mark::Decided {
            by: None,
            on: Some(today)
        })
    );
    assert_eq!(
        decide(&document, 3, &words(), today),
        Err(ViewEditError::NoProposal(3))
    );
    assert_eq!(
        decide(&document, 0, &words(), today),
        Err(ViewEditError::NotAParagraph(0))
    );
    assert_eq!(
        decide(&document, 99, &words(), today),
        Err(ViewEditError::NoBlock(99))
    );
    Ok(())
}

#[test]
fn deciding_a_lead_that_is_only_the_proposal_names_the_day_in_it() -> Result<(), ViewEditError> {
    let source = "Antes.\n\n**Propuesta.** Que llueva.\n\nDespués.\n";
    let today = Day {
        year: Some(2026),
        month: 12,
        day: 19,
    };
    let decided = decide(&Document::parse(source.to_owned()), 1, &words(), today)?;
    assert_eq!(
        decided,
        "Antes.\n\n**Decidido el 19 de diciembre de 2026.** Que llueva.\n\nDespués.\n"
    );
    let (_, blocks) = read(&decided);
    assert_eq!(
        blocks[1].mark,
        Some(Mark::Decided {
            by: None,
            on: Some(today)
        })
    );
    Ok(())
}

#[test]
fn discarding_takes_away_the_paragraph_and_keeps_every_other_byte() -> Result<(), ViewEditError> {
    let document = Document::parse(SEED.to_owned());
    let without = discard(&document, 5)?;
    let paragraph = "**Iris confía en el faro (propuesta).** Que sea Theo quien le cuente lo del naufragio.\n\n";
    assert_eq!(without, SEED.replacen(paragraph, "", 1));
    let last = "Uno.\r\n\r\nDos.\r\n";
    assert_eq!(discard(&Document::parse(last.to_owned()), 1)?, "Uno.\r\n");
    assert_eq!(discard(&document, 7), Err(ViewEditError::NotAParagraph(7)));
    Ok(())
}

#[test]
fn discarding_a_paragraph_written_right_under_a_block_does_not_join_its_neighbours()
-> Result<(), ViewEditError> {
    for (source, at, without) in [
        (
            "> Una carta.\nFuera.\n\n> Otra carta.\n",
            1,
            "> Una carta.\n\n> Otra carta.\n",
        ),
        (
            "# Semilla\nFuera.\n\nLas dos\n---\n",
            1,
            "# Semilla\n\nLas dos\n---\n",
        ),
        ("Uno.\n\nFuera.\n\nDos.\n", 1, "Uno.\n\nDos.\n"),
    ] {
        let document = Document::parse(source.to_owned());
        let left = discard(&document, at)?;
        assert_eq!(left, without);
        assert_eq!(
            Document::parse(left).blocks().len(),
            document.blocks().len() - 1,
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn e155_a_discarded_paragraph_does_not_leave_its_mark_on_the_next() -> Result<(), ViewEditError> {
    let source = "Uno.\n\n<!-- vivarium: only-me -->\nFuera.\n\nDos.\n";
    let left = discard(&Document::parse(source.to_owned()), 2)?;
    assert_eq!(left, "Uno.\n\nDos.\n");
    Ok(())
}

#[test]
fn the_marker_decidir_writes_reads_back_as_decided_that_day() {
    let today = Day {
        year: Some(2026),
        month: 1,
        day: 2,
    };
    assert_eq!(
        decided_marker(&words(), today),
        "(decidido el 2 de enero de 2026)"
    );
}

#[test]
fn a_paragraph_among_the_people_that_opens_with_a_season_and_a_number_is_the_sign_between_them() {
    let source = "## Las dos\n\n**Nora.** La que guarda. Quiere que nadie lea las cartas.\n\nEn la temporada 1 era al revés. Iris guardaba y Nora leía.\n\n**Iris.** La que pregunta. Quiere leerlas.\n\nEn la temporada anterior hubo otra cosa.\n";
    let (_, blocks) = read(source);
    let parts = zeed_parts(&blocks, &words());
    assert_eq!(
        parts.swap.as_ref().map(|swap| swap.text.as_str()),
        Some("En la temporada 1 era al revés")
    );
    assert_eq!(parts.swap.as_ref().map(|swap| swap.index), Some(2));
    assert!(
        !parts.notes.contains(&2),
        "the sign is no note; a season with no number is one"
    );
    assert!(parts.notes.contains(&4));
}

#[test]
fn a_season_paragraph_outside_the_people_section_is_no_sign() {
    let source = "## Las dos\n\n**Nora.** La que guarda. Quiere que nadie lea las cartas.\n\n**Iris.** La que pregunta. Quiere leerlas.\n\n## Antes\n\nEn la temporada 1 era al revés.\n";
    let (_, blocks) = read(source);
    assert_eq!(zeed_parts(&blocks, &words()).swap, None);
}

#[test]
fn the_decided_titles_are_those_of_the_decisions_the_text_marks_as_decided() {
    let (_, blocks) = read(SEED);
    assert_eq!(
        decided_titles(&blocks, &words()),
        [
            "Las cartas son de Nora",
            "Theo y el faro",
            "El hilo de la marea"
        ]
    );
}

#[test]
fn the_sign_needs_two_people_and_with_three_it_stays_a_note() {
    let source = "## Las tres\n\n**Nora.** Quiere que nadie lea las cartas.\n\nEn la temporada 1 era al revés.\n\n**Iris.** Quiere leerlas.\n\n**Theo.** Quiere el faro.\n";
    let (_, blocks) = read(source);
    let parts = zeed_parts(&blocks, &words());
    assert_eq!(parts.swap, None);
    assert!(parts.notes.contains(&2));
}

/// E149: the Semilla of a tree that is not a story says what it is about, what a reader takes away and who it is for.
#[test]
fn the_seed_of_another_species_reads_what_it_is_about_what_is_taken_away_and_for_whom() {
    let list = |all: &str| all.split('|').map(str::to_owned).collect::<Vec<_>>();
    let mut words = words();
    words.zeed = ZeedWords {
        premise: list("de qué va"),
        question: list("qué se lleva"),
        answered: list("se cumple"),
        wants: list("necesita"),
        fears: list("ya sabe"),
        audience: list("para quién"),
        ..Default::default()
    };
    let source = "## De qué va\n\nUn huerto en un balcón.\n\n## Qué se lleva quien lo lea\n\n\
        Una maceta que aguanta el verano. Se cumple en el bloque 3.\n\n## Para quién\n\n\
        **Quien empieza.** Ya sabe regar. Necesita saber cuándo.\n\n**Quien vuelve.** Se le secó todo.\n";
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, &words, &names());
    let parts = zeed_parts(&blocks, &words);
    assert_eq!(parts.premise.as_deref(), Some("Un huerto en un balcón."));
    let question = parts.question.map(|found| (found.text, found.answered));
    assert!(
        question.is_some_and(|(text, answered)| {
            text.starts_with("Una maceta") && answered.is_some()
        })
    );
    let people: Vec<_> = parts
        .people
        .iter()
        .map(|who| (who.name.as_str(), who.wants.is_some(), who.fears.is_some()))
        .collect();
    assert_eq!(
        people,
        [
            ("Quien empieza", true, true),
            ("Quien vuelve", false, false)
        ]
    );
    assert_eq!(parts.people_heading, None);
    assert!(
        parts.notes.len() <= 3,
        "only the headings are left: {:?}",
        parts.notes
    );
}

/// E149: the sentences kept under «Así suena» are read with where they come from.
#[test]
fn the_sentences_kept_as_how_it_sounds_are_read_with_their_text() {
    let source = "## Así suena\n\n«Riega despacio.» (3.1 · Cuánto regar)\n\nUna nota.\n";
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, &words(), &names());
    let parts = tone_parts(&document, &blocks, &words(), &[]);
    let quotes: Vec<_> = parts
        .quotes
        .iter()
        .map(|one| (one.text.as_str(), one.from.as_deref()))
        .collect();
    assert_eq!(quotes, [("Riega despacio.", Some("3.1 · Cuánto regar"))]);
    assert_eq!(parts.notes.len(), 2, "the note stays, under its heading");
}
