//! `log`, `rev-list` and `diff-tree`, in the words git prints them. A log of some paths leaves out, as git does, the versions that
//! did not change them, and follows only the side of a join that left them as they were.

use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::Write as _;

use git2::{Commit, Delta, Diff, DiffFindOptions, DiffOptions, Oid, Repository, Signature, Sort};

use super::Asked;
use super::objects::files;

/// What each version's changes are printed as.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Nothing,
    Raw,
    NameStatus,
    Names,
}

/// The options of a `log`.
struct Options<'a> {
    format: &'a str,
    shown: Shown,
    ended: u8,
    most: usize,
    every: bool,
    renames: Option<u16>,
    /// The one kind of change that is shown, by git's letter.
    only: Option<char>,
    no_merges: bool,
    merges_only: bool,
    greps: Vec<&'a str>,
    fixed: bool,
    revisions: Vec<&'a str>,
    paths: Vec<&'a str>,
}

fn options<'a>(asked: &'a Asked<'a>) -> Option<Options<'a>> {
    let mut found = Options {
        format: "",
        shown: Shown::Nothing,
        ended: b'\n',
        most: usize::MAX,
        every: asked.has("-m") || asked.has("--full-history"),
        renames: None,
        only: None,
        no_merges: asked.has("--no-merges"),
        merges_only: asked.has("--merges"),
        greps: Vec::new(),
        fixed: asked.has("--fixed-strings"),
        revisions: Vec::new(),
        paths: asked.paths.to_vec(),
    };
    let mut args = asked.args.iter().copied();
    while let Some(arg) = args.next() {
        option(&mut found, arg, &mut args)?;
    }
    if found.revisions.is_empty() {
        found.revisions.push("HEAD");
    }
    Some(found)
}

/// What the changes are printed as, for the flag that says so.
fn shown_as(arg: &str) -> Option<Shown> {
    match arg {
        "--raw" => Some(Shown::Raw),
        "--name-status" => Some(Shown::NameStatus),
        "--name-only" => Some(Shown::Names),
        _ => None,
    }
}

/// An argument that carries its value, or a revision.
fn valued<'a>(found: &mut Options<'a>, arg: &'a str) {
    if let Some(format) = arg.strip_prefix("--format=") {
        found.format = format;
    } else if let Some(grep) = arg.strip_prefix("--grep=") {
        found.greps.push(grep);
    } else if let Some(kind) = arg.strip_prefix("--diff-filter=") {
        found.only = kind.chars().next();
    } else if arg.starts_with("-M") {
        found.renames = likeness(arg);
    } else if !arg.starts_with('-') {
        found.revisions.push(arg);
    }
}

fn option<'a>(
    found: &mut Options<'a>,
    arg: &'a str,
    rest: &mut impl Iterator<Item = &'a str>,
) -> Option<()> {
    match arg {
        "-z" => found.ended = 0,
        "-1" => found.most = 1,
        "-n" => found.most = rest.next()?.parse().ok()?,
        "--grep" => found.greps.push(rest.next()?),
        _ => match shown_as(arg) {
            Some(shown) => found.shown = shown,
            None => valued(found, arg),
        },
    }
    Some(())
}

/// How much of a file, out of 100, has to be at another name for it to be moved: half of it, unless `-M` says how much.
fn likeness(arg: &str) -> Option<u16> {
    match arg.strip_prefix("-M")? {
        "" => Some(50),
        said => said.strip_suffix('%')?.parse().ok(),
    }
}

impl Options<'_> {
    fn says(&self, message: &str) -> bool {
        self.greps.is_empty()
            || self.greps.iter().any(|grep| {
                let whole = grep
                    .strip_prefix('^')
                    .and_then(|rest| rest.strip_suffix('$'));
                match whole {
                    Some(whole) if !self.fixed => message.lines().any(|line| line == whole),
                    _ => message.contains(grep),
                }
            })
    }

    /// Whether a changed path is one asked about: a name, a folder, or `*/name` at the top of the space.
    fn about(&self, path: &[u8]) -> bool {
        let Some(patterns) = self
            .paths
            .iter()
            .map(|name| name.strip_prefix(":(glob)*/"))
            .collect::<Option<Vec<_>>>()
            .filter(|patterns| !patterns.is_empty())
        else {
            return super::objects::named(path, &self.paths);
        };
        let mut parts = path.splitn(2, |byte| *byte == b'/');
        let rest = parts.nth(1);
        patterns.iter().any(|name| rest == Some(name.as_bytes()))
    }

    /// Whether a change is of the kind that is shown.
    fn shows(&self, change: &Change) -> bool {
        self.only.is_none_or(|kind| change.status == kind)
    }
}

