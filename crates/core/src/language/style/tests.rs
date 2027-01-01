use super::*;
use crate::language::mentions::MentionNames;
use crate::text::document::Document;

fn doc(text: &str) -> Document {
    Document::parse(text.to_owned())
}

#[test]
fn caps_round_trip_through_their_lines() {
    let (caps, unread) = parse_caps(
        "- Frase media: 14\n- Comparaciones: 2\n- Y encadenadas: 3\n- Prohibido: de repente, como si\n- Límite: despacio = 5\n- Rasgo: insomnio = insomnio, no podía dormir\n- Dialecto: neutro\n",
    );
    assert!(unread.is_empty());
    assert_eq!(caps.sentence_mean, Some(14));
    assert_eq!(caps.forbidden, ["de repente", "como si"]);
    assert_eq!(caps.limits, [("despacio".to_owned(), 5)]);
    assert_eq!(caps.traits[0].terms, ["insomnio", "no podía dormir"]);
    assert_eq!(caps.dialect, Some(Dialect::Neutral));
    for line in ["Frase larga: 3", "Frase media: mucho", "Dialecto: klingon"] {
        assert_eq!(
            parse_caps(&format!("- {line}")),
            (Caps::default(), vec![line.to_owned()])
        );
    }
}

#[test]
fn a_line_that_cannot_be_read_leaves_the_other_caps_on() {
    let file = with_scope(
        &new_caps_file(),
        None,
        EVERYWHERE,
        "<!-- notas\nFrase media: 3\n-->\n- Dialecto: mexicano\n- Comparaciones: 2",
    );
    let caps = caps_in(&file, None);
    assert_eq!(
        (caps.comparisons, caps.sentence_mean, caps.dialect),
        (Some(2), None, None)
    );
}

#[test]
fn a_scope_is_replaced_and_every_other_byte_stays() {
    let file = new_caps_file();
    let one = with_scope(&file, None, EVERYWHERE, "- Comparaciones: 3");
    let two = with_scope(
        &one,
        Some(&["Tidewater", "tidewater"]),
        "Tidewater",
        "- Dialecto: peninsular",
    );
    let three = with_scope(&two, None, EVERYWHERE, "- Comparaciones: 4");
    assert_eq!(scope_text(&three, None), "- Comparaciones: 4");
    assert_eq!(
        scope_text(&three, Some(&["Tidewater"])),
        "- Dialecto: peninsular"
    );
    assert!(three.starts_with("---\ntype: Style\n---"));
    let merged = caps_in(&three, None).with(&caps_in(&three, Some(&["Tidewater"])));
    assert_eq!(
        (merged.comparisons, merged.dialect),
        (Some(4), Some(Dialect::Peninsular))
    );
    let cleared = with_scope(&three, Some(&["Tidewater"]), "Tidewater", "");
    assert_eq!(scope_text(&cleared, Some(&["Tidewater"])), "");
}

#[test]
fn a_saved_section_keeps_the_blank_lines_it_had() {
    for (file, saved) in [
        ("## Todas mis obras\n- a\n", "## Todas mis obras\n- b\n"),
        (
            "## Todas mis obras\n\n- a\n\n\n## Tidewater\n- c",
            "## Todas mis obras\n\n- b\n\n\n## Tidewater\n- c",
        ),
        (
            "## Todas mis obras\n## Tidewater\n- c\n",
            "## Todas mis obras\n- b\n\n## Tidewater\n- c\n",
        ),
        ("## Todas mis obras", "## Todas mis obras\n- b\n"),
        ("# Topes\n", "# Topes\n\n## Todas mis obras\n- b\n"),
    ] {
        assert_eq!(with_scope(file, None, EVERYWHERE, "- b"), saved);
    }
}

#[test]
fn the_mean_the_comparisons_the_chains_and_the_words_are_counted() {
    let part = doc(
        "La casa era grande como un barco y vieja y fría y húmeda. Llegó despacio. Salió despacio como si nada.\n\nCaminó despacio, de repente.\n",
    );
    let (caps, _) = parse_caps(
        "- Frase media: 3\n- Comparaciones: 1\n- Y encadenadas: 2\n- Prohibido: de repente\n- Límite: despacio = 2\n",
    );
    let found = style_findings(&part, &caps);
    let kinds: Vec<_> = found.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&StyleKind::MeanSentence));
    assert!(kinds.contains(&StyleKind::Chained));
    assert!(kinds.contains(&StyleKind::Forbidden));
    let limit = found.iter().find(|f| f.kind == StyleKind::Limit);
    assert_eq!(
        limit.map(|f| (f.count, f.limit, f.paragraph)),
        Some((3, 2, 2))
    );
    let comparison = found.iter().find(|f| f.kind == StyleKind::Comparison);
    assert_eq!(comparison.map(|f| f.count), Some(2));
    assert!(comparison.is_some_and(|f| f.quote.contains("como si nada")));
    assert!(style_findings(&part, &Caps::default()).is_empty());
}

