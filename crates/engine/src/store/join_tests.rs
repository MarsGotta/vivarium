//! What git joins without a question is joined here too, to the same bytes: random texts are given to `git merge-file` and to the
//! join a phone and its Mac use.

use std::error::Error;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::process::Command;

use vivarium_core::join_texts;

type Test = Result<(), Box<dyn Error>>;

/// A generator of numbers that gives the same ones for the same seed.
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }
}

/// A line of prose, or one of the few that come back again and again in a text.
fn line(dice: &mut Dice) -> String {
    match dice.roll(12) {
        0 => "* * *".to_owned(),
        1 => "—No.".to_owned(),
        _ => format!("La frase {} del texto {}.", dice.roll(400), dice.roll(400)),
    }
}

/// The lines of a text: paragraphs of one line, stanzas, lists and tables, with one blank line between two and sometimes more.
fn lines(dice: &mut Dice) -> Vec<String> {
    let mut out = Vec::new();
    for _ in 0..=dice.roll(9) {
        let row = |dice: &mut Dice| format!("| {} | {} |", dice.roll(9), line(dice));
        match dice.roll(5) {
            0 => out.extend((0..2 + dice.roll(5)).map(|_| line(dice))),
            1 => out.extend((0..2 + dice.roll(4)).map(|_| format!("- {}", line(dice)))),
            2 => out.extend((0..2 + dice.roll(4)).map(|_| row(dice))),
            _ => out.push(line(dice)),
        }
        out.extend((0..=usize::from(dice.roll(8) == 0)).map(|_| String::new()));
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

/// What somebody does to a text: some lines changed, taken out or added, and whole paragraphs with their blank line.
fn changed(dice: &mut Dice, base: &[String]) -> Vec<String> {
    let mut out = base.to_vec();
    for _ in 0..=dice.roll(4) {
        let at = dice.roll(out.len().max(1));
        match dice.roll(7) {
            0 | 1 => write_more(&mut out, at),
            2 => drop(out.splice(at..(at + 1).min(out.len()), [])),
            3 => out.insert(at, line(dice)),
            4 => {
                out.insert(at, String::new());
                out.insert(at, line(dice));
            }
            5 if at + 1 < out.len() => {
                out.drain(at..at + 2);
            }
            6 if at < out.len() => out[at] = line(dice),
            _ => {}
        }
    }
    out
}

fn write_more(out: &mut [String], at: usize) {
    if let Some(line) = out.get_mut(at).filter(|line| !line.is_empty()) {
        line.push_str(" Y más.");
    }
}

/// What git joins without a question; none when it asks.
fn by_git(folder: &Path, texts: [&str; 3]) -> Result<Option<String>, Box<dyn Error>> {
    for (name, text) in ["base", "ours", "theirs"].into_iter().zip(texts) {
        fs::write(folder.join(name), text)?;
    }
    let out = Command::new("git")
        .args(["merge-file", "-p", "--diff3", "ours", "base", "theirs"])
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    let text = || String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(out.status.success().then(text))
}

/// The base and the two sides of a random life.
fn texts(seed: u64) -> [String; 3] {
    let mut dice = Dice::new(seed);
    let end = ["\n", "\r\n"][dice.roll(8) / 7];
    let last = ["", end][usize::from(dice.roll(8) > 0)];
    let base = lines(&mut dice);
    let (ours, theirs) = (changed(&mut dice, &base), changed(&mut dice, &base));
    [base, ours, theirs].map(|lines| lines.join(end) + last)
}

fn compare(seeds: Range<u64>) -> Test {
    let folder = tempfile::tempdir()?;
    let (mut joined, mut apart) = (0_u32, Vec::new());
    for seed in seeds {
        let [base, ours, theirs] = texts(seed);
        let Some(expected) = by_git(folder.path(), [&base, &ours, &theirs])? else {
            continue;
        };
        joined += 1;
        let found = join_texts(&base, &ours, &theirs).whole();
        if found.as_ref() != Some(&expected) {
            apart.push(format!(
                "seed {seed}\n--base\n{base}\n--ours\n{ours}\n--theirs\n{theirs}\n--git\n{expected}\n--here\n{}",
                found.unwrap_or_else(|| "it asks".to_owned())
            ));
        }
    }
    println!(
        "git joined {joined}, and {} are not the same here",
        apart.len()
    );
    assert!(
        apart.is_empty(),
        "{}",
        apart[..apart.len().min(4)].join("\n======\n")
    );
    Ok(())
}

#[test]
fn what_git_joins_is_joined_to_the_same_bytes() -> Test {
    compare(1..500)
}

#[test]
#[ignore = "a long run, by hand"]
fn what_git_joins_is_joined_to_the_same_bytes_at_length() -> Test {
    compare(500..20_000)
}