/// One change of one version against one parent.
struct Change {
    status: char,
    similarity: u16,
    modes: (u32, u32),
    ids: (Oid, Oid),
    old: Vec<u8>,
    new: Vec<u8>,
}

fn status_of(delta: Delta) -> char {
    match delta {
        Delta::Added => 'A',
        Delta::Deleted => 'D',
        Delta::Renamed => 'R',
        Delta::Copied => 'C',
        Delta::Typechange => 'T',
        _ => 'M',
    }
}

fn diff<'repo>(
    repo: &'repo Repository,
    from: Option<&Commit<'_>>,
    to: &Commit<'_>,
    paths: &Options<'_>,
) -> Option<Diff<'repo>> {
    let from = from.map(|commit| commit.tree()).transpose().ok()?;
    let to = to.tree().ok()?;
    let mut options = DiffOptions::new();
    options.include_typechange(true);
    // Narrowed here by the names, so that a move is looked for only among them, as git does.
    let narrowed = !paths.paths.iter().any(|path| path.starts_with(':'));
    if narrowed && !paths.paths.is_empty() {
        options.disable_pathspec_match(true);
        for path in &paths.paths {
            options.pathspec(*path).ok()?;
        }
    }
    repo.diff_tree_to_tree(from.as_ref(), Some(&to), Some(&mut options))
        .ok()
}

fn changes(
    repo: &Repository,
    from: Option<&Commit<'_>>,
    to: &Commit<'_>,
    options: &Options<'_>,
) -> Option<Vec<Change>> {
    let mut diff = diff(repo, from, to, options)?;
    if let Some(threshold) = options.renames {
        let mut find = DiffFindOptions::new();
        find.renames(true).rename_threshold(threshold);
        diff.find_similar(Some(&mut find)).ok()?;
    }
    let mut found = Vec::new();
    for delta in diff.deltas() {
        let (old, new) = (delta.old_file(), delta.new_file());
        let change = Change {
            status: status_of(delta.status()),
            similarity: delta.similarity(),
            modes: (old.mode().into(), new.mode().into()),
            ids: (old.id(), new.id()),
            old: old.path_bytes()?.to_vec(),
            new: new.path_bytes()?.to_vec(),
        };
        if options.about(&change.new) || options.about(&change.old) {
            found.push(change);
        }
    }
    Some(found)
}

/// The versions in git's order, with the changes each shows against each parent it is printed for.
struct Walk<'repo, 'a> {
    repo: &'repo Repository,
    options: &'a Options<'a>,
}

impl<'repo> Walk<'repo, '_> {
    /// The parents to go on to, and whether the version itself is shown: a join that left the paths as one side had them only
    /// leads to that side.
    fn step(&self, commit: &Commit<'repo>) -> Option<(Vec<Commit<'repo>>, bool)> {
        let parents: Vec<_> = commit.parents().collect();
        if self.options.paths.is_empty() || self.options.every {
            let shown = self.options.paths.is_empty() || self.changes_any(commit, &parents)?;
            return Some((parents, shown));
        }
        if parents.is_empty() {
            let shown = !changes(self.repo, None, commit, self.options)?.is_empty();
            return Some((parents, shown));
        }
        for parent in &parents {
            if changes(self.repo, Some(parent), commit, self.options)?.is_empty() {
                return Some((vec![parent.clone()], false));
            }
        }
        Some((parents, true))
    }

    fn changes_any(&self, commit: &Commit<'repo>, parents: &[Commit<'repo>]) -> Option<bool> {
        if parents.is_empty() {
            return Some(!changes(self.repo, None, commit, self.options)?.is_empty());
        }
        for parent in parents {
            if !changes(self.repo, Some(parent), commit, self.options)?.is_empty() {
                return Some(true);
            }
        }
        Some(false)
    }

    /// The changes printed for a version: one list for each parent with `-m`, none for a join without it.
    fn printed(&self, commit: &Commit<'repo>) -> Option<Vec<Vec<Change>>> {
        if self.options.shown == Shown::Nothing {
            return Some(Vec::new());
        }
        let parents: Vec<_> = commit.parents().collect();
        let against: Vec<Option<&Commit<'_>>> = match parents.len() {
            0 => vec![None],
            1 => vec![parents.first()],
            _ if self.options.every => parents.iter().map(Some).collect(),
            _ => Vec::new(),
        };
        against
            .into_iter()
            .map(|parent| {
                let mut found = changes(self.repo, parent, commit, self.options)?;
                found.retain(|change| self.options.shows(change));
                Some(found)
            })
            .collect()
    }
}

