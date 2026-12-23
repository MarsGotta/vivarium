//! One life of a phone and its Mac: what the author has done on each side, and what the model remembers of it to check the next sync.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

use super::super::lossy::{Lossy, Plan, lossy, syncs};
use super::super::*;
use super::{BOTH, Edit, On, Step, To, fail};
use crate::comments::{CommentAction, CommentRange, CommentReason};
use crate::payload::{Block, BlockEdit, Run};

pub(super) type Texts = BTreeMap<String, String>;
/// Each note: the part it is of, and what it says and how it stands.
pub(super) type Notes = BTreeMap<String, (String, String)>;
/// Each recording, with how many times it is there.
pub(super) type Takes = BTreeMap<String, usize>;
pub(super) type Read<T> = Result<T, Box<dyn Error>>;

/// Something she saves while a sync runs: the plan that does it, the part, its marker, and whether it was written.
type Meanwhile = (Plan, usize, String, Arc<AtomicBool>);

/// What a side held before something happened.
pub(super) struct Held {
    pub(super) texts: [Texts; 2],
    pub(super) notes: [Notes; 2],
    pub(super) takes: [Takes; 2],
}

/// A recording: two of them are more than one round of a sync takes.
const TAKE: usize = 2 * 1024 * 1024 + 1;

const HEAD: &str = "---\ntype: Branch\nx-vivarium-level: part\n---\n\n";
const DAY: &str = "2026-12-21";
const NOW: &str = "2026-12-21T10:00:00Z";
/// Words for sentences that are not like one another.
const WORDS: [&str; 40] = [
    "farera", "marea", "escalera", "lámpara", "puerto", "gaviota", "niebla", "remo", "cuerda",
    "ventana", "carta", "abuela", "barco", "sal", "viento", "tejado", "llave", "espejo", "cocina",
    "arena", "campana", "reloj", "vela", "ancla", "rumbo", "orilla", "tormenta", "silencio",
    "luna", "faro", "pan", "mesa", "piedra", "camino", "sombra", "fuego", "agua", "cielo", "noche",
    "invierno",
];

pub(super) struct Life {
    pub(super) world: World,
    host: Arc<Lossy>,
    next: usize,
    /// What each part is, by its path inside its work: it is the same wherever it goes.
    who: BTreeMap<String, usize>,
    /// Markers she took out herself on a side, or in the version she did not choose.
    pub(super) gone: BTreeSet<String>,
    /// Markers that went with a whole file, or a paragraph she moved: an edit of it on the other side may bring them back.
    pub(super) may_return: BTreeSet<String>,
    /// What both sides last held of each part.
    pub(super) agreed: BTreeMap<usize, String>,
    pub(super) deleted: BTreeSet<usize>,
    /// Every path the phone was based on at the end of a sync.
    pub(super) met: BTreeSet<String>,
    /// The app told her that a part stays beside another it could be, and all that comes after is hers to undo.
    pub(super) told_twice: bool,
    pub(super) log: Vec<String>,
}

pub(super) fn texts(side: &Side) -> Read<Texts> {
    let files = tree(side.root.path())?.into_iter();
    Ok(files
        .filter(|(path, _)| path.ends_with(".md"))
        .map(|(path, bytes)| (path, String::from_utf8_lossy(&bytes).into_owned()))
        .collect())
}

/// Each marker in some texts, with how many times it is there.
pub(super) fn marks<'a>(texts: impl IntoIterator<Item = &'a String>) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for text in texts {
        for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
            if word.starts_with("mk") && word.len() == 7 {
                *found.entry(word.to_owned()).or_insert(0) += 1;
            }
        }
    }
    found
}

fn in_work(path: &str) -> Option<&str> {
    path.split_once('/').map(|(_, inside)| inside)
}

/// The parts of the works, in order.
pub(super) fn parts(texts: &Texts) -> Vec<String> {
    let is_part = |path: &&String| in_work(path).is_some_and(|file| file.starts_with("branches/"));
    texts.keys().filter(is_part).cloned().collect()
}

