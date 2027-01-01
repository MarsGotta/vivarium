use super::*;

const HEAD: &str = "---\ntype: Voice\nx-vivarium-voice: current\n---\n\n# Ficción por entregas\n";

fn full() -> Trait {
    Trait {
        name: "Frases cortas en la tensión".to_owned(),
        how: "Cuando la tensión sube, las frases se acortan —y nadie lo comenta—.\n\nSe alargan después.".to_owned(),
        when_not: "En las escenas de feria, frases largas y sin pausa.".to_owned(),
        examples: vec![
            Example {
                text: "Amarró la barca despacio. No dijo nada.".to_owned(),
                label: "Tidewater · 8 (II)".to_owned(),
                link: Some("../../tidewater/episodes/part 2.md".to_owned()),
            },
            Example {
                text: "«Espera» —dijo—.\n\nY esperó.".to_owned(),
                ..Example::default()
            },
        ],
        change: true,
        ..Trait::default()
    }
}

#[test]
fn e77_a_full_trait_is_plain_markdown_that_reads_back() {
    let written = render_trait(&full(), "\n");
    assert_eq!(
        written,
        "- **Frases cortas en la tensión**\n\n  Cuando la tensión sube, las frases se acortan —y nadie lo comenta—.\n\n  Se alargan después.\n\n  **Cuándo no:** En las escenas de feria, frases largas y sin pausa.\n\n  **Así suena**\n\n  > Amarró la barca despacio. No dijo nada.\n  >\n  > — [Tidewater · 8 (II)](<../../tidewater/episodes/part 2.md>)\n\n  > «Espera» —dijo—.\n  >\n  > Y esperó.\n\n  *Quiero cambiarlo.*"
    );
    let items = trait_items(&format!("{HEAD}\n{written}\n"));
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item, full());
}

#[test]
fn an_old_line_is_a_trait_with_a_name_or_a_name_and_text() {
    let source = format!(
        "{HEAD}\n- Diálogo con raya.\n- **Se detiene.** Una emoción basta.\n- **Solo nombre**\n"
    );
    let items = trait_items(&source);
    let seen: Vec<(&str, &str)> = items
        .iter()
        .map(|i| (i.item.name.as_str(), i.item.how.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("Diálogo con raya.", ""),
            ("Se detiene.", "Una emoción basta."),
            ("Solo nombre", "")
        ]
    );
    assert_eq!(
        trait_line(&items[1].item),
        "**Se detiene.** Una emoción basta."
    );
    for (at, found) in items.iter().enumerate() {
        assert_eq!(
            replace_trait(&source, at, &found.item).as_deref(),
            Some(source.as_str())
        );
    }
}

#[test]
fn only_the_lines_of_the_changed_trait_change_and_the_rest_keeps_its_bytes() {
    let source = "\u{feff}---\r\ntype: Voice\r\n---\r\n\r\n# Voz\r\nUna línea por hito.\r\n\r\n## Frases\r\n\r\n- Uno  \r\nque sigue\r\n- Dos, con su lista:\r\n    - anidada\r\n\r\n| a | b |\r\n\r\n- Tres";
    let items = trait_items(source);
    assert_eq!(items.len(), 3);
    let mut marked = items[1].item.clone();
    marked.change = true;
    let next = replace_trait(source, 1, &marked).unwrap_or_default();
    assert_eq!(
        next,
        source.replace(
            "    - anidada",
            "    - anidada\r\n\r\n  *Quiero cambiarlo.*"
        )
    );
    let mut back = marked;
    back.change = false;
    assert_eq!(replace_trait(&next, 1, &back).as_deref(), Some(source));
    let mut renamed = items[2].item.clone();
    renamed.name = "Cuatro".to_owned();
    assert_eq!(
        replace_trait(source, 2, &renamed),
        Some(source.replace("- Tres", "- Cuatro"))
    );
    assert_eq!(
        kept_text(source),
        ["Una línea por hito.\n\n## Frases", "| a | b |"]
    );
}

#[test]
fn traits_move_and_leave_without_taking_anything_else() {
    let source = format!("{HEAD}\n- Uno\n- Dos\n\nUna nota.\n\n- Tres\n");
    assert_eq!(
        move_trait(&source, 2, 0).as_deref(),
        Some(format!("{HEAD}\n- Tres\n- Uno\n\nUna nota.\n\n- Dos\n").as_str())
    );
    assert_eq!(
        remove_trait(&source, 1).as_deref(),
        Some(format!("{HEAD}\n- Uno\nUna nota.\n\n- Tres\n").as_str())
    );
    let last = remove_trait(&source, 2).unwrap_or_default();
    assert!(last.ends_with("Una nota.\n"));
    let unended = format!("{HEAD}\n- Uno\n- Dos");
    assert_eq!(remove_trait(&unended, 1), Some(format!("{HEAD}\n- Uno")));
}

