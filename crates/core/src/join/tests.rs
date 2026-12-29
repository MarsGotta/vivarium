use super::*;

const BASE: &str = "Uno.\n\nDos.\n\nTres.\n\nCuatro.\n";

/// The joined text, tried both ways round.
fn joined(base: &str, ours: &str, theirs: &str) -> Option<String> {
    let one = join_texts(base, ours, theirs).whole();
    assert_eq!(one, join_texts(base, theirs, ours).whole(), "swapped");
    one
}

fn passages(base: &str, ours: &str, theirs: &str) -> Vec<(String, String, String)> {
    join_texts(base, ours, theirs)
        .passages()
        .into_iter()
        .map(|p| (p.base.clone(), p.ours.clone(), p.theirs.clone()))
        .collect()
}

/// What each side made of `BASE`, and the two joined.
const NEAR: [(&str, &str, &str); 11] = [
    // Two paragraphs side by side, a paragraph added after one and before another that changed.
    (
        "Uno.\n\nDos, ya.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nCuatro.\n",
        "Uno.\n\nDos, ya.\n\nTres, ya.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nDos.\n\nNueva.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nNueva.\n\nTres, ya.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nDos.\n\nNueva.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos, ya.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos, ya.\n\nNueva.\n\nTres.\n\nCuatro.\n",
    ),
    // One taken out beside one that changed, or beside another taken out.
    (
        "Uno.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nCuatro.\n",
        "Uno.\n\nTres, ya.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nTres.\n\nCuatro.\n",
        "Uno, ya.\n\nDos.\n\nTres.\n\nCuatro.\n",
        "Uno, ya.\n\nTres.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nCuatro.\n",
        "Uno.\n\nCuatro.\n",
    ),
    // One added in the place of another taken out, and at either end.
    (
        "Uno.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nNueva.\n\nTres.\n\nCuatro.\n",
        "Uno.\n\nNueva.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nDos.\n\nTres.\n\nCuatro.\n\nNueva.\n",
        "Uno.\n\nDos.\n\nTres.\n\nCuatro, ya.\n",
        "Uno.\n\nDos.\n\nTres.\n\nCuatro, ya.\n\nNueva.\n",
    ),
    (
        "Uno.\n\nDos.\n\nTres.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n",
    ),
    (
        "Nueva.\n\nUno.\n\nDos.\n\nTres.\n\nCuatro.\n",
        "Uno, ya.\n\nDos.\n\nTres.\n\nCuatro.\n",
        "Nueva.\n\nUno, ya.\n\nDos.\n\nTres.\n\nCuatro.\n",
    ),
    (
        "Uno.\n\nDos.\n\nTres.\n\nNueva.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nCuatro.\n",
        "Uno.\n\nDos.\n\nTres, ya.\n\nNueva.\n",
    ),
];

#[test]
fn changes_to_different_paragraphs_join_however_near_they_are() {
    for (ours, theirs, expected) in NEAR {
        assert_eq!(
            joined(BASE, ours, theirs).as_deref(),
            Some(expected),
            "{ours:?} and {theirs:?}"
        );
    }
}

#[test]
fn the_same_change_on_both_sides_is_there_once() {
    let both = "Uno.\n\nDos.\n\nNueva.\n\nTres, ya.\n\nCuatro.\n";
    assert_eq!(joined(BASE, both, both).as_deref(), Some(both));
    let more = "Uno.\n\nDos.\n\nNueva.\n\nOtra.\n\nTres, ya.\n\nCuatro.\n";
    assert_eq!(joined(BASE, both, more).as_deref(), Some(more));
}

#[test]
fn only_the_passage_both_changed_waits_and_a_choice_settles_it_alone() {
    let ours = "Uno, mío.\n\nDos, mío.\n\nTres.\n\nCuatro.\n";
    let theirs = "Uno.\n\nDos, suyo.\n\nTres, suyo.\n\nCuatro.\n";
    let text = join_texts(BASE, ours, theirs);
    assert_eq!(text.whole(), None);
    assert_eq!(
        passages(BASE, ours, theirs),
        [(
            "Dos.\n".to_owned(),
            "Dos, mío.\n".to_owned(),
            "Dos, suyo.\n".to_owned()
        )]
    );
    assert_eq!(
        text.settled(JoinSide::Ours),
        "Uno, mío.\n\nDos, mío.\n\nTres, suyo.\n\nCuatro.\n"
    );
    assert_eq!(
        text.settled(JoinSide::Theirs),
        "Uno, mío.\n\nDos, suyo.\n\nTres, suyo.\n\nCuatro.\n"
    );
}

