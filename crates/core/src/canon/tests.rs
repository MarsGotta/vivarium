use super::*;

const PAGE: &str = "<html><head><title>La Noche de las Luces</title><style>p { color: red }</style></head>\
<body><h1>Episodio 1</h1><p>ANA: Hola, Mart&iacute;n.</p><p>MART&Iacute;N &rarr; ANA: Nada&amp;nada.</p>\
<p>Llueve sobre el puerto.</p><hr><p>MARTÍN: ¿Vienes?</p><h2>Cena</h2><p>ANA: &#161;Voy!</p></body></html>";

#[test]
fn an_html_page_becomes_a_canon_with_the_speakers_it_marks() {
    let made = import(PAGE, Format::Html, "", Some("archive/noche.html"));
    let canon = parse(&made.markdown);
    assert_eq!(canon.title, "La Noche de las Luces");
    assert_eq!(canon.source.as_deref(), Some("archive/noche.html"));
    assert_eq!(made.lines, 5);
    assert_eq!(canon.lines.len(), 5);
    assert_eq!(canon.lines[0].speaker.as_deref(), Some("ANA"));
    assert_eq!(canon.lines[0].text, "Hola, Martín.");
    assert_eq!(canon.lines[2].speaker, None);
    assert_eq!(canon.lines[4].text, "¡Voy!");
    let titles: Vec<_> = canon
        .scenes
        .iter()
        .map(|scene| scene.title.as_str())
        .collect();
    assert_eq!(titles, ["Episodio 1", "Sección 2", "Cena"]);
    assert_eq!(canon.scenes[1].episode, Some(0));
}

#[test]
fn a_mark_with_an_arrow_names_the_addressee() {
    let made = import(
        "MARTÍN -> ANA: Nada.\nANA → MARTÍN: Sí.",
        Format::Text,
        "t",
        None,
    );
    let canon = parse(&made.markdown);
    assert_eq!(canon.lines[0].addressee.as_deref(), Some("ANA"));
    assert_eq!(canon.lines[1].speaker.as_deref(), Some("ANA"));
    assert_eq!(made.attributed, 2);
}

#[test]
fn only_a_label_in_capitals_marks_a_speaker() {
    let text = "Nota: esto no es nadie.\nLlegó a las 3:30 y se fue.\nDOS PALABRAS MUY LARGAS DE MÁS AQUÍ: no.\nANA: sí.";
    let canon = parse(&import(text, Format::Text, "t", None).markdown);
    let speakers: Vec<_> = canon
        .lines
        .iter()
        .map(|line| line.speaker.clone())
        .collect();
    assert_eq!(speakers, [None, None, None, Some("ANA".to_owned())]);
}

#[test]
fn anchors_are_stable_and_numbered_in_order() {
    let made = import("ANA: uno\nANA: dos", Format::Text, "t", None);
    assert!(made.markdown.contains("**ANA**: uno ^l0001"));
    assert!(made.markdown.contains("**ANA**: dos ^l0002"));
    assert_eq!(
        import("ANA: uno\nANA: dos", Format::Text, "t", None).markdown,
        made.markdown
    );
}

#[test]
fn words_that_look_like_markdown_survive() {
    let text = "ANA: # no es un título\n# Un título\n- una lista\n1. un número\n> una cita";
    let made = import(text, Format::Text, "t", None);
    let canon = parse(&made.markdown);
    let words: Vec<_> = canon.lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(
        words,
        [
            "# no es un título",
            "- una lista",
            "1. un número",
            "> una cita"
        ]
    );
    assert_eq!(canon.lines[0].speaker.as_deref(), Some("ANA"));
    assert_eq!(canon.scenes.len(), 1, "only «# Un título» is a heading");
}

