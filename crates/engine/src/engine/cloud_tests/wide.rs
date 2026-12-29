//! Three devices and a long run drawn from a seed over everything a space holds: notes, a part and a branch with others under
//! it, a second tree, comments, properties, answers that contradict, a save in the middle of a landing, a locked file, cut
//! turns and clocks that are wrong. Every word is one of its own and leaves only when she takes it out: at the end the three hold
//! the same, and each word she did not take out is in a file or in a question.

use std::collections::BTreeSet;

use super::super::cloud::land::{DURING, STEPS_LEFT};
use super::probes::readable;
use super::*;
use crate::comments::{CommentAction, CommentRange};
use crate::store::SKEW;

const DAY: i64 = 86_400;
const NOTES: &str = "tidewater/notes";
const ACT: &str = "tidewater/branches/act";

struct Run {
    devices: Vec<Device>,
    dice: u64,
    said: u32,
    skew: [i64; 3],
    /// The iPad does nothing with the copy until this step: a device that comes back weeks later.
    away: usize,
    step: usize,
    written: BTreeSet<String>,
    taken_out: BTreeSet<String>,
    locked: BTreeSet<(usize, String)>,
}

fn words(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| word.starts_with('w') && word.ends_with('x'))
        .map(str::to_owned)
        .collect()
}

/// The files she sees under `folder`, by their path from it.
fn seen(root: &Path, folder: &str) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(root.join(folder)) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{folder}/{name}");
        let path = path.trim_start_matches('/').to_owned();
        match entry.file_type() {
            // What stays on a device is no part of what the three share.
            _ if name.starts_with('.') || path == "redes" => {}
            Ok(kind) if kind.is_dir() => found.extend(seen(root, &path)),
            Ok(kind) if kind.is_file() => found.push(path),
            _ => {}
        }
    }
    found.sort();
    found
}

fn flags(file: &Path, flag: &str) {
    let _ = Command::new("chflags").arg(flag).arg(file).status();
}