#[test]
fn a_paragraph_taken_out_on_one_side_and_changed_on_the_other_waits() {
    let ours = "Uno.\n\nDos.\n\nTres.\n";
    let theirs = "Uno, ya.\n\nDos.\n\nTres.\n\nCuatro, ya.\n";
    let text = join_texts(BASE, ours, theirs);
    assert_eq!(text.passages().len(), 1);
    assert_eq!(text.settled(JoinSide::Ours), "Uno, ya.\n\nDos.\n\nTres.\n");
    assert_eq!(
        text.settled(JoinSide::Theirs),
        "Uno, ya.\n\nDos.\n\nTres.\n\nCuatro, ya.\n"
    );
}

/// One side takes a paragraph to another place and the other writes in it: it is there once, at its new place, with the change.
#[test]
fn a_paragraph_moved_on_one_side_and_changed_on_the_other_goes_with_the_change() {
    let base = "La marea sube.\n\nEl faro duerme.\n\nNadie en el puerto.\n\nY llueve.\n";
    let moved = "El faro duerme.\n\nNadie en el puerto.\n\nLa marea sube.\n\nY llueve.\n";
    let changed = base.replace("La marea sube.", "La marea sube despacio.");
    let expected = moved.replace("La marea sube.", "La marea sube despacio.");
    assert_eq!(joined(base, moved, &changed), Some(expected.clone()));
    // The same when something else took its old place.
    let replaced = format!("Otra cosa.\n\n{moved}");
    let expected = format!("Otra cosa.\n\n{expected}");
    assert_eq!(joined(base, &replaced, &changed), Some(expected));
    // Both wrote in it, each in its own way: she is asked once, at its new place, and either choice leaves it there once.
    let moved = moved.replace("La marea sube.", "La marea sube deprisa.");
    let text = join_texts(base, &moved, &changed);
    let asked = text.passages();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].ours, "La marea sube deprisa.\n");
    assert_eq!(asked[0].theirs, "La marea sube despacio.\n");
    assert_eq!(text.settled(JoinSide::Ours), moved);
    let hers = moved.replace("deprisa", "despacio");
    assert_eq!(text.settled(JoinSide::Theirs), hers);
}

#[test]
fn different_paragraphs_added_at_the_same_place_both_stay_and_two_versions_of_one_wait() {
    let ours = "Uno.\n\nLlueve en el puerto.\n\nDos.\n\nTres.\n\nCuatro.\n";
    let theirs = "Uno.\n\nNora cierra la puerta.\n\nDos.\n\nTres.\n\nCuatro.\n";
    let one_after_the_other =
        "Uno.\n\nLlueve en el puerto.\n\nNora cierra la puerta.\n\nDos.\n\nTres.\n\nCuatro.\n";
    assert_eq!(
        join_texts(BASE, ours, theirs).whole().as_deref(),
        Some(one_after_the_other)
    );
    let again = ours.replace("en el puerto", "en el puerto viejo");
    let text = join_texts(BASE, ours, &again);
    assert_eq!(
        passages(BASE, ours, &again),
        [(
            String::new(),
            "Llueve en el puerto.\n".to_owned(),
            "Llueve en el puerto viejo.\n".to_owned(),
        )]
    );
    assert_eq!(text.settled(JoinSide::Ours), ours);
    assert_eq!(text.settled(JoinSide::Theirs), again);
}