fn paragraphs(text: &str) -> (String, Vec<String>) {
    let body = vivarium_core::split(text).body;
    let front = text[..text.len() - body.len()].to_owned();
    let list = body.split("\n\n").map(|p| p.trim_matches('\n').to_owned());
    (front, list.filter(|p| !p.is_empty()).collect())
}

fn joined(front: &str, list: &[String]) -> String {
    let front = front.trim_end_matches('\n');
    format!("{front}\n\n{}\n", list.join("\n\n"))
}

/// Writes a part's paragraphs, as the editor saves them or as another program does. A paragraph she did not touch goes as the editor
/// sends it; the others are written anew.
fn write(engine: &Engine, root: &Path, path: &str, list: &[String], by_the_editor: bool) -> Test {
    let before = fs::read_to_string(root.join(path))?;
    let (front, was) = paragraphs(&before);
    if !by_the_editor {
        return Ok(fs::write(root.join(path), joined(&front, list))?);
    }
    let (work, part) = path.split_once('/').ok_or("not a part")?;
    let shown = engine.open_branch(work, part)?;
    let mut old: Vec<Option<Block>> = shown.blocks.into_iter().map(Some).collect();
    let mut edit = |(at, text): (usize, &String)| {
        let same = was.iter().position(|w| w == text);
        let block = same.and_then(|at| old.get_mut(at)).and_then(Option::take);
        block.map_or_else(
            || BlockEdit::Paragraph {
                id: (list.len() == was.len()).then(|| format!("b{at}")),
                runs: vec![Run {
                    text: text.clone(),
                    ..Default::default()
                }],
            },
            Block::unchanged_edit,
        )
    };
    let edits = list.iter().enumerate().map(&mut edit).collect();
    engine.save_branch(work, part, edits, &shown.revision, false, None)?;
    Ok(())
}

impl Life {
    /// A phone and a Mac that hold the same work, with three parts of four paragraphs.
    pub(super) async fn begin() -> Read<Self> {
        let (world, host) = lossy().await?;
        let mut life = Self {
            world,
            host,
            next: 0,
            who: BTreeMap::new(),
            gone: BTreeSet::new(),
            may_return: BTreeSet::new(),
            agreed: BTreeMap::new(),
            met: BTreeSet::new(),
            told_twice: false,
            deleted: BTreeSet::new(),
            log: Vec::new(),
        };
        life.who.insert("branches/part-1.md".to_owned(), 0);
        for _ in 1..=3 {
            life.create(On::Mac, 4)?;
        }
        life.world.sync().await?;
        life.agree(&life.both()?, None)?;
        Ok(life)
    }

    pub(super) fn side(&self, on: On) -> &Side {
        match on {
            On::Phone => &self.world.phone,
            On::Mac => &self.world.mac,
        }
    }

    /// What each side holds now, the phone's first.
    pub(super) fn both(&self) -> Read<[Texts; 2]> {
        Ok([texts(&self.world.phone)?, texts(&self.world.mac)?])
    }

    pub(super) fn part_at(&self, path: &str) -> Option<usize> {
        self.who.get(in_work(path)?).copied()
    }