#[test]
fn a_new_trait_goes_after_the_last_and_an_empty_voice_gets_its_list() {
    let empty = HEAD.to_owned();
    let one = Trait {
        name: "Uno".to_owned(),
        ..Trait::default()
    };
    let next = insert_trait(&empty, 0, &one);
    assert_eq!(next, format!("{HEAD}\n- Uno\n"));
    let two = insert_trait(&next, 9, &full());
    assert_eq!(trait_items(&two).len(), 2);
    assert_eq!(trait_items(&two)[1].item, full());
    assert!(two.starts_with(next.trim_end()));
}

/// A small fixed generator: the same cases every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 33).unwrap_or(0) % sides
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.roll(from.len())]
    }

    fn words(&mut self, pool: &[&str]) -> String {
        let count = 1 + self.roll(5);
        (0..count)
            .map(|_| self.pick(pool))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn maybe(&mut self, pool: &[&str]) -> String {
        if self.roll(2) == 0 {
            String::new()
        } else {
            self.words(pool)
        }
    }

    fn a_trait(&mut self) -> Trait {
        let names = [
            "canción",
            "—raya—",
            "Ñandú",
            "No.",
            "«así»",
            "R&D",
            "a*b",
            "snake_case",
            "1987",
            "¿sí?",
            "[x]",
            "<e>",
        ];
        let prose = [
            "corazón",
            "—dijo—",
            "Ya.",
            "«No»,",
            "y",
            "número",
            "después…",
            "Sí.",
        ];
        let examples = (0..self.roll(3))
            .map(|n| Example {
                text: self.words(&prose),
                label: if n == 0 {
                    format!("Obra · {n}")
                } else {
                    String::new()
                },
                link: (n == 0).then(|| "../../obra/parte.md".to_owned()),
            })
            .collect();
        Trait {
            name: self.words(&names),
            how: self.maybe(&prose),
            when_not: self.maybe(&prose),
            examples,
            change: self.roll(2) == 0,
            ..Trait::default()
        }
    }
}

#[test]
fn every_generated_trait_reads_back_and_leaves_its_neighbours_alone() {
    let mut dice = Dice(77);
    for case in 0..400 {
        let eol = if case % 2 == 0 { "\n" } else { "\r\n" };
        let ending = if case % 3 == 0 { "" } else { eol };
        let traits: Vec<Trait> = (0..1 + dice.roll(4)).map(|_| dice.a_trait()).collect();
        let list: Vec<String> = traits.iter().map(|item| render_trait(item, eol)).collect();
        let source = format!("{}{eol}{}{ending}", HEAD.replace('\n', eol), list.join(eol));
        let read: Vec<Trait> = trait_items(&source).into_iter().map(|i| i.item).collect();
        assert_eq!(read, traits, "case {case}: {source:?}");
        let at = dice.roll(traits.len());
        assert_eq!(
            replace_trait(&source, at, &traits[at]),
            Some(source.clone())
        );
        let other = dice.a_trait();
        let next = replace_trait(&source, at, &other).unwrap_or_default();
        let after: Vec<Trait> = trait_items(&next).into_iter().map(|i| i.item).collect();
        let mut wanted = traits.clone();
        wanted[at] = other;
        assert_eq!(after, wanted, "case {case}: {next:?}");
        let span = trait_items(&source)[at].span.clone();
        assert!(next.starts_with(&source[..span.start]), "case {case}");
        assert!(next.ends_with(&source[span.end..]), "case {case}");
        let to = dice.roll(traits.len());
        let moved = move_trait(&source, at, to).and_then(|s| move_trait(&s, to, at));
        assert_eq!(moved, Some(source.clone()), "case {case}");
    }
}

#[test]
fn a_changed_sentence_is_found_again_and_an_unrelated_one_is_not() {
    let part = "---\ntype: Branch\n---\n\nDejó el farol en la verja. Esperó mucho.\n\nOtra *cosa*: «¿Vienes?», dijo…\n";
    let sentences = sentences_of(part);
    assert_eq!(
        sentences,
        [
            "Dejó el farol en la verja.",
            "Esperó mucho.",
            "Otra cosa: «¿Vienes?», dijo…"
        ]
    );
    assert_eq!(
        closest_sentence(&sentences, "Dejó el farol en la puerta.").as_deref(),
        Some("Dejó el farol en la verja.")
    );
    assert_eq!(
        closest_sentence(&sentences, "La campana siguió sonando sola."),
        None
    );
    assert_eq!(crate::bare("Ñandú ÁGIL"), "nandu agil");
}

#[test]
fn a_trait_added_after_code_left_open_is_not_code() {
    let source = format!("{HEAD}\n```\nabierto\n");
    assert_eq!(
        insert_chunk(&source, 0, "- **Sobria.** Sin adornos."),
        format!("{HEAD}\n```\nabierto\n```\n\n- **Sobria.** Sin adornos.\n")
    );
}