#[test]
fn a_paragraph_changed_beside_others_that_changed_with_it_is_told_apart() {
    let base = "Uno.\n\nLa barca salió del puerto al alba.\n\nNadie la vio volver aquella noche.\n\nFin.\n";
    let ours = "Uno.\n\nLa barca vieja salió del puerto al alba.\n\nUn párrafo nuevo entre los dos.\n\nNadie la vio volver aquella noche fría.\n\nFin.\n";
    let theirs = "Uno.\n\nLa barca salió del puerto al alba.\n\nNadie la vio volver aquella madrugada.\n\nFin.\n";
    assert_eq!(
        passages(base, ours, theirs),
        [(
            "Nadie la vio volver aquella noche.\n".to_owned(),
            "Nadie la vio volver aquella noche fría.\n".to_owned(),
            "Nadie la vio volver aquella madrugada.\n".to_owned(),
        )]
    );
}

#[test]
fn a_paragraph_split_in_two_and_changed_on_the_other_side_waits_whole() {
    let base = "La barca salió del puerto al alba y nadie la vio volver.\n";
    let ours = "La barca salió del puerto al alba.\n\nY nadie la vio volver.\n";
    let theirs = "La barca salió del puerto al alba y nadie quiso verla volver.\n";
    let text = join_texts(base, ours, theirs);
    assert_eq!(text.settled(JoinSide::Ours), ours);
    assert_eq!(text.settled(JoinSide::Theirs), theirs);
}

#[test]
fn lines_of_one_stanza_join_when_one_neither_touched_keeps_them_apart() {
    let verse = "Otro.\n\nmar de sal\nluz de faro\nviento sur\n\nFin.\n";
    let ours = verse.replace("sal", "sol");
    let theirs = verse.replace("sur", "norte");
    assert_eq!(
        joined(verse, &ours, &theirs),
        Some(verse.replace("sal", "sol").replace("sur", "norte"))
    );
    let beside = verse.replace("faro", "luna");
    assert_eq!(passages(verse, &ours, &beside).len(), 1);
    // The same with a stanza added next to it, which on its own would be a passage of git's.
    let more = theirs.replace("viento norte\n", "viento norte\n\nestrofa nueva\n");
    assert_eq!(
        joined(verse, &ours, &more),
        Some(more.replace("sal", "sol"))
    );
}

#[test]
fn the_bytes_neither_side_changed_stay() {
    let crlf =
        "---\r\ntype: Branch\r\n---\r\n\r\nUno.  \r\n\r\n\r\nDos.\r\n\r\nTres sin salto final";
    let ours = crlf.replace("Uno.", "Uno, mío.");
    let theirs = crlf.replace("final", "final, suyo");
    assert_eq!(
        joined(crlf, &ours, &theirs),
        Some(ours.replace("final", "final, suyo"))
    );
    let added = format!("{crlf}\r\n\r\nNueva, tampoco");
    assert_eq!(
        joined(crlf, &theirs, &added),
        Some(format!("{theirs}\r\n\r\nNueva, tampoco"))
    );
    let ended = format!("{crlf}\r\n");
    assert_eq!(joined(crlf, &theirs, &ended), Some(format!("{theirs}\r\n")));
}

#[test]
fn the_front_matter_joins_by_its_keys_and_never_inside_a_value() {
    let text = |title: &str, tags: &str, day: &str| {
        format!("---\ntype: Branch\ntitle: {title}\ntags:\n{tags}{day}---\n\nUno.\n")
    };
    let base = text("Marea", "  - uno\n  - dos\n  - tres\n", "");
    let ours = text("Marea alta", "  - uno\n  - dos\n  - tres\n", "");
    let theirs = text("Marea", "  - uno\n  - dos\n", "day: 2026-12-21\n");
    assert_eq!(
        joined(&base, &ours, &theirs),
        Some(text(
            "Marea alta",
            "  - uno\n  - dos\n",
            "day: 2026-12-21\n"
        ))
    );
    // Two lines of one value that git would join are one value both changed.
    let first = text("Marea", "  - 1\n  - dos\n  - tres\n", "");
    let last = text("Marea", "  - uno\n  - dos\n  - 3\n", "");
    let waiting = join_texts(&base, &first, &last);
    assert_eq!(waiting.passages().len(), 1);
    assert_eq!(waiting.settled(JoinSide::Theirs), last);
    // Each side adds a key at the same place: both are there, in the same order from either side.
    let one = text("Marea", "  - uno\n  - dos\n  - tres\n", "order: 3\n");
    assert_eq!(
        joined(&base, &one, &theirs),
        Some(text(
            "Marea",
            "  - uno\n  - dos\n",
            "day: 2026-12-21\norder: 3\n"
        ))
    );
}