    /// What some texts say of a part, wherever it is.
    pub(super) fn text_of<'a>(&self, texts: &'a Texts, part: usize) -> Option<&'a String> {
        let at = texts
            .iter()
            .find(|(path, _)| self.part_at(path) == Some(part));
        at.map(|(_, text)| text)
    }

    fn number(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    fn sentence(&mut self) -> String {
        let n = self.number();
        let word = |k: usize| WORDS[(n * 7 + k * (n % 11 + 3)) % WORDS.len()];
        format!(
            "La {} mk{n:05} {} {} {} y {}.",
            word(1),
            word(2),
            word(3),
            word(4),
            word(5)
        )
    }

    /// One of the parts of a side, by number; none when it has none.
    fn one_part(&self, on: On, which: usize) -> Read<Option<String>> {
        let all = parts(&texts(self.side(on))?);
        Ok((!all.is_empty()).then(|| all[which % all.len()].clone()))
    }

    fn says(&mut self, what: impl std::fmt::Display) {
        self.log.push(format!("    {what}"));
    }

    fn takes(&self, on: On) -> Read<Takes> {
        let mut found = Takes::new();
        for path in tree(self.side(on).root.path())?.into_keys() {
            if let Some((_, name)) = path.rsplit_once('/').filter(|_| path.ends_with(".m4a")) {
                *found.entry(name.to_owned()).or_insert(0) += 1;
            }
        }
        Ok(found)
    }

    /// Everything both sides hold now.
    pub(super) fn held(&self) -> Read<Held> {
        Ok(Held {
            texts: self.both()?,
            notes: [self.notes(On::Phone)?, self.notes(On::Mac)?],
            takes: [self.takes(On::Phone)?, self.takes(On::Mac)?],
        })
    }

    fn record(&mut self, on: On) -> Test {
        let folder = format!("{}/media", self.work(on)?);
        fs::create_dir_all(self.side(on).path(&folder))?;
        for _ in 0..2 {
            let n = self.number();
            let mut bytes = vec![0; TAKE];
            bytes[..8].copy_from_slice(&(n as u64).to_be_bytes());
            fs::write(self.side(on).path(&format!("{folder}/toma-{n}.m4a")), bytes)?;
        }
        Ok(())
    }

    fn create(&mut self, on: On, sentences: usize) -> Test {
        let list: Vec<String> = (0..sentences).map(|_| self.sentence()).collect();
        let n = self.number();
        let inside = format!("branches/nueva-{n}.md");
        let work = self.work(on)?;
        fs::write(
            self.side(on).path(&format!("{work}/{inside}")),
            joined(HEAD, &list),
        )?;
        self.who.insert(inside.clone(), n);
        self.says(format!("{on:?} {work}/{inside}"));
        Ok(())
    }

    /// The folder the work has on a side.
    fn work(&self, on: On) -> Read<String> {
        let path = self.one_part(on, 0)?.ok_or("no parts")?;
        Ok(path.split_once('/').ok_or("not a part")?.0.to_owned())
    }

    fn edit(
        &mut self,
        on: On,
        edit: Edit,
        (which, at): (usize, usize),
        by_the_editor: bool,
    ) -> Test {
        let Some(path) = self.one_part(on, which)? else {
            return Ok(());
        };
        let before = self.side(on).text(&path)?;
        let (_, mut list) = paragraphs(&before);
        self.change(&mut list, edit, at);
        write(
            &self.side(on).engine,
            self.side(on).root.path(),
            &path,
            &list,
            by_the_editor,
        )?;
        let now = marks([&self.side(on).text(&path)?]);
        let gone = marks([&before])
            .into_keys()
            .filter(|mark| !now.contains_key(mark));
        self.gone.extend(gone);
        self.says(format!("{on:?} {path}"));
        Ok(())
    }

    fn change(&mut self, list: &mut Vec<String>, edit: Edit, at: usize) {
        let many = list.len();
        match edit {
            Edit::Insert => list.insert(at % (many + 1), self.sentence()),
            Edit::Rewrite => list[at % many] = self.sentence(),
            Edit::Append => {
                let more = self.sentence();
                let one = &mut list[at % many];
                *one = format!("{one} {more}");
            }
            Edit::TakeOut if many > 1 => drop(list.remove(at % many)),
            Edit::Swap if many > 1 => {
                let at = at % (many - 1);
                list.swap(at, at + 1);
                // A paragraph one side moved and the other took out is where she moved it.
                self.may_return
                    .extend(marks(&list[at..=at + 1]).into_keys());
            }
            Edit::TakeOut | Edit::Swap => {}
        }
    }

    /// Another program takes a part out. What the other side wrote in it since may bring it back, with what the other side has.
    fn delete(&mut self, on: On, which: usize) -> Test {
        let all = parts(&texts(self.side(on))?);
        if all.len() < 2 {
            return Ok(());
        }
        let path = all[which % all.len()].clone();
        let part = self.part_at(&path).ok_or("a part from nowhere")?;
        let here = marks([&self.side(on).text(&path)?]);
        let both = self.both()?;
        let held = both.iter().filter_map(|side| self.text_of(side, part));
        let may_return = marks(held.chain(self.agreed.get(&part)));
        for on in BOTH {
            let of_it = |(at, _): &(String, String)| self.part_at(at) == Some(part);
            let notes: Vec<String> = self
                .notes(on)?
                .into_iter()
                .filter(|(_, note)| of_it(note))
                .map(|(id, _)| id)
                .collect();
            self.may_return.extend(notes.iter().cloned());
            self.gone.extend(notes);
        }
        self.gone.extend(here.into_keys());
        self.may_return.extend(may_return.into_keys());
        self.deleted.insert(part);
        fs::remove_file(self.side(on).path(&path))?;
        self.says(format!("{on:?} {path}"));
        Ok(())
    }

    fn move_part(&mut self, on: On, which: usize, to: To) -> Test {
        let Some(from) = self.one_part(on, which)? else {
            return Ok(());
        };
        let part = self.part_at(&from).ok_or("a part from nowhere")?;
        let (folder, name) = from.rsplit_once('/').ok_or("not a part")?;
        let work = self.work(on)?;
        let to = match to {
            To::Beside => format!("{work}/branches/movida-{}.md", self.number()),
            To::Folder => format!("{work}/branches/arco/movida-{}.md", self.number()),
            To::OtherCase => format!("{folder}/{}", other_case(name)),
        };
        rename(&self.side(on).path(&from), &self.side(on).path(&to))?;
        self.who
            .insert(in_work(&to).ok_or("no work")?.to_owned(), part);
        self.says(format!("{on:?} {from} -> {to}"));
        Ok(())
    }

    /// The Finder, or Files, gives the work's folder another name.
    fn rename_work(&mut self, on: On) -> Test {
        // Closing it may take it to the place the other side gave it.
        self.side(on).engine.close_work();
        let (from, n) = (self.work(on)?, self.number());
        let side = self.side(on);
        fs::rename(side.path(&from), side.path(&format!("obra-{n}")))?;
        self.says(format!("{on:?} {from} -> obra-{n}"));
        Ok(())
    }

    pub(super) fn notes(&self, on: On) -> Read<Notes> {
        let side = self.side(on);
        let mut found = Notes::new();
        for path in parts(&texts(side)?) {
            for note in side.engine.part_notes(&path)? {
                let says = format!("{:?} {}", note.comment.status, note.comment.rationale);
                found.insert(note.comment.id, (path.clone(), says));
            }
        }
        Ok(found)
    }

    fn act(
        &self,
        on: On,
        path: &str,
        action: impl FnOnce(&crate::payload::BranchView) -> Option<CommentAction>,
    ) -> Test {
        let engine = &self.side(on).engine;
        let (work, part) = path.split_once('/').ok_or("not a part")?;
        let shown = engine.open_branch(work, part)?;
        if let Some(action) = action(&shown) {
            engine.comment_action(work, part, &shown.revision, action, DAY, NOW)?;
        }
        Ok(())
    }

    fn note(&mut self, on: On, which: usize) -> Test {
        let Some(path) = self.one_part(on, which)? else {
            return Ok(());
        };
        let n = self.number();
        self.says(format!("{on:?} {path} note {n}"));
        self.act(on, &path, |shown| {
            Some(CommentAction::Note {
                id: format!("00000000-0000-4000-8000-{n:012x}"),
                ranges: vec![CommentRange {
                    block_id: shown.blocks.first()?.id().to_owned(),
                    start: 0,
                    end: 3,
                }],
                text: format!("Nota {n}"),
            })
        })
    }

    /// She resolves, rejects or deletes a note.
    fn decide(&mut self, on: On, which: usize, how: usize) -> Test {
        let deletes = how == 2;
        let mut all: Vec<(String, (String, String))> = self.notes(on)?.into_iter().collect();
        all.retain(|(_, (_, says))| deletes || says.starts_with("Open"));
        if all.is_empty() {
            return Ok(());
        }
        let (id, (path, _)) = all[which % all.len()].clone();
        self.says(format!("{on:?} {path} {id} {how}"));
        if deletes {
            self.gone.insert(id.clone());
        }
        self.act(on, &path, |_| {
            Some(match how {
                0 => CommentAction::Resolve { id },
                1 => CommentAction::Reject {
                    id,
                    proposal: None,
                    reason: Some(CommentReason::Estilo),
                },
                _ => CommentAction::Delete { id },
            })
        })
    }

    fn version(&mut self, on: On, named: bool) -> Test {
        let (first, n) = (self.one_part(on, 0)?, self.number());
        let engine = &self.side(on).engine;
        engine.version(Moment::Now);
        if named && let Some((work, part)) = first.as_deref().and_then(|path| path.split_once('/'))
        {
            engine.open_branch(work, part)?;
            engine.save_named_version(work, part, &format!("Versión {n}"))?;
        }
        Ok(())
    }

    /// She has a part open, which keeps its place on the Mac, and may have just typed in it: a sync does not write it.
    fn open(&mut self, on: On, which: usize, types: bool) -> Test {
        if let Some(path) = self.one_part(on, which)? {
            let (work, part) = path.split_once('/').ok_or("not a part")?;
            let engine = &self.side(on).engine;
            engine.open_branch(work, part)?;
            if types {
                engine.still_typing();
            }
            self.says(format!("{on:?} {path}"));
        }
        Ok(())
    }

    /// The app of a side starts again.
    pub(super) fn restart(&mut self, on: On) -> Test {
        let side = match on {
            On::Phone => &mut self.world.phone,
            On::Mac => &mut self.world.mac,
        };
        start_again(side, on == On::Phone)?;
        if on == On::Mac {
            let mut engine = self.host.engine.lock().map_err(|_| "poisoned")?;
            *engine = self.world.mac.engine.clone();
        }
        Ok(())
    }

    pub(super) fn plan(&self, plan: Plan) {
        self.host.plans(plan);
    }

    pub(super) fn was_cut(&self) -> bool {
        self.host.was_cut()
    }

    /// What she saves in a part while a call is on its way. Says whether it was written, once it happens.
    fn saves_meanwhile(
        &mut self,
        (on, call): (On, usize),
        which: usize,
        by_the_editor: bool,
    ) -> Read<Option<Meanwhile>> {
        let Some(path) = self.one_part(on, which)? else {
            return Ok(None);
        };
        let part = self.part_at(&path).ok_or("a part from nowhere")?;
        let (mark, written) = (self.next + 1, Arc::new(AtomicBool::new(false)));
        let (new, side) = (self.sentence(), self.side(on));
        let (engine, root) = (side.engine.clone(), side.root.path().to_path_buf());
        self.says(format!("{on:?} {path} while call {call}"));
        let done = Arc::clone(&written);
        let saves = move || {
            let mut list = fs::read_to_string(root.join(&path))
                .map_or_else(|_| Vec::new(), |text| paragraphs(&text).1);
            if !list.is_empty() {
                list.insert(which % (list.len() + 1), new);
                let saved = write(&engine, &root, &path, &list, by_the_editor);
                done.store(saved.is_ok(), Ordering::SeqCst);
            }
        };
        let plan = Plan {
            during: Some((call, Box::new(saves))),
            ..Plan::default()
        };
        Ok(Some((plan, part, format!("mk{mark:05}"), written)))
    }

    async fn sync_while(&mut self, at: (On, usize), which: usize, by_the_editor: bool) -> Test {
        let Some((plan, part, mark, written)) = self.saves_meanwhile(at, which, by_the_editor)?
        else {
            return Ok(());
        };
        self.sync(plan, Some(part)).await?;
        let there = marks(texts(self.side(at.0))?.values()).contains_key(&mark);
        if written.load(Ordering::SeqCst) && !there {
            return Err(fail(
                "loss",
                format!("{mark}, saved while the sync ran, is not there"),
            ));
        }
        Ok(())
    }

    /// A sync in which the Mac opens another space when the phone begins a round; she opens hers again afterwards.
    async fn other_space(&mut self, round: usize) -> Test {
        let before = self.held()?;
        let other = tempfile::tempdir()?;
        write_all(other.path(), &[("vivarium.yml", SPACE.as_bytes().to_vec())])?;
        let (engine, to) = (self.world.mac.engine.clone(), other.path().to_path_buf());
        self.plan(Plan {
            at: Some((syncs, round, Box::new(move || engine.open_space(&to)))),
            ..Plan::default()
        });
        let result = self.world.sync().await;
        self.plan(Plan::default());
        self.says(format!("{result:?}"));
        let refused = matches!(&result, Err(SyncError::Refused(why)) if why == "otherSpace");
        if result.is_err() && !refused {
            return Err(fail("error", format!("not refused: {result:?}")));
        }
        if tree(other.path())?.len() != 1 {
            return Err(fail("other-space", "something was written in it"));
        }
        self.world.mac.engine.open_space(self.world.mac.root.path());
        self.check(&before)?;
        self.agree(&before.texts, None)
    }

    /// A sync in which the app of a side closes before one of its writes, and starts again.
    async fn closes(&mut self, on: On, writes: usize) -> Test {
        let before = self.held()?;
        let root = self.side(on).root.path().to_path_buf();
        super::super::super::phone_sync::stop::before(&root, writes);
        let (engine, me, target) = (
            self.world.phone.engine.clone(),
            self.world.me.clone(),
            self.world.target.clone(),
        );
        let sync = tokio::spawn(async move {
            let name = "iPhone de prueba";
            engine.sync_with_mac(&me, &target, name, &|_| {}).await
        });
        let ended = tokio::time::timeout(Duration::from_secs(60), sync).await;
        super::super::super::phone_sync::stop::never(&root);
        self.says(format!(
            "{:?}",
            ended.map(|sync| sync.map_err(|_| "closed"))
        ));
        self.restart(on)?;
        self.check(&before)?;
        self.agree(&before.texts, None)
    }

    pub(super) async fn step(&mut self, step: Step) -> Test {
        match step {
            Step::Write(on, edit, which, at, by) => self.edit(on, edit, (which, at), by),
            Step::Create(on) => self.create(on, 2),
            Step::Delete(on, which) => self.delete(on, which),
            Step::Move(on, which, to) => self.move_part(on, which, to),
            Step::RenameWork(on) => self.rename_work(on),
            Step::Record(on) => self.record(on),
            _ => self.decides(step).await,
        }
    }

    async fn decides(&mut self, step: Step) -> Test {
        match step {
            Step::Note(on, which) => self.note(on, which),
            Step::Decide(on, which, how) => self.decide(on, which, how),
            Step::Choose(which, mine) => self.choose(which, mine),
            Step::ChooseNote(which, mine) => self.choose_note(which, mine),
            Step::Version(on, named) => self.version(on, named),
            Step::Open(on, which, types) => self.open(on, which, types),
            Step::Leave(on) => {
                self.side(on).engine.close_work();
                Ok(())
            }
            Step::Restart(on, quits) => {
                if quits {
                    self.side(on).engine.shutdown();
                }
                self.restart(on)
            }
            _ => self.meet(step).await,
        }
    }

    async fn meet(&mut self, step: Step) -> Test {
        match step {
            Step::CutSync(rounds, nth, after) => {
                let which = if rounds { syncs } else { |_: &Call| true };
                let plan = Plan {
                    cut: Some((which, nth, after)),
                    ..Plan::default()
                };
                self.sync(plan, None).await.map(drop)
            }
            Step::SyncWhile(on, call, which, by) => self.sync_while((on, call), which, by).await,
            Step::Closes(on, writes) => self.closes(on, writes).await,
            Step::OtherSpace(round) => self.other_space(round).await,
            Step::Quiet => self.quiet().await,
            _ => self.sync(Plan::default(), None).await.map(drop),
        }
    }
}

fn rename(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    Ok(fs::rename(from, to)?)
}

fn other_case(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|c| {
        if c.is_uppercase() {
            c.to_lowercase().to_string()
        } else {
            c.to_uppercase().to_string()
        }
    });
    first.unwrap_or_default() + letters.as_str()
}