#[test]
fn setting_an_attribution_changes_only_that_line() {
    let made = import(PAGE, Format::Html, "t", None).markdown;
    let changed =
        set_attribution(&made, "l0003", Some("Narradora"), Some("Ana")).unwrap_or_default();
    let canon = parse(&changed);
    assert_eq!(canon.lines[2].speaker.as_deref(), Some("Narradora"));
    assert_eq!(canon.lines[2].addressee.as_deref(), Some("Ana"));
    assert_eq!(canon.lines[2].text, "Llueve sobre el puerto.");
    let before: Vec<_> = made.lines().collect();
    let after: Vec<_> = changed.lines().collect();
    let differing = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    assert_eq!(differing, 1);
    let cleared = set_attribution(&changed, "l0003", None, None).unwrap_or_default();
    assert_eq!(cleared, made, "taking it away restores the bytes");
}

#[test]
fn an_attribution_keeps_crlf_endings() {
    let made = import("ANA: uno\nANA: dos", Format::Text, "t", None)
        .markdown
        .replace('\n', "\r\n");
    let changed = set_attribution(&made, "l0002", Some("Luz"), None).unwrap_or_default();
    assert!(changed.contains("**Luz**: dos ^l0002\r\n"));
    assert!(!changed.replace("\r\n", "").contains('\n'));
}

#[test]
fn a_missing_line_or_an_addressee_alone_is_refused() {
    let made = import("ANA: uno", Format::Text, "t", None).markdown;
    assert_eq!(
        set_attribution(&made, "l0009", Some("A"), None),
        Err(CanonError::NoSuchLine("l0009".to_owned()))
    );
    assert_eq!(
        set_attribution(&made, "l0001", None, Some("A")),
        Err(CanonError::AddresseeWithoutSpeaker)
    );
}

fn canon() -> Canon {
    let text = "# Uno\nANA → MARTÍN: Te dejé la llave.\nMARTÍN: ¿Qué llave?\n---\nANA MARÍA: La de la barca.\n## Dos\nMARTÍN → ANA: Ya la tengo.";
    parse(&import(text, Format::Text, "Canon", None).markdown)
}

#[test]
fn search_answers_who_said_what_to_whom_and_where() {
    let canon = canon();
    let query = Query {
        speaker: vec!["ana".to_owned()],
        addressee: vec!["Martín".to_owned()],
        words: "LLAVE".to_owned(),
        ..Query::default()
    };
    let hits = search(&canon, &query);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "l0001");
    let (episode, scene) = canon.place(hits[0]);
    assert_eq!(episode.map(|found| found.title.as_str()), Some("Uno"));
    assert!(scene.is_none());
}

#[test]
fn a_speaker_matches_as_whole_words_without_accents() {
    let canon = canon();
    let by = |name: &str| {
        let query = Query {
            speaker: vec![name.to_owned()],
            ..Query::default()
        };
        search(&canon, &query).len()
    };
    assert_eq!(by("Ana"), 2, "ANA and ANA MARÍA");
    assert_eq!(by("maria"), 1);
    assert_eq!(by("An"), 0, "not a part of a word");
    assert_eq!(by("martin"), 2);
}

#[test]
fn search_narrows_to_a_scene_by_title_or_anchor() {
    let canon = canon();
    let in_scene = |scene: &str| {
        search(
            &canon,
            &Query {
                scene: scene.to_owned(),
                ..Query::default()
            },
        )
        .len()
    };
    assert_eq!(in_scene("Dos"), 1);
    assert_eq!(in_scene("s001"), 3, "the episode holds its scenes");
    assert_eq!(in_scene("sección 2"), 1);
    assert_eq!(in_scene("Tres"), 0);
}

#[test]
fn the_lines_of_a_root_are_those_it_speaks_or_is_spoken_to_in() {
    let canon = canon();
    let lines = lines_of(&canon, &["Martín".to_owned(), "el Marinero".to_owned()]);
    assert_eq!(lines.len(), 3);
    assert!(lines_of(&canon, &[]).is_empty());
}
