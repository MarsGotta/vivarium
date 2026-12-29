//! Review probe R8: one device takes a paragraph out, the other runs it into the next one. The next one, which this device
//! never touched, must be in this device's way out of the join.

use vivarium_core::{JoinSide, join_by_property};

#[test]
fn review_r8_a_paragraph_nobody_took_out_stays_in_this_devices_way_out() {
    let base = "The tide came in over the flats.\n\nNora waited.\n";
    let ours = "Nora waited.\n";
    let theirs = "The tide came in over the flats. Nora left early.\n";
    let mine = join_by_property(base, ours, theirs).settled(JoinSide::Ours);
    assert!(
        mine.contains("Nora "),
        "this device's file would hold {mine:?}"
    );
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }
}

/// A paragraph of a few lines, with words every paragraph has and words only it has.
fn paragraph(dice: &mut Dice, mark: &str) -> String {
    let common = ["the", "tide", "Nora", "waited", "flats", "over", "late"];
    let lines: Vec<String> = (0..1 + dice.roll(3))
        .map(|line| {
            let words: Vec<&str> = (0..1 + dice.roll(3))
                .map(|_| common[dice.roll(common.len())])
                .collect();
            format!("{} {mark}x{line}.", words.join(" "))
        })
        .collect();
    lines.join("\n")
}

/// What one device does to the text: it takes paragraphs out, words them again, runs them into the next, splits and moves them.
fn edit(dice: &mut Dice, base: &[String], who: &str) -> Vec<String> {
    let mut out = base.to_vec();
    for step in 0..1 + dice.roll(4) {
        if out.is_empty() {
            out.push(paragraph(dice, &format!("{who}{step}")));
        } else {
            change(dice, &mut out, &format!("{who}{step}"));
        }
    }
    out
}

/// One change to a text that holds something.
fn change(dice: &mut Dice, out: &mut Vec<String>, word: &str) {
    let at = dice.roll(out.len());
    match dice.roll(8) {
        0 => drop(out.remove(at)),
        1 => out[at] = format!("{} {word}.", out[at]),
        2 => out[at] = paragraph(dice, word),
        3 if at + 1 < out.len() => {
            let next = out.remove(at + 1);
            out[at] = format!("{} {next} {word}.", out[at]);
        }
        4 => {
            let one = out.remove(at);
            out.insert(dice.roll(out.len() + 1), one);
        }
        5 => out[at] = out[at].replacen(' ', "\n\n", 1),
        6 => out[at] = out[at].replacen("waited", word, 1),
        _ => out.insert(at, paragraph(dice, word)),
    }
}

fn count(text: &str) -> std::collections::BTreeMap<&str, usize> {
    let mut words = std::collections::BTreeMap::new();
    for word in text.split(|ch: char| !ch.is_alphanumeric()) {
        if !word.is_empty() {
            *words.entry(word).or_default() += 1;
        }
    }
    words
}

/// The words of `side` that `text` lacks, but for the ones `other` took out.
fn lacks(base: &str, side: &str, other: &str, text: &str) -> Vec<String> {
    let (was, there, held) = (count(base), count(other), count(text));
    let has = |words: &std::collections::BTreeMap<&str, usize>, word: &str| {
        words.get(word).copied().unwrap_or_default()
    };
    count(side)
        .into_iter()
        .filter(|(word, n)| {
            let taken_out = has(&was, word).saturating_sub(has(&there, word));
            has(&held, word) < n.saturating_sub(taken_out)
        })
        .map(|(word, _)| word.to_owned())
        .collect()
}

fn text(paragraphs: &[String]) -> String {
    format!("{}\n", paragraphs.join("\n\n"))
}

#[test]
fn review_r8_whatever_two_devices_do_each_way_out_holds_its_words() {
    for seed in 1..20_000_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let count = 1 + dice.roll(5);
        let base: Vec<String> = (0..count)
            .map(|at| paragraph(&mut dice, &format!("b{at}")))
            .collect();
        let ours = text(&edit(&mut dice, &base, "m"));
        let theirs = text(&edit(&mut dice, &base, "s"));
        let base = text(&base);
        let joined = join_by_property(&base, &ours, &theirs);
        let shown = || format!("seed {seed}: {base:?} {ours:?} {theirs:?}");
        let mine = joined.settled(JoinSide::Ours);
        let other = joined.settled(JoinSide::Theirs);
        let both = joined.settled_both();
        let none: Vec<String> = Vec::new();
        assert_eq!(lacks(&base, &ours, &theirs, &mine), none, "{}", shown());
        assert_eq!(lacks(&base, &theirs, &ours, &other), none, "{}", shown());
        assert_eq!(lacks(&base, &ours, &theirs, &both), none, "{}", shown());
        assert_eq!(lacks(&base, &theirs, &ours, &both), none, "{}", shown());
    }
}