#[test]
fn voseo_and_vosotros_are_found_in_dialogue_only() {
    let part = doc(
        "—Vos tenés razón —dijo ella—. Mirá lo que querés.\n\nTenés razón, pensó ella sin decirlo.\n\n—Vosotros tenéis prisa. Y os lo digo. Estás bien, además.\n",
    );
    let neutral = dialect_slips(&part, Dialect::Neutral);
    let forms: Vec<_> = neutral.iter().map(|s| s.form.as_str()).collect();
    assert_eq!(
        forms,
        ["Vos", "tenés", "Mirá", "querés", "Vosotros", "tenéis", "os"]
    );
    assert_eq!(neutral[1].suggestion.as_deref(), Some("tienes"));
    assert!(neutral.iter().all(|s| s.paragraph != 2));
    let peninsular = dialect_slips(&part, Dialect::Peninsular);
    assert_eq!(peninsular.len(), 4);
    let river = dialect_slips(&part, Dialect::Rioplatense);
    assert_eq!(
        river.iter().map(|s| s.form.as_str()).collect::<Vec<_>>(),
        ["Vosotros", "tenéis", "os"]
    );
}

#[test]
fn a_future_a_name_and_a_plural_are_not_voseo() {
    let part = doc(
        "—¿Vendrás mañana? Serás bienvenida y verás que podrás. Tendrás, dirás, harás, querrás, sabrás, saldrás y estarás. Irás.\n\n—Ven, Tomás, que Nicolás está en París. Qué estrés: veintitrés daneses, un danés, dieciséis bebés, los papás, las mamás, dos cafés.\n",
    );
    assert_eq!(dialect_slips(&part, Dialect::Neutral), []);
}

#[test]
fn a_correction_comes_only_from_the_known_forms() {
    let part = doc("—Mirás y esperás. Vendréis pronto. Cantás bien. Tomás algo.\n");
    let told: Vec<_> = dialect_slips(&part, Dialect::Neutral)
        .into_iter()
        .map(|slip| (slip.form, slip.suggestion))
        .collect();
    let expected = [
        ("Mirás", Some("miras")),
        ("esperás", Some("esperas")),
        ("Vendréis", None),
        ("Cantás", None),
        ("Tomás", None),
    ]
    .map(|(form, known)| (form.to_owned(), known.map(str::to_owned)));
    assert_eq!(told, expected);
}

#[test]
fn a_phrase_told_in_three_parts_is_a_motif_and_two_is_not() {
    let parts: Vec<PartText> = [
        "Sentía la mano en la nuca. Nada más.",
        "Ella sentía la mano en la nuca otra vez.",
        "Él sentía la mano en la nuca de nuevo. La puerta cerró.",
    ]
    .iter()
    .enumerate()
    .map(|(index, text)| PartText::of(&format!("p{index}"), &doc(text)))
    .collect();
    let motifs = repeated_motifs(&parts, 3, 10);
    assert_eq!(motifs.len(), 1, "{motifs:?}");
    assert!(motifs[0].phrase.contains("mano"));
    assert_eq!(motifs[0].parts.len(), 3);
    assert!(repeated_motifs(&parts[..2], 3, 10).is_empty());
}

#[test]
fn a_trait_is_given_to_each_root_its_sentence_names() {
    let names = MentionNames::new([("edith", "Edith"), ("marc", "Marc")]);
    let part = doc(
        "Edith no podía dormir esa noche. Marc, con insomnio, miraba el techo. Nadie más lo notó.\n",
    );
    let spec = [TraitSpec {
        name: "insomnio".into(),
        terms: vec!["no podía dormir".into(), "insomnio".into()],
    }];
    let hits = trait_hits(&part, &spec, &names);
    let roots: Vec<_> = hits.iter().map(|hit| hit.root.as_str()).collect();
    assert_eq!(roots, ["edith", "marc"]);
    assert!(hits[1].quote.contains("techo"));
}
