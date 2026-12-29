//! The rule of a join, over versions and question files drawn from a seed: whatever it did not take from both sides has, in the
//! space it leaves, a question she is shown. The question files are of every sort a copy could hold: honest, answered, stale,
//! planted, and removed in the same version.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use super::super::git::Git;
use super::questions::{FOLDER, Holding, showable};
use super::union;
use super::{Asker, Question, QuestionKind, join};

type Made<T> = Result<T, Box<dyn std::error::Error>>;
/// The text of each file of a version.
type Files = BTreeMap<String, String>;

const PATHS: [&str; 3] = ["notes/a.md", "notes/b.md", "notes/c.md"];

struct Dice(u64);

impl Dice {
    fn under(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

fn run(at: &Path, args: &[&str]) -> Made<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(at)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn write(at: &Path, path: &str, text: Option<&String>) -> Made<()> {
    let file = at.join(path);
    let Some(text) = text else {
        if file.exists() {
            fs::remove_file(file)?;
        }
        return Ok(());
    };
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    Ok(fs::write(file, text)?)
}

fn blob(at: &Path, text: &str) -> Made<String> {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("blob");
    fs::write(&file, text)?;
    run(at, &["hash-object", "-w", &file.to_string_lossy()])
}

/// What a side did to a file, and the word it wrote when it wrote one.
fn drawn(dice: &mut Dice, word: &str, was: &str) -> (Option<String>, Option<String>) {
    let mut paragraphs: Vec<String> = was.split("\n\n").map(str::to_owned).collect();
    let at = match dice.under(6) {
        0 | 1 => return (Some(was.to_owned()), None),
        2 => return (None, None),
        3 => 2,
        _ => 0,
    };
    paragraphs[at] = format!(
        "{word} stood by the door.{}",
        if at == 2 { "\n" } else { "" }
    );
    (Some(paragraphs.join("\n\n")), Some(word.to_owned()))
}

fn ids_of(at: &Path, versions: [Option<&String>; 3]) -> Made<[Option<String>; 3]> {
    let mut ids = [None, None, None];
    for (id, text) in ids.iter_mut().zip(versions) {
        *id = text.map(|text| blob(at, text)).transpose()?;
    }
    Ok(ids)
}

/// A question file about a file's versions, of one of the sorts a copy may hold.
fn question(
    dice: &mut Dice,
    at: &Path,
    path: &str,
    versions: [Option<&String>; 3],
    other: &str,
) -> Made<Option<(String, String)>> {
    let [base, ours, theirs] = ids_of(at, versions)?;
    let mut kind = match (&ours, &theirs) {
        (Some(_), Some(_)) => QuestionKind::Passages,
        _ => QuestionKind::Deleted,
    };
    let (mut base, mut ours, mut theirs) = (base, theirs, ours);
    let mut path = path.to_owned();
    let sort = dice.under(8);
    match sort {
        0 => std::mem::swap(&mut ours, &mut theirs),
        1 => (ours, theirs) = (theirs, base.clone()),
        2 => kind = QuestionKind::Whole,
        3 => (ours, theirs) = (Some("1".repeat(40)), None),
        4 => base = Some("2".repeat(40)),
        5 => path = other.to_owned(),
        _ => {}
    }
    let mut id = Question::id_of(&path, kind, [&base, &ours, &theirs]);
    if sort == 6 {
        id = "3".repeat(64);
    }
    let told = Question {
        id,
        path,
        kind,
        asker: Some(["Mac", "iPhone"][dice.under(2) as usize].to_owned()),
        asker_id: Some("x".to_owned()),
        device: Some(["Mac", "iPhone"][dice.under(2) as usize].to_owned()),
        device_id: None,
        asker_at: 1,
        at: 1,
        base,
        ours,
        theirs,
    };
    let text = serde_json::to_string(&told);
    text.map(|text| Some((told.file(), text)))
        .map_err(Into::into)
}

/// One clash drawn: the three versions, and the word each side wrote in each file.
struct Drawn {
    versions: [Files; 3],
    words: Vec<(&'static str, [Option<String>; 2])>,
}

/// Puts a question in some versions: there before and answered on a side, or written by one.
fn hold(dice: &mut Dice, versions: &mut [Files; 3], file: &str, told: &str) {
    let places: &[usize] = match dice.under(6) {
        0 => &[0, 1, 2],
        1 => &[0, 2],
        2 => &[0, 1],
        3 => &[1],
        4 => &[2],
        _ => &[1, 2],
    };
    for &place in places {
        versions[place].insert(file.to_owned(), told.to_owned());
    }
}

fn draw(dice: &mut Dice, at: &Path) -> Made<Drawn> {
    let mut versions = [Files::new(), Files::new(), Files::new()];
    let mut words = Vec::new();
    for (number, path) in PATHS.into_iter().enumerate() {
        let was = format!("First of {number}.\n\nThe middle stays.\n\nLast of {number}.\n");
        let (ours, mine) = drawn(dice, &format!("mine{number}"), &was);
        let (theirs, other) = drawn(dice, &format!("other{number}"), &was);
        words.push((path, [mine, other]));
        let texts = [Some(was), ours, theirs];
        for (version, text) in versions.iter_mut().zip(&texts) {
            if let Some(text) = text {
                version.insert(path.to_owned(), text.clone());
            }
        }
        let other_path = PATHS[(number + 1) % PATHS.len()];
        for _ in 0..dice.under(3) {
            let clash = texts.each_ref().map(Option::as_ref);
            if let Some((file, told)) = question(dice, at, path, clash, other_path)? {
                hold(dice, &mut versions, &file, &told);
            }
        }
    }
    Ok(Drawn { versions, words })
}

/// Records the three versions, each with the names it says whatever this disk makes of them, and leaves this device's on disk.
fn commits(at: &Path, versions: &[Files; 3]) -> Made<[String; 3]> {
    let [base, ours, theirs] = versions;
    let first = tree_commit(at, base, None)?;
    let mine = tree_commit(at, ours, Some(&first))?;
    let other = tree_commit(at, theirs, Some(&first))?;
    run(at, &["update-ref", "refs/heads/main", &mine])?;
    for (path, text) in ours {
        write(at, path, Some(text))?;
    }
    Ok([first, mine, other])
}

fn tree_commit(at: &Path, files: &Files, parent: Option<&str>) -> Made<String> {
    run(at, &["read-tree", "--empty"])?;
    for (path, text) in files {
        let entry = format!("100644,{},{path}", blob(at, text)?);
        let apart = [
            "-c",
            "core.ignorecase=false",
            "update-index",
            "--add",
            "--cacheinfo",
        ];
        run(at, &[&apart[..], &[&entry]].concat())?;
    }
    let tree = run(at, &["write-tree"])?;
    let who = ["-c", "user.name=T", "-c", "user.email=t@localhost"];
    let mut args = vec!["commit-tree", tree.as_str(), "-m", "v"];
    if let Some(parent) = parent {
        args.extend(["-p", parent]);
    }
    run(at, &[&who[..], &args].concat())
}

/// What the space would hold once these are joined; none when nothing of the join lands.
fn joined_at(at: &Path, [first, mine, other]: &[String; 3]) -> Option<Files> {
    let asker = Asker {
        name: "Mac",
        id: "mac",
    };
    let made = [Some(first.as_str()), Some(mine), Some(other)];
    let who = (Some("iPhone".to_owned()), 2);
    let join = join(&Git::new(at), made, who, asker)?;
    let mut after: Files = Files::new();
    let listed = run(at, &["ls-tree", "-r", "--name-only", mine]).ok()?;
    for path in listed.lines() {
        let held = run(at, &["cat-file", "blob", &format!("{mine}:{path}")]);
        // One git cannot read is still the file on disk, which a join that changes nothing of it never asks git for.
        let held = held.or_else(|_| fs::read_to_string(at.join(path)));
        after.insert(path.to_owned(), held.unwrap_or_default());
    }
    for side in join.writes {
        // What a write expects to find must be what is there, or the landing is refused turn after turn.
        let there = fs::read(at.join(&side.path)).ok();
        assert!(
            side.was == there,
            "{} is expected to hold {:?} and holds {:?}",
            side.path,
            side.was,
            there
        );
        match side.now {
            Some(now) => after.insert(side.path, String::from_utf8_lossy(&now).into_owned()),
            None => after.remove(&side.path),
        };
    }
    Some(after)
}

/// The questions she would be shown in the space the join leaves.
fn shown(at: &Path, after: &Files, tip: &str) -> Vec<Question> {
    let read = after
        .iter()
        .filter(|(path, _)| path.starts_with(FOLDER))
        .filter_map(|(path, told)| {
            let question = Question::read(told.as_bytes())?;
            (question.file() == *path).then_some(question)
        })
        .collect();
    let holds = |path: &str| after.contains_key(path);
    let holding = Holding {
        tip: Some(tip),
        holds: &holds,
    };
    showable(&Git::new(at), read, &holding)
        .into_iter()
        .map(|(question, _)| question)
        .collect()
}

/// What one join came to, to be held against the rule.
struct Told<'a> {
    at: &'a Path,
    seed: u64,
    versions: &'a [Files; 3],
    after: &'a Files,
    asked: &'a [Question],
}

impl Told<'_> {
    fn says(&self, id: Option<&String>, word: &str) -> bool {
        let blob = id.map(|id| run(self.at, &["cat-file", "blob", id]));
        matches!(blob, Some(Ok(text)) if text.contains(word))
    }

    fn holds(&self, path: &str, side: usize, word: &str) {
        let (seed, versions, after) = (self.seed, self.versions, self.after);
        let in_text = after.get(path).is_some_and(|text| text.contains(word));
        let in_question = self.asked.iter().any(|question| {
            question.path == path
                && (self.says(question.ours.as_ref(), word)
                    || self.says(question.theirs.as_ref(), word))
        });
        assert!(
            in_text || in_question,
            "seed {seed}: {word} of {path} is nowhere: {versions:#?} {after:#?}"
        );
        // The other side deleted what this one changed: that deletion is asked about.
        if !versions[2 - side].contains_key(path) {
            let about = |question: &Question| {
                question.path == path && question.kind == QuestionKind::Deleted
            };
            assert!(
                self.asked.iter().any(about),
                "seed {seed}: the deletion of {path} is not asked: {versions:#?}"
            );
        }
    }
}

fn holds_the_rule(seed: u64) -> Made<()> {
    let folder = tempfile::tempdir()?;
    let at = folder.path();
    run(at, &["init", "-q", "-b", "main"])?;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let Drawn { versions, words } = draw(&mut dice, at)?;
    let made = commits(at, &versions)?;
    let after = joined_at(at, &made).ok_or("no join")?;
    let tip = made[2].clone();
    let asked = shown(at, &after, &tip);
    let told = Told {
        at,
        seed,
        versions: &versions,
        after: &after,
        asked: &asked,
    };
    for (path, words) in words {
        for (side, word) in words.iter().enumerate() {
            if let Some(word) = word {
                told.holds(path, side, word);
            }
        }
    }
    Ok(())
}

#[test]
fn what_a_join_did_not_take_from_both_is_asked_whatever_the_copy_holds() -> Made<()> {
    (1..=24).try_for_each(holds_the_rule)
}

#[test]
#[ignore = "the long run of the same rule"]
fn what_a_join_did_not_take_from_both_is_asked_over_many_seeds() -> Made<()> {
    (25..=600).try_for_each(holds_the_rule)
}

/// Takes away the object git keeps this content in.
fn lose(at: &Path, text: &str) -> Made<()> {
    let id = blob(at, text)?;
    Ok(fs::remove_file(
        at.join(".git/objects").join(&id[..2]).join(&id[2..]),
    )?)
}

/// The three versions of one file that each of the ways a join reads a content goes through.
const BRANCHES: [[Option<&str>; 3]; 4] = [
    // Only the other side changed it.
    [Some("was\n"), Some("was\n"), Some("theirs\n")],
    // Deleted here, changed there.
    [Some("was\n"), None, Some("theirs\n")],
    // Both changed it, and this side's cannot be read.
    [Some("was\n"), Some("ours\n"), Some("theirs\n")],
    // Both made it.
    [None, Some("ours\n"), Some("theirs\n")],
];

/// A content that cannot be read is no file deleted: nothing of the join lands.
#[test]
fn a_content_that_cannot_be_read_ends_the_join_with_nothing_landed() -> Made<()> {
    for branch in BRANCHES {
        for lost in ["theirs\n", "ours\n"] {
            if !branch.contains(&Some(lost)) {
                continue;
            }
            let folder = tempfile::tempdir()?;
            let at = folder.path();
            run(at, &["init", "-q", "-b", "main"])?;
            let versions = branch.map(|text| {
                let held = text.map(|text| ("notes/a.md".to_owned(), text.to_owned()));
                held.into_iter().collect::<Files>()
            });
            let made = commits(at, &versions)?;
            lose(at, lost)?;
            assert!(
                joined_at(at, &made).is_none(),
                "{branch:?} without {lost:?}"
            );
        }
    }
    Ok(())
}

/// Three versions of a space: what was there, and what each side made of it.
fn sides(dice: &mut Dice) -> Made<[Files; 3]> {
    let mut versions = [Files::new(), Files::new(), Files::new()];
    for version in &mut versions {
        version.insert("vivarium.yml".to_owned(), "name: Tidewater\n".to_owned());
    }
    let names = ["a.png", "b.json", "c.jsonl", "d.md"];
    for (number, name) in names.into_iter().enumerate() {
        side_by_side(dice, &mut versions, number, name);
    }
    conversations(dice, &mut versions)?;
    Ok(versions)
}

fn side_by_side(dice: &mut Dice, versions: &mut [Files; 3], number: usize, name: &str) {
    let made = |who: &str| match number {
        0 => format!("\0{who}"),
        1 => format!("{{\"{who}\": 1}}\n"),
        _ => format!("{who} line\n"),
    };
    let was = made("was");
    versions[0].insert(format!("notes/{name}"), was.clone());
    for (side, who) in [(1, "mine"), (2, "other")] {
        let path = format!("notes/{name}");
        match dice.under(5) {
            0 => {}
            1 => drop(versions[side].insert(path, made(who))),
            // The same name spelled another way, beside the first, as another disk would hold it.
            // Only the other side: what this disk holds has one spelling, which the sweep before a join records.
            2 if side == 2 => {
                versions[side].insert(path, was.clone());
                versions[side].insert(format!("notes/{}", name.to_uppercase()), made(who));
            }
            _ => drop(versions[side].insert(path, was.clone())),
        }
    }
}

fn assert_no_file_is_gone(seed: u64, versions: &[Files; 3], after: &Files) {
    let [base, ours, theirs] = versions;
    for path in base.keys() {
        let low = path.to_lowercase();
        let there = |files: &Files| files.keys().any(|name| name.to_lowercase() == low);
        if there(ours) && there(theirs) {
            assert!(
                there(after),
                "seed {seed}: {path} is gone: {versions:#?} {after:#?}"
            );
        }
    }
}

fn assert_no_side_is_gone(
    at: &Path,
    seed: u64,
    versions: &[Files; 3],
    (after, tip): (&Files, &str),
) {
    let [_, ours, theirs] = versions;
    for (path, text) in ours.iter().chain(theirs) {
        let word = ["mine", "other"]
            .into_iter()
            .find(|word| text.contains(word));
        let kept = |word: &str| after.values().any(|held| held.contains(word));
        let asked = || {
            shown(at, after, tip)
                .iter()
                .any(|q| q.path.eq_ignore_ascii_case(path))
        };
        assert!(
            word.is_none_or(|word| kept(word) || asked()),
            "seed {seed}: {path} {text:?} is nowhere: {versions:#?} {after:#?}"
        );
    }
}

/// Each side's bytes stay somewhere, and no file goes that no side deleted: files that are no text, names spelled two ways and
/// records among them.
fn keeps_every_file(seed: u64) -> Made<()> {
    let folder = tempfile::tempdir()?;
    let at = folder.path();
    run(at, &["init", "-q", "-b", "main"])?;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let versions = sides(&mut dice)?;
    let made = commits(at, &versions)?;
    let lost = dice.under(6) == 0;
    if lost {
        let contents: Vec<&String> = versions.iter().flat_map(Files::values).collect();
        lose(at, contents[dice.under(contents.len() as u64) as usize])?;
    }
    let Some(after) = joined_at(at, &made) else {
        assert!(lost, "seed {seed}: no join: {versions:#?}");
        return Ok(());
    };
    assert_no_file_is_gone(seed, &versions, &after);
    assert_no_side_is_gone(at, seed, &versions, (&after, &made[2]));
    Ok(())
}

#[test]
fn no_file_disappears_unless_a_side_deleted_it() -> Made<()> {
    (1..=40).try_for_each(keeps_every_file)
}

#[test]
#[ignore = "the long run of the same property"]
fn no_file_disappears_over_many_seeds() -> Made<()> {
    (41..=800).try_for_each(keeps_every_file)
}

/// A conversation renamed on neither side, one or both, with the one kept beside it sometimes there already, on a side, having
/// gone on.
fn conversations(dice: &mut Dice, versions: &mut [Files; 3]) -> Made<()> {
    let id = "0f8b6c1e-2222-4a4a-9b9b-123456789abc";
    let folder = "work/.vivarium/conversations";
    let told = |title: &str| format!("{{\"id\": \"{id}\", \"title\": \"{title}\"}}");
    let titles = ["The door", "The lamp", "The tide"];
    let mine = titles[dice.under(3) as usize];
    let other = titles[dice.under(3) as usize];
    for (version, title) in versions.iter_mut().zip(["The door", mine, other]) {
        version.insert(format!("{folder}/{id}.json"), told(title));
    }
    let twin = union::other_name(
        Some(told("The door").as_bytes()),
        told(mine).as_bytes(),
        told(other).as_bytes(),
    );
    let Some((twin, holds)) = twin else {
        return Ok(());
    };
    let gone_on = String::from_utf8(holds)?.replace('{', "{\"turns\": [1],");
    let places: &[usize] = match dice.under(5) {
        0 => &[1],
        1 => &[2],
        2 => &[0, 1, 2],
        3 => &[1, 2],
        _ => &[],
    };
    for &place in places {
        versions[place].insert(format!("{folder}/{twin}.json"), gone_on.clone());
    }
    Ok(())
}