/// The versions waiting to be looked at, the newest first and, of one instant, the first found.
#[derive(Default)]
struct Queue<'repo> {
    order: BinaryHeap<(i64, u64, Oid)>,
    pub(crate) waiting: HashMap<Oid, Commit<'repo>>,
    seen: HashSet<Oid>,
    found: u64,
}

impl<'repo> Queue<'repo> {
    fn push(&mut self, commit: Commit<'repo>) {
        if self.seen.insert(commit.id()) {
            self.found += 1;
            let at = (commit.time().seconds(), u64::MAX - self.found, commit.id());
            self.order.push(at);
            self.waiting.insert(commit.id(), commit);
        }
    }

    fn pop(&mut self) -> Option<Commit<'repo>> {
        let (_, _, id) = self.order.pop()?;
        self.waiting.remove(&id)
    }
}

/// Where a walk starts, and what `^` names with all behind it, which is left out.
fn starts<'repo>(walk: &Walk<'repo, '_>) -> Option<(Queue<'repo>, HashSet<Oid>)> {
    let mut queue = Queue::default();
    let mut left_out = HashSet::new();
    for revision in &walk.options.revisions {
        let name = revision.strip_prefix('^').unwrap_or(revision);
        let object = walk.repo.revparse_single(name).ok()?;
        let commit = object.peel_to_commit().ok()?;
        if name == *revision {
            queue.push(commit);
        } else {
            reached(walk.repo, commit.id(), &mut left_out)?;
        }
    }
    Some((queue, left_out))
}

/// The versions from the revisions on, newest first as git walks them.
fn ordered<'repo>(
    walk: &Walk<'repo, '_>,
    mut give: impl FnMut(&Commit<'repo>) -> Option<bool>,
) -> Option<()> {
    let (mut queue, left_out) = starts(walk)?;
    while let Some(commit) = queue.pop() {
        if left_out.contains(&commit.id()) {
            continue;
        }
        let (parents, shown) = walk.step(&commit)?;
        if shown && !give(&commit)? {
            break;
        }
        for parent in parents {
            queue.push(parent);
        }
    }
    Some(())
}

/// The changes to print for a version the walk shows; none when the options pass it over.
fn taken(walk: &Walk<'_, '_>, commit: &Commit<'_>) -> Option<Option<Vec<Vec<Change>>>> {
    let options = walk.options;
    let message = String::from_utf8_lossy(commit.message_bytes());
    let joins = commit.parent_count() > 1;
    let passed = (options.no_merges && joins) || (options.merges_only && !joins);
    if passed || !options.says(&message) {
        return Some(None);
    }
    let changed = walk.printed(commit)?;
    let nothing = options.only.is_some() && changed.iter().all(Vec::is_empty);
    Some((!nothing).then_some(changed))
}

fn log(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if asked.has("--topo-order") {
        return ancestry(asked);
    }
    let options = options(asked)?;
    let walk = Walk {
        repo: &asked.repo,
        options: &options,
    };
    let mut told = Vec::new();
    ordered(&walk, |commit| {
        if let Some(changed) = taken(&walk, commit)? {
            let mut version = Vec::new();
            print(&mut version, &options, commit, &changed)?;
            told.push(version);
        }
        Some(told.len() < options.most)
    })?;
    if asked.has("--reverse") {
        told.reverse();
    }
    Some(told.concat())
}

/// `log --reverse --topo-order --format=%H %T %P`: each version after its parents, those `^` names and all behind them left out.
fn ancestry(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let options = options(asked)?;
    let mut told = Vec::new();
    for id in listed(asked)? {
        let commit = asked.repo.find_commit(id).ok()?;
        print(&mut told, &options, &commit, &[])?;
    }
    Some(told)
}

fn print(
    told: &mut Vec<u8>,
    options: &Options<'_>,
    commit: &Commit<'_>,
    changed: &[Vec<Change>],
) -> Option<()> {
    let head = render(options.format, commit)?;
    let any = changed.iter().any(|list| !list.is_empty());
    if !options.format.is_empty() {
        told.extend(head);
        told.push(options.ended);
        if any {
            told.push(b'\n');
        }
    }
    for change in changed.iter().flatten() {
        print_change(told, options, change)?;
    }
    Some(())
}