#[test]
fn texts_with_nothing_to_start_from_keep_what_they_share() {
    let text = compare_texts("Uno.\n\nMía.\n\nTres.\n", "Uno.\n\nSuya.\n\nTres.\n");
    assert_eq!(text.passages().len(), 1);
    assert_eq!(text.settled(JoinSide::Ours), "Uno.\n\nMía.\n\nTres.\n");
    assert_eq!(text.settled(JoinSide::Theirs), "Uno.\n\nSuya.\n\nTres.\n");
}

/// A generator of numbers that gives the same ones for the same seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }
}

/// A text of paragraphs that each carry a mark of their own, some of several lines.
fn paragraphs(dice: &mut Dice, count: usize) -> Vec<String> {
    (0..count)
        .map(|n| {
            let lines = 1 + dice.roll(3) / 2 * dice.roll(4);
            (0..lines)
                .map(|line| format!("p{n} linea{line} palabra{}.\n", dice.roll(50)))
                .collect()
        })
        .collect()
}

fn text(paragraphs: &[String]) -> String {
    paragraphs.join("\n")
}

/// What one side did to a paragraph, and what it added after it.
#[derive(Clone, Default)]
struct Did {
    /// The paragraph now, nothing when it was taken out; none when it was left alone.
    now: Option<Option<String>>,
    added: Option<String>,
}

/// What one side does to the paragraphs `mine` says: it changes one, takes one out or adds one after it. A side does not take out the
/// paragraph after which it adds one: that would be a paragraph written over another.
fn change(dice: &mut Dice, base: &[String], who: &str, mine: impl Fn(usize) -> bool) -> Vec<Did> {
    let mut out: Vec<Did> = Vec::new();
    for (n, paragraph) in base.iter().enumerate() {
        let follows_new = out.last().is_some_and(|before| before.added.is_some());
        out.push(match (mine(n), dice.roll(4)) {
            (true, 0) => Did {
                now: Some(Some(paragraph.replacen(
                    "palabra",
                    &format!("{who} palabra"),
                    1,
                ))),
                added: None,
            },
            (true, 1) if !follows_new => Did {
                now: Some(None),
                added: None,
            },
            (true, 2) => Did {
                now: None,
                added: Some(format!("{who}s {who}{n}.\n")),
            },
            _ => Did::default(),
        });
    }
    out
}

/// The text of a side, or of both joined with `ours` first where both did something.
fn made(base: &[String], ours: &[Did], theirs: Option<&[Did]>) -> String {
    let none = Did::default();
    let mut out = Vec::new();
    for (n, paragraph) in base.iter().enumerate() {
        let (one, other) = (&ours[n], theirs.map_or(&none, |theirs| &theirs[n]));
        let now = one.now.clone().or_else(|| other.now.clone());
        out.extend(now.unwrap_or_else(|| Some(paragraph.clone())));
        // What the second text given added comes after what the first did.
        let mut added: Vec<String> = [&one.added, &other.added]
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        added.sort_unstable();
        out.extend(added);
    }
    text(&out)
}

/// What each of two people did to the same text, and the text joined.
struct Life {
    base: Vec<String>,
    ours: Vec<Did>,
    theirs: Vec<Did>,
    found: Joined,
}

impl Life {
    fn new(seed: u64) -> Self {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let count = 1 + dice.roll(7);
        let base = paragraphs(&mut dice, count);
        let (split, crossed) = (dice.roll(4_096), dice.roll(2) == 0);
        let ours = change(&mut dice, &base, "mia", |n| crossed || split >> n & 1 == 0);
        let theirs = change(&mut dice, &base, "suya", |n| crossed || split >> n & 1 == 1);
        let sides = [made(&base, &ours, None), made(&base, &theirs, None)];
        let found = join_texts(&text(&base), &sides[0], &sides[1]);
        Self {
            base,
            ours,
            theirs,
            found,
        }
    }

    fn any(&self, both: impl Fn(&Did, &Did) -> bool) -> bool {
        self.ours.iter().zip(&self.theirs).any(|(a, b)| both(a, b))
    }