impl Run {
    fn under(&mut self, sides: u64) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        self.dice % sides
    }

    fn word(&mut self) -> String {
        self.said += 1;
        let word = format!("w{}x", self.said);
        self.written.insert(word.clone());
        word
    }

    fn root(&self, at: usize) -> PathBuf {
        self.devices[at].root.clone()
    }

    fn drawn(&mut self, at: usize, folder: &str) -> Option<String> {
        let files = seen(&self.devices[at].root, folder);
        let drawn = self.under(files.len().max(1) as u64) as usize;
        files.get(drawn).cloned()
    }

    /// One paragraph of a text says something else, or one more is added.
    fn say_in(&mut self, at: usize, path: &str) {
        let word = self.word();
        let file = self.root(at).join(path);
        let text = fs::read_to_string(&file).unwrap_or_default();
        let mut paragraphs: Vec<String> =
            text.trim_end().split("\n\n").map(str::to_owned).collect();
        let drawn = self.under(paragraphs.len() as u64 + 2) as usize;
        let taken = paragraphs
            .get_mut(drawn)
            // The head of a file stays a head.
            .filter(|paragraph| !paragraph.starts_with("---"))
            .map(|paragraph| std::mem::replace(paragraph, format!("{word}.")));
        match &taken {
            Some(old) => self.taken_out.extend(words(old)),
            None => paragraphs.push(format!("{word}.")),
        }
        let told = format!("{}\n", paragraphs.join("\n\n"));
        let made = file.parent().map(fs::create_dir_all);
        if !matches!(made, Some(Ok(()))) || fs::write(&file, told).is_err() {
            self.written.remove(&word);
            self.taken_out.extend(words(&taken.unwrap_or_default()));
        }
    }

    fn note(&mut self, at: usize) {
        let path = match self.drawn(at, NOTES).filter(|_| self.under(4) > 0) {
            Some(path) => path,
            None => format!("{NOTES}/n{}.md", self.under(5)),
        };
        self.say_in(at, &path);
    }

    /// A text of the part, of the branch and what is under it, or of the second tree.
    fn elsewhere(&mut self, at: usize) {
        let path = match self.under(5) {
            0 => PART.to_owned(),
            1 => format!("{ACT}/index.md"),
            2 => format!("{ACT}/c{}.md", self.under(3)),
            3 => format!("neap/notes/s{}.md", self.under(2)),
            _ => "neap/index.md".to_owned(),
        };
        if path.starts_with("neap/") && !self.root(at).join("neap/index.md").exists() {
            let _ = write(&self.root(at), "neap/index.md", "---\ntitle: Neap\n---\n");
        }
        self.say_in(at, &path);
    }

    /// She takes a thing out: a file, a branch with all under it, or a tree.
    fn take_out(&mut self, at: usize) {
        let thing = match self.under(5) {
            0 => PART.to_owned(),
            1 => ACT.to_owned(),
            2 => "neap".to_owned(),
            _ => self.drawn(at, NOTES).unwrap_or_else(|| PART.to_owned()),
        };
        let there = self.root(at).join(&thing);
        let files = if there.is_dir() {
            seen(&self.devices[at].root, &thing)
        } else {
            vec![thing]
        };
        for path in files {
            let file = self.root(at).join(path);
            let said = fs::read_to_string(&file).unwrap_or_default();
            if fs::remove_file(file).is_ok() {
                self.taken_out.extend(words(&said));
            }
        }
        if there.is_dir() {
            let _ = fs::remove_dir_all(there);
        }
    }

    fn relocate(&mut self, at: usize) {
        let Some(path) = self.drawn(at, NOTES) else {
            return;
        };
        let name = path.rsplit('/').next().unwrap_or("n.md").to_owned();
        let folder = if path.contains("/kept/") {
            NOTES.to_owned()
        } else {
            format!("{NOTES}/kept")
        };
        let root = self.root(at);
        let to = root.join(&folder).join(name);
        if fs::create_dir_all(root.join(&folder)).is_ok() && !to.exists() {
            let _ = fs::rename(root.join(&path), to);
        }
    }

    /// A private note on the part, as the app writes one.
    fn comment(&mut self, at: usize) {
        let device = &self.devices[at];
        let Ok(view) = device.engine.open_branch("tidewater", "branches/part-1.md") else {
            return;
        };
        let word = self.word();
        let action = CommentAction::Note {
            id: format!("dbe172ff-504d-4612-9b67-a0d62cd4{:04}", self.said),
            ranges: vec![CommentRange {
                block_id: "b0".to_owned(),
                start: 0,
                end: 2,
            }],
            text: format!("{word}."),
        };
        let done = self.devices[at].engine.comment_action(
            "tidewater",
            "branches/part-1.md",
            &view.revision,
            action,
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        );
        if done.is_err() {
            self.written.remove(&word);
        }
    }

    /// A property of Nora takes another value.
    fn property(&mut self, at: usize) {
        let file = self.root(at).join(NORA);
        let Ok(text) = fs::read_to_string(&file) else {
            return;
        };
        let values: Vec<&str> = text
            .lines()
            .filter(|line| line.trim_start().starts_with("- value:"))
            .collect();
        let drawn = self.under(values.len().max(1) as u64) as usize;
        let Some(old) = values.get(drawn).map(|line| (*line).to_owned()) else {
            return;
        };
        let word = self.word();
        let new = format!("      - value: {word}");
        if fs::write(&file, text.replacen(&old, &new, 1)).is_ok() {
            self.taken_out.extend(words(&old));
        } else {
            self.written.remove(&word);
        }
    }

    fn answer(&mut self, at: usize) -> Test {
        let questions = self.devices[at].status().questions;
        if questions.is_empty() {
            return Ok(());
        }
        let question = &questions[self.under(questions.len() as u64) as usize];
        let answers = [
            CloudAnswer::Mine,
            CloudAnswer::Theirs,
            CloudAnswer::Both,
            CloudAnswer::Keep,
            CloudAnswer::Remove,
        ];
        let answer = answers[self.under(5) as usize];
        let before: BTreeSet<String> = words(&readable(&self.devices[at])?).into_iter().collect();
        let engine = &self.devices[at].engine;
        if engine.answer_cloud_question(&question.id, answer).is_ok() {
            // What she could read and reads no more, she chose to lose.
            let after: BTreeSet<String> =
                words(&readable(&self.devices[at])?).into_iter().collect();
            self.taken_out.extend(before.difference(&after).cloned());
        }
        Ok(())
    }

    /// Her save while a landing writes.
    fn turn_with_a_save(&mut self, at: usize) {
        let word = self.word();
        let path = format!("{NOTES}/saved-{}.md", self.said);
        let (root, text) = (self.root(at), format!("{word}.\n"));
        let saved = path.clone();
        DURING.set(Some((
            "landing",
            Box::new(move || {
                let _ = write(&root, &saved, &text);
            }),
        )));
        self.devices[at].catch_up();
        if DURING.take().is_some() {
            self.written.remove(&word);
        }
    }

    fn cut_turn(&mut self, at: usize) {
        STEPS_LEFT.set(Some(self.under(4) as u32));
        self.devices[at].catch_up();
        STEPS_LEFT.set(None);
    }

    fn lock(&mut self, at: usize) {
        if let Some(path) = self.drawn(at, NOTES) {
            flags(&self.root(at).join(&path), "uchg");
            self.locked.insert((at, path));
        }
    }

    fn unlock(&mut self) {
        for (at, path) in std::mem::take(&mut self.locked) {
            flags(&self.root(at).join(path), "nouchg");
        }
    }

    /// Two devices say something else of one note before either has heard of the other.
    fn clash(&mut self, at: usize) {
        let path = self.drawn(at, NOTES).filter(|_| self.under(3) > 0);
        let path = path.unwrap_or_else(|| PART.to_owned());
        let other = (at + 1 + self.under(2) as usize) % 3;
        for device in [at, other] {
            SKEW.set(self.skew[device]);
            if self.root(device).join(&path).exists() {
                self.say_in(device, &path);
            }
        }
        for device in [at, other] {
            SKEW.set(self.skew[device]);
            self.turn(device, 2);
        }
    }

    fn turn(&mut self, at: usize, what: u64) {
        if at == 2 && self.step < self.away {
            return;
        }
        match what {
            0 => self.cut_turn(at),
            1 => self.turn_with_a_save(at),
            _ => self.devices[at].catch_up(),
        }
    }

    fn step(&mut self) -> Test {
        let at = self.under(3) as usize;
        SKEW.set(self.skew[at]);
        match self.under(24) {
            drawn @ 0..=8 => self.edit(at, drawn),
            9..=10 | 18 => self.answer(at)?,
            11 => self.lock(at),
            12 => self.unlock(),
            15..=17 => self.clash(at),
            drawn => self.turn(at, drawn.saturating_sub(13)),
        }
        SKEW.set(0);
        Ok(())
    }

    /// She changes something on the device.
    fn edit(&mut self, at: usize, drawn: u64) {
        match drawn {
            0..=2 => self.note(at),
            3..=4 => self.elsewhere(at),
            5 => self.take_out(at),
            6 => self.relocate(at),
            7 => self.comment(at),
            _ => self.property(at),
        }
    }

    fn ends(&mut self, seed: u64) -> Test {
        self.unlock();
        for _ in 0..5 {
            for (at, device) in self.devices.iter().enumerate() {
                SKEW.set(self.skew[at]);
                device.catch_up();
            }
        }
        SKEW.set(0);
        let first = seen(&self.devices[0].root, "");
        for device in &self.devices {
            let status = device.status();
            if status.state != CloudState::UpToDate {
                return Err(format!("seed {seed}: {}: {status:?}", device.name).into());
            }
            self.holds_as(seed, device, &first)?;
            self.nothing_is_missing(seed, device)?;
        }
        Ok(())
    }

    fn holds_as(&self, seed: u64, device: &Device, first: &[String]) -> Test {
        let files = seen(&device.root, "");
        if files != first {
            let other: Vec<&String> = files.iter().filter(|path| !first.contains(path)).collect();
            let missing: Vec<&String> = first.iter().filter(|path| !files.contains(path)).collect();
            return Err(format!(
                "seed {seed}: {} has {other:?} and lacks {missing:?}",
                device.name
            )
            .into());
        }
        let differs = first.iter().find(|path| {
            fs::read(device.root.join(path)).ok() != fs::read(self.devices[0].root.join(path)).ok()
        });
        match differs {
            Some(path) => Err(format!("seed {seed}: {} differs at {path}", device.name).into()),
            None => Ok(()),
        }
    }

    fn nothing_is_missing(&self, seed: u64, device: &Device) -> Test {
        let said: BTreeSet<String> = words(&readable(device)?).into_iter().collect();
        let gone: Vec<String> = self
            .written
            .iter()
            .filter(|word| !said.contains(*word) && !self.taken_out.contains(*word))
            .map(|word| format!("{word} (in a version: {})", self.in_a_version(word)))
            .collect();
        match gone.is_empty() {
            true => Ok(()),
            false => Err(format!("seed {seed}: {}: nowhere to read: {gone:?}", device.name).into()),
        }
    }

    fn in_a_version(&self, word: &str) -> bool {
        let whole = format!("{word}([^0-9a-z]|$)");
        self.devices.iter().any(|device| {
            let args = ["log", "--all", "--format=%H", "-E", "-G", whole.as_str()];
            git(&device.root, &args).is_ok_and(|found| !found.trim().is_empty())
        })
    }
}