fn print_change(told: &mut Vec<u8>, options: &Options<'_>, change: &Change) -> Option<()> {
    let ended = options.ended;
    let between = if ended == 0 { 0 } else { b'\t' };
    let moved = matches!(change.status, 'R' | 'C');
    let score = if moved {
        format!("{:03}", change.similarity)
    } else {
        String::new()
    };
    match options.shown {
        Shown::Raw => {
            let ((from, to), (old, new)) = (change.modes, change.ids);
            write!(
                told,
                ":{from:06o} {to:06o} {old} {new} {}{score}",
                change.status
            )
            .ok()?;
            told.push(between);
        }
        Shown::NameStatus => {
            write!(told, "{}{score}", change.status).ok()?;
            told.push(between);
        }
        Shown::Names | Shown::Nothing => {}
    }
    if moved && options.shown != Shown::Names {
        told.extend(&change.old);
        told.push(between);
    }
    let path = if change.status == 'D' {
        &change.old
    } else {
        &change.new
    };
    told.extend(path);
    told.push(ended);
    Some(())
}

/// The day of an instant on this device's clock.
fn day(seconds: i64) -> Option<String> {
    let offset = Signature::now("a", "a@a").ok()?.when().offset_minutes();
    let text = vivarium_core::instant_text(seconds, offset);
    text.get(..10).map(str::to_owned)
}

/// The values of the message's trailers named `key`, each on its line.
fn trailers(message: &str, key: &str) -> String {
    let last = message.trim_end().rsplit("\n\n").next().unwrap_or_default();
    last.lines()
        .filter_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
        .map(|value| format!("{}\n", value.trim()))
        .collect()
}

fn zone(minutes: i32) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let minutes = minutes.unsigned_abs();
    format!("{sign}{:02}{:02}", minutes / 60, minutes % 60)
}

fn trailer(rest: &str, commit: &Commit<'_>) -> Option<(Vec<u8>, usize)> {
    let (key, _) = rest
        .strip_prefix("(trailers:key=")?
        .split_once(",valueonly)")?;
    let message = String::from_utf8_lossy(commit.message_bytes());
    let read = "(trailers:key=".len() + key.len() + ",valueonly)".len();
    Some((trailers(&message, key).into_bytes(), read))
}

/// The placeholders the store asks for, besides the trailers.
const PLACEHOLDERS: [&str; 11] = [
    "H", "T", "P", "ct", "cd", "an", "ae", "ad", "B", "x00", "x01",
];

/// What the author's placeholders say.
fn of_author(name: &str, author: &Signature<'_>) -> Option<String> {
    let when = author.when();
    Some(match name {
        "an" => author.name().ok()?.to_owned(),
        "ae" => author.email().ok()?.to_owned(),
        "ad" => format!("{} {}", when.seconds(), zone(when.offset_minutes())),
        _ => return None,
    })
}

/// What the placeholders of the ids say.
fn of_ids(name: &str, commit: &Commit<'_>) -> Option<String> {
    Some(match name {
        "H" => commit.id().to_string(),
        "T" => commit.tree_id().to_string(),
        "P" => {
            let ids: Vec<String> = commit.parent_ids().map(|id| id.to_string()).collect();
            ids.join(" ")
        }
        _ => return None,
    })
}

fn value(name: &str, commit: &Commit<'_>) -> Option<Vec<u8>> {
    let text = match name {
        "ct" => commit.time().seconds().to_string(),
        "cd" => day(commit.time().seconds())?,
        "B" => commit.message_raw().ok()?.to_owned(),
        "x00" => "\0".to_owned(),
        "x01" => "\u{1}".to_owned(),
        _ => of_ids(name, commit).or_else(|| of_author(name, &commit.author()))?,
    };
    Some(text.into_bytes())
}

/// One placeholder of a format, and how many characters of it were read.
fn placeholder(rest: &str, commit: &Commit<'_>) -> Option<(Vec<u8>, usize)> {
    if rest.starts_with('(') {
        return trailer(rest, commit);
    }
    if rest.starts_with('s') {
        return Some((commit.summary_bytes().unwrap_or_default().to_vec(), 1));
    }
    let name = PLACEHOLDERS.iter().find(|name| rest.starts_with(**name))?;
    Some((value(name, commit)?, name.len()))
}