    /// Whether every word either side wrote is in the text.
    fn holds_every_word(&self, joined: &str) -> bool {
        self.ours.iter().chain(&self.theirs).all(|did| {
            let mut wrote = did.now.iter().flatten().chain(&did.added);
            wrote.all(|text| joined.contains(text.as_str()))
        })
    }

    /// Whatever she chooses, every change to a paragraph only one side changed is there, in order, with one blank line between two.
    fn check_the_choices(&self) {
        let (ours, theirs) = (&self.ours, &self.theirs);
        for (side, first, second) in [
            (JoinSide::Ours, ours, theirs),
            (JoinSide::Theirs, theirs, ours),
        ] {
            assert_eq!(
                self.found.settled(side).trim_end(),
                made(&self.base, first, Some(second)).trim_end(),
                "{side:?}"
            );
        }
        if self.any(|a, b| a.added.is_some() && b.added.is_some()) {
            return;
        }
        let turned = join_texts(
            &text(&self.base),
            &made(&self.base, theirs, None),
            &made(&self.base, ours, None),
        );
        assert_eq!(
            turned.settled(JoinSide::Theirs),
            self.found.settled(JoinSide::Ours),
            "swapped"
        );
    }
}

/// The passages that wait are the ones both sides changed and no other.
#[test]
fn random_changes_join_but_for_the_paragraphs_both_changed() {
    let mut by_lines = 0;
    for seed in 1..8_000_u64 {
        let life = Life::new(seed);
        println!("seed {seed}");
        let contested = life.any(|a, b| a.now.is_some() && b.now.is_some() && a.now != b.now);
        match life.found.whole() {
            // The lines of the two changes fell apart, as git sees them.
            Some(joined) if contested => {
                assert!(life.holds_every_word(&joined));
                by_lines += 1;
            }
            whole => {
                assert_eq!(whole.is_none(), contested);
                life.check_the_choices();
            }
        }
    }
    assert!(by_lines < 20, "{by_lines} were joined by their lines");
}

/// What one side does to paragraphs that each carry a mark: it takes some to other places, writes more in some, adds others and takes
/// others out.
fn rearranged(dice: &mut Dice, base: &[String], who: &str) -> Vec<String> {
    let mut out = base.to_vec();
    for n in 0..=dice.roll(3) {
        let at = dice.roll(out.len());
        match dice.roll(4) {
            3 if out.len() > 1 => drop(out.remove(at)),
            0 => {
                let one = out.remove(at);
                out.insert(dice.roll(out.len() + 1), one);
            }
            1 => out[at] = out[at].replace(".\n", &format!(" y {who} {n}.\n")),
            _ => out.insert(at, format!("{who}{n} cosa {who}{n} aparte {who}{n}.\n")),
        }
    }
    out
}

/// Whether the paragraph with the mark `n` stands on the other side of any of the text's own than it did: taking the first after the
/// second and the second before the first leave the same text, so either may be the one that moved.
fn moved(side: &[String], n: usize) -> bool {
    let own = |text: &String| -> Option<usize> { text[1..].split(' ').next()?.parse().ok() };
    let order: Vec<usize> = side
        .iter()
        .filter(|text| text.starts_with('p'))
        .filter_map(own)
        .collect();
    let at = order.iter().position(|one| *one == n);
    order
        .iter()
        .enumerate()
        .any(|(place, one)| at.is_some_and(|at| (place < at) != (*one < n) && *one != n))
}

/// Whether the sheet shows the paragraph as something that keeping `side` leaves out.
fn is_shown(found: &Joined, side: JoinSide, paragraph: &str) -> bool {
    found.passages().iter().any(|one| {
        let other = match side {
            JoinSide::Ours => &one.theirs,
            JoinSide::Theirs => &one.ours,
        };
        other.contains(paragraph.trim_end())
    })
}

/// What only one side wrote, `mine`: a paragraph it added, or changed while the other left it as it was.
fn written_alone<'a>(
    base: &'a [String],
    mine: &'a [String],
    other: &'a [String],
) -> impl Iterator<Item = &'a String> {
    mine.iter().filter(move |text| {
        let mark = text.split(' ').next().unwrap_or_default();
        let was = base.iter().find(|was| was.split(' ').next() == Some(mark));
        was.is_none_or(|was| was != *text && other.contains(was))
    })
}