fn three(seed: u64) -> Made<(Remote, Run)> {
    let (remote, mac, phone) = pair()?;
    mac.write(&format!("{ACT}/index.md"), "---\ntype: part\n---\n\nAct.\n")?;
    mac.write("neap/index.md", "---\ntitle: Neap\n---\n")?;
    mac.catch_up();
    phone.catch_up();
    let pad = Device::brought("iPad", &remote)?;
    let run = Run {
        devices: vec![mac, phone, pad],
        dice: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        said: 0,
        skew: if seed.is_multiple_of(2) {
            [DAY, -DAY, 0]
        } else {
            [0; 3]
        },
        away: 0,
        step: 0,
        written: BTreeSet::new(),
        taken_out: BTreeSet::new(),
        locked: BTreeSet::new(),
    };
    Ok((remote, run))
}

fn run(seed: u64, steps: usize) -> Test {
    let (_remote, mut run) = three(seed)?;
    run.away = if seed.is_multiple_of(3) { steps / 2 } else { 0 };
    for step in 0..steps {
        run.step = step;
        run.step()?;
    }
    let ended = run.ends(seed);
    run.unlock();
    ended
}

#[test]
fn e132_three_devices_over_the_whole_space_drawn_from_a_seed() -> Test {
    run(1, 40)
}

#[test]
#[ignore = "the long run"]
fn e132_three_devices_over_the_whole_space_drawn_from_many_seeds() {
    let steps = std::env::var("STEPS").map_or(120, |told| told.parse().unwrap_or(120));
    let failed: Vec<String> = (1..=12)
        .filter_map(|seed| {
            let ran = std::panic::catch_unwind(|| run(seed, steps).map_err(|e| e.to_string()));
            let told = match ran {
                Ok(Ok(())) => None,
                Ok(Err(error)) => Some(error),
                Err(_) => Some(format!("seed {seed}: see above")),
            };
            eprintln!("SEED {seed} {}", told.as_deref().unwrap_or("ok"));
            told
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