fn render(format: &str, commit: &Commit<'_>) -> Option<Vec<u8>> {
    let mut told = Vec::new();
    let mut rest = format;
    while let Some(at) = rest.find('%') {
        told.extend(&rest.as_bytes()[..at]);
        let (value, read) = placeholder(&rest[at + 1..], commit)?;
        told.extend(value);
        rest = &rest[at + 1 + read..];
    }
    told.extend(rest.as_bytes());
    Some(told)
}

/// Every version `from` reaches.
fn reached(repo: &Repository, from: Oid, found: &mut HashSet<Oid>) -> Option<()> {
    let mut queue = VecDeque::from([from]);
    while let Some(id) = queue.pop_front() {
        if found.insert(id) {
            // The parents of the oldest version of a history that is not whole are not here.
            let parents = repo.find_commit(id).ok()?;
            queue.extend(parents.parents().map(|parent| parent.id()));
        }
    }
    Some(())
}

/// The versions `rev-list` starts from, and those `^` names with all behind them.
fn bounds(asked: &Asked<'_>) -> Option<(Vec<Oid>, HashSet<Oid>)> {
    let mut from = Vec::new();
    let mut out = HashSet::new();
    for word in asked.words() {
        match word.strip_prefix('^') {
            Some(excluded) => reached(&asked.repo, asked.commit_of(excluded)?, &mut out)?,
            None => from.push(asked.commit_of(word)?),
        }
    }
    Some((from, out))
}

/// The versions of `rev-list`, those `^` names and all behind them left out.
fn listed(asked: &Asked<'_>) -> Option<Vec<Oid>> {
    let (from, out) = bounds(asked)?;
    let mut walk = asked.repo.revwalk().ok()?;
    if asked.has("--first-parent") {
        walk.simplify_first_parent().ok()?;
    }
    for id in from {
        walk.push(id).ok()?;
    }
    walk.set_sorting(sorting(asked)).ok()?;
    let all = walk.collect::<Result<Vec<_>, _>>().ok()?;
    let mut found: Vec<Oid> = all.into_iter().filter(|id| !out.contains(id)).collect();
    if asked.has("--reverse") {
        found.reverse();
    }
    Some(found)
}

/// As git does: the newest first, unless it is asked for each version before its parents.
fn sorting(asked: &Asked<'_>) -> Sort {
    if asked.has("--topo-order") {
        Sort::TOPOLOGICAL
    } else {
        Sort::NONE
    }
}

/// The objects of the versions that are not here, each after a `?`.
fn missing(asked: &Asked<'_>, commits: &[Oid]) -> Option<Vec<u8>> {
    let odb = asked.repo.odb().ok()?;
    let mut lacking = HashSet::new();
    let mut told = Vec::new();
    for id in commits {
        let tree = asked.repo.find_commit(*id).ok()?.tree().ok()?;
        for (_, blob, _) in files(&tree)? {
            if !odb.exists(blob) && lacking.insert(blob) {
                writeln!(told, "?{blob}").ok()?;
            }
        }
    }
    Some(told)
}

pub(super) fn answer(command: &str, asked: &Asked<'_>) -> Option<Vec<u8>> {
    match command {
        "log" => log(asked),
        "rev-list" => rev_list(asked),
        _ => diff_tree(asked),
    }
}

fn rev_list(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let mut commits = listed(asked)?;
    if asked.has("--missing=print") {
        return missing(asked, &commits);
    }
    if asked.has("--no-merges") {
        commits.retain(|id| {
            asked
                .repo
                .find_commit(*id)
                .is_ok_and(|commit| commit.parent_count() < 2)
        });
    }
    if asked.has("--count") {
        return Some(super::line(commits.len()));
    }
    let mut told = Vec::new();
    for id in commits {
        writeln!(told, "{id}").ok()?;
    }
    Some(told)
}

/// The moves between two versions: `diff-tree -r -z -M --diff-filter=R --name-status`.
fn diff_tree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let options = options(asked)?;
    let commit = |at: usize| {
        let id = asked.commit_of(options.revisions.get(at)?)?;
        asked.repo.find_commit(id).ok()
    };
    let (from, to) = (commit(0)?, commit(1)?);
    let mut told = Vec::new();
    for change in changes(&asked.repo, Some(&from), &to, &options)? {
        if options.shows(&change) {
            print_change(&mut told, &options, &change)?;
        }
    }
    Some(told)
}