/// However each side moves its paragraphs about, whichever she chooses, none that both still have is lost, none that only one of them
/// moved is there twice, and nothing one side wrote is left out without the sheet showing it.
#[test]
fn a_paragraph_both_sides_have_is_there_and_once_unless_both_moved_it() {
    for seed in 1..4_000_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let base: Vec<String> = (0..2 + dice.roll(5))
            .map(|n| format!("p{n} la {n} marea{n} sube{n} otra{n} vez{n}.\n"))
            .collect();
        let ours = rearranged(&mut dice, &base, "mia");
        let theirs = rearranged(&mut dice, &base, "suya");
        let texts = [&base, &ours, &theirs].map(|one| text(one));
        let found = join_texts(&texts[0], &texts[1], &texts[2]);
        for side in [JoinSide::Ours, JoinSide::Theirs] {
            let joined = found.settled(side);
            let says = || {
                format!(
                    "seed {seed}, {side:?}:\n{joined}\n--texts\n{}",
                    texts.join("\n--\n")
                )
            };
            for n in 0..base.len() {
                let mark = format!("p{n} ");
                let times = joined.matches(&mark).count();
                let kept = texts[1..].iter().all(|text| text.contains(&mark));
                assert!(times > 0 || !kept, "p{n} is lost: {}", says());
                let both_moved = moved(&ours, n) && moved(&theirs, n);
                assert!(times <= 1 || both_moved, "p{n} is there twice: {}", says());
            }
            let wrote = written_alone(&base, &ours, &theirs);
            for one in wrote.chain(written_alone(&base, &theirs, &ours)) {
                let there = joined.contains(one.trim_end()) || is_shown(&found, side, one);
                assert!(there, "{one} is left out unseen: {}", says());
            }
        }
    }
}

/// The passage she is asked about holds nothing that both sides still have, though one of them took it there from another place.
#[test]
fn a_paragraph_one_side_took_to_where_she_must_choose_is_not_hers_to_choose() {
    let [marea, faro, barco, puerto] = [
        "La marea sube despacio esta noche.",
        "El faro lleva dos noches apagado.",
        "Un barco espera fuera de la bahía.",
        "En el puerto nadie contesta a la radio.",
    ];
    let base = [marea, faro, barco, puerto].join("\n\n") + "\n";
    let new = "Nora sale a buscar a la farera.";
    let ours = [marea, barco, faro, new].join("\n\n") + "\n";
    let theirs = [marea, faro, barco].join("\n\n") + "\n";
    let found = join_texts(&base, &ours, &theirs);
    let asked: Vec<_> = found
        .passages()
        .into_iter()
        .map(|passage| (passage.ours.trim(), passage.theirs.trim()))
        .collect();
    assert_eq!(asked, [(new, "")]);
    assert_eq!(
        found.settled(JoinSide::Theirs),
        [marea, barco, faro].join("\n\n") + "\n"
    );
    assert_eq!(found.settled(JoinSide::Ours), ours);
}

#[test]
fn when_both_sides_stamped_a_note_the_later_moment_stays_and_nothing_is_asked() {
    let note = |stamp: &str, one: &str, two: &str| {
        format!("---\ntitle: Faro\nx-vivarium-edited: \"{stamp}\"\n---\n\n{one}\n\n{two}\n")
    };
    let base = note("2026-12-20T09:00:00Z", "Uno.", "Dos.");
    // Later by its offset, though its text sorts first.
    let ours = note("2026-12-21T08:00:00-03:00", "Uno, ya.", "Dos.");
    let theirs = note("2026-12-21T10:00:00Z", "Uno.", "Dos, ya.");
    assert_eq!(
        joined(&base, &ours, &theirs),
        Some(note("2026-12-21T08:00:00-03:00", "Uno, ya.", "Dos, ya."))
    );
}

