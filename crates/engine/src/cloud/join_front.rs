//! The front matter of roots in the old format and in the new one, joined both ways over versions drawn from a seed: what comes out
//! reads with the app's own reader and keeps every key, or it is not joined and she is asked.

use std::collections::BTreeSet;

use vivarium_core::{Data, JoinSide, Joined, read_front, split};

use super::texts;
use crate::roots::{alike, new_format};

const PATH: &str = "tidewater/roots/characters/nora.md";

/// Each key with ways of saying it, some over several lines.
const KEYS: [(&str, [&str; 3]); 8] = [
    (
        "title",
        [
            "title: Nora\n",
            "title: \"Nora: the elder\"\n",
            "title: 'Nora'\n",
        ],
    ),
    (
        "aliases",
        [
            "aliases: [Nor]\n",
            "aliases:\n  - Nor\n  - Nora B\n",
            "aliases:\n- Nor\n",
        ],
    ),
    (
        "notes",
        [
            "notes: |\n  One line.\n  key: not one\n",
            "notes: >\n  Folded\n\n  apart.\n",
            "notes: \"a\n  b\"\n",
        ],
    ),
    (
        "estado",
        ["estado: viva\n", "estado: ausente\n", "estado:\n"],
    ),
    ("edad", ["edad: 30\n", "edad: thirty\n", "edad: \"30\"\n"]),
    (
        "kin",
        [
            "kin: &kin\n  - Theo\n",
            "kin: {sister: Iris}\n",
            "kin:\n  sister: Iris\n",
        ],
    ),
    (
        "\"a b\"",
        ["\"a b\": 1\n", "\"a b\": two\n", "\"a b\": [3]\n"],
    ),
    (
        "lugar",
        [
            "lugar: Mareas\n",
            "lugar: [Mareas, Tidewater]\n",
            "# a remark\nlugar: flats\n",
        ],
    ),
];

struct Dice(u64);

impl Dice {
    fn under(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

fn file(said: &[(usize, usize)], new: bool) -> String {
    let front: String = said.iter().map(|&(key, way)| KEYS[key].1[way]).collect();
    let text = format!("---\ntype: character\n{front}---\n\nShe keeps the light.\n");
    if new { new_format(&text) } else { text }
}

fn changed(dice: &mut Dice, base: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut said = base.to_vec();
    for _ in 0..=dice.under(3) {
        let key = dice.under(KEYS.len() as u64) as usize;
        let way = dice.under(3) as usize;
        match said.iter().position(|&(held, _)| held == key) {
            Some(at) if dice.under(3) == 0 => drop(said.remove(at)),
            Some(at) => said[at].1 = way,
            None => said.insert(dice.under(said.len() as u64 + 1) as usize, (key, way)),
        }
    }
    said
}

/// The keys a file says; none when it does not read.
fn keys(text: &str) -> Option<BTreeSet<String>> {
    let front = split(text).front;
    match read_front(front)? {
        Data::Map(entries) => Some(entries.into_iter().map(|(key, _)| key).collect()),
        _ => None,
    }
}

/// Either side taken for what clashes, what is left reads and says every key of `kept`.
fn assert_reads_and_keeps(
    seed: u64,
    joined: &Joined,
    kept: &BTreeSet<&String>,
    versions: &[String],
) {
    for side in [JoinSide::Ours, JoinSide::Theirs] {
        let out = joined.settled(side);
        let read = keys(&out);
        assert!(
            read.is_some(),
            "seed {seed}: does not read\n{out}\nfrom {versions:#?}"
        );
        let read = read.unwrap_or_default();
        let lost: Vec<_> = kept.iter().filter(|key| !read.contains(**key)).collect();
        assert!(
            lost.is_empty(),
            "seed {seed}: {lost:?} lost\n{out}\nfrom {versions:#?}"
        );
    }
}

/// Says how many of the two ways were joined and looked at.
fn reads_back(seed: u64) -> u32 {
    let mut looked = 0;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let base: Vec<(usize, usize)> = (0..KEYS.len())
        .filter(|_| dice.under(2) == 0)
        .map(|key| (key, 0))
        .collect();
    let (ours, theirs) = (changed(&mut dice, &base), changed(&mut dice, &base));
    let new = [dice.under(4) == 0, dice.under(2) == 0, dice.under(2) == 0];
    let versions = [
        file(&base, new[0]),
        file(&ours, new[1]),
        file(&theirs, new[2]),
    ];
    for [first, second] in [[1, 2], [2, 1]] {
        let [base, ours, theirs] = [0, first, second].map(|at| versions[at].as_str());
        let Some(joined) = texts(
            PATH,
            Some(base.as_bytes()),
            ours.as_bytes(),
            theirs.as_bytes(),
        ) else {
            continue;
        };
        let [was, mine, other] = alike(PATH, [Some(base), Some(ours), Some(theirs)])
            .map(|text| text.and_then(|text| keys(&text)));
        let (Some(was), Some(mine), Some(other)) = (was, mine, other) else {
            continue;
        };
        // Every key a side says, but for the ones the other took out.
        let kept: BTreeSet<&String> = mine
            .iter()
            .filter(|key| other.contains(*key) || !was.contains(*key))
            .chain(
                other
                    .iter()
                    .filter(|key| mine.contains(*key) || !was.contains(*key)),
            )
            .collect();
        looked += 1;
        assert_reads_and_keeps(seed, &joined, &kept, &versions);
    }
    looked
}

#[test]
fn e132_front_matter_joined_from_either_format_reads_and_keeps_every_key() {
    let looked: u32 = (1..=4_000).map(reads_back).sum();
    assert!(looked > 4_000, "only {looked} joins were looked at");
}