#[test]
fn the_stamp_adds_no_question_to_the_one_her_words_ask() {
    let note =
        |stamp: &str, one: &str| format!("---\nx-vivarium-edited: \"{stamp}\"\n---\n\n{one}\n");
    let asked = passages(
        &note("2026-12-20T09:00:00Z", "Uno."),
        &note("2026-12-21T09:00:00Z", "Del móvil."),
        &note("2026-12-21T10:00:00Z", "Del Mac."),
    );
    assert_eq!(asked.len(), 1);
    assert!(asked[0].1.contains("Del móvil."), "{asked:?}");
}

#[test]
fn e123_two_changes_to_two_properties_of_one_list_join() {
    let base = "---\ntype: Character\nitems:\n  - name: Coat\n    value: blue\n  - name: Boat\n    value: none\n---\n\nText.\n";
    let ours = base.replace("none", "Gull");
    let theirs = base.replace("blue", "grey");
    let joined = join_by_property(base, &ours, &theirs);
    assert!(joined.passages().is_empty(), "{:?}", joined.passages());
    let text = joined.settled(JoinSide::Theirs);
    assert!(text.contains("grey") && text.contains("Gull"), "{text}");
}

#[test]
fn e123_one_property_changed_twice_is_the_only_one_asked() {
    let base = "---\nitems:\n  - name: Coat\n    value: blue\n  - name: Boat\n    value: none\n---\n\nText.\n";
    let ours = base.replace("blue", "red");
    let theirs = base.replace("blue", "grey").replace("none", "Gull");
    let joined = join_by_property(base, &ours, &theirs);
    assert_eq!(joined.passages().len(), 1);
    let text = joined.settled(JoinSide::Ours);
    assert!(text.contains("red") && text.contains("Gull") && !text.contains("grey"));
}

#[test]
fn e124_both_passages_stay_one_after_the_other() {
    let base = "One.\n\nTwo.\n\nThree.\n";
    let joined = join_texts(
        base,
        &base.replace("Two.", "Ours."),
        &base.replace("Two.", "Theirs."),
    );
    assert_eq!(
        joined.settled_both(),
        "One.\n\nOurs.\n\nTheirs.\n\nThree.\n"
    );
}

#[test]
fn e132_a_side_that_holds_a_version_of_the_others_starts_from_it() {
    let edited = |to: &str| BASE.replace("Uno.", to);
    let (first, second) = (edited("Nora."), edited("Iris."));
    let past = [("1".to_owned(), first.clone())];
    let found = later_base(BASE, [(&second, &past), (&first, &[])]);
    assert_eq!(found, past.first());
    let elsewhere = first.replace("Tres.", "Theo.");
    let found = later_base(BASE, [(&second, &past), (&elsewhere, &[])]);
    assert_eq!(found, past.first());
    let found = later_base(BASE, [(&elsewhere, &[]), (&second, &past)]);
    assert_eq!(found, past.first());
}

#[test]
fn e132_what_neither_holds_or_one_wrote_over_is_no_start() {
    let edited = |to: &str| BASE.replace("Uno.", to);
    let past = [("1".to_owned(), edited("Nora."))];
    let (ours, theirs) = (edited("Iris."), edited("Lena."));
    assert_eq!(later_base(BASE, [(&ours, &past), (&theirs, &[])]), None);
    let unchanged = [("2".to_owned(), BASE.to_owned())];
    assert_eq!(later_base(BASE, [(&ours, &unchanged), (BASE, &[])]), None);
}

#[test]
fn a_passage_is_found_where_it_stands_after_more_was_written() {
    let joined = join_texts("a\n\nb\n\nc\n", "a\n\nb here\n\nc\n", "a\n\nb there\n\nc\n");
    let at = |current: &str| {
        let placed = joined.places_in(current).remove(0);
        (current[placed.range].to_owned(), placed.written)
    };
    assert_eq!(at("a\n\nb here\n\nc\n"), ("b here\n".to_owned(), false));
    assert_eq!(
        at("new\n\na\n\nb here\n\nc\nmore\n"),
        ("b here\n".to_owned(), false)
    );
    assert_eq!(
        at("a\n\nb here, and on\n\nc\n"),
        ("b here, and on\n".to_owned(), true)
    );
    assert!(at("a\n\nc\n").1);
}
