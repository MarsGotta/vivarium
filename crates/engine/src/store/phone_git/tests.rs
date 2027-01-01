//! libgit2 against the Mac's git: the same command on the same repository says the same, byte for byte.

use std::fs;
use std::path::Path;

use super::super::git::{Git, Identity, Writing};
use super::run;
use crate::base::trouble_log;

type Tested = Result<(), Box<dyn std::error::Error>>;

fn who() -> Identity {
    Identity {
        name: "Nora".to_owned(),
        email: "nora@localhost".to_owned(),
    }
}

/// Writes with the system's git at a fixed date.
fn mac(git: &Git, args: &[&str], at: u32) -> Result<String, String> {
    let identity = who();
    let date = format!("{at} +0100");
    let writing = Writing {
        identity: Some(&identity),
        date: Some(&date),
        ..Writing::default()
    };
    git.write(args, &[], writing)
        .map(|told| String::from_utf8_lossy(&told).trim().to_owned())
        .ok_or_else(|| format!("git refused {args:?}"))
}

fn put(root: &Path, file: &str, text: &str) -> std::io::Result<()> {
    let path = root.join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

fn save(git: &Git, subject: &str, at: u32) -> Result<(), String> {
    mac(git, &["add", "-A"], at)?;
    mac(
        git,
        &["commit", "--quiet", "--allow-empty", "-m", subject],
        at,
    )
    .map(drop)
}

/// A history with accents, a move, a deletion, a join of two sides, trailers, ignored files and the ref of a device.
fn history(root: &Path) -> Tested {
    let git = Git::new(root);
    git.init()?;
    let git = Git::new(root);
    let long: String = (0..40)
        .map(|line| format!("La marea sube {line}.\n"))
        .collect();
    put(root, ".gitignore", "*.tmp\n.vivarium/tmp/\n")?;
    put(root, "Mareas/index.md", "---\ntitle: Mareas\n---\n")?;
    put(root, "Mareas/Lena.md", &long)?;
    put(root, "Mareas/Corazón.md", "Iris\n")?;
    put(root, "Tidewater/index.md", "Theo\n")?;
    save(&git, "Vivarium: automatic version", 1_700_000_000)?;
    put(root, "Mareas/Corazón.md", "Iris\nNora\n")?;
    save(
        &git,
        "Vivarium: close\n\nVivarium-Recovery: abc\nVivarium-Device: Mac\nVivarium-Device-Id: one",
        1_700_000_100,
    )?;
    changed_and_joined(root, &git, &long)
}

/// The rest of it: the move and the deletion, the side that is joined, and what is not yet in any version.
fn changed_and_joined(root: &Path, git: &Git, long: &str) -> Tested {
    let base = mac(git, &["rev-parse", "HEAD"], 1_700_000_001)?;
    fs::rename(root.join("Mareas/Lena.md"), root.join("Mareas/Theo.md"))?;
    put(root, "Mareas/Theo.md", &format!("{long}Nora.\n"))?;
    fs::remove_dir_all(root.join("Tidewater"))?;
    save(git, "two", 1_700_000_200)?;
    joined(root, git, &base)
}

/// A side of its own, joined, with the ref of a device and what no version holds yet.
fn joined(root: &Path, git: &Git, base: &str) -> Tested {
    mac(git, &["update-ref", "refs/heads/side", base], 1_700_000_001)?;
    let tree = mac(
        git,
        &["rev-parse", &format!("{base}^{{tree}}")],
        1_700_000_001,
    )?;
    let side = mac(
        git,
        &["commit-tree", &tree, "-p", base, "-m", "side"],
        1_700_000_150,
    )?;
    marked_and_left(root, git, &side)
}

/// The join of the two sides, the ref of a device, and files no version holds.
fn marked_and_left(root: &Path, git: &Git, side: &str) -> Tested {
    let head = mac(git, &["rev-parse", "HEAD"], 1_700_000_001)?;
    let joined = mac(git, &["rev-parse", "HEAD^{tree}"], 1_700_000_001)?;
    let join = mac(
        git,
        &[
            "commit-tree",
            &joined,
            "-p",
            &head,
            "-p",
            side,
            "-m",
            "join",
        ],
        1_700_000_300,
    )?;
    mac(
        git,
        &["update-ref", "refs/heads/main", &join],
        1_700_000_001,
    )?;
    mac(
        git,
        &["update-ref", "refs/vivarium/devices/one", side],
        1_700_000_001,
    )?;
    mac(git, &["read-tree", "HEAD"], 1_700_000_001)?;
    put(root, "Mareas/nueva.md", "Lena\n")?;
    put(root, "Mareas/x.tmp", "no\n")?;
    Ok(())
}

/// Every command the store asks of either git without giving it anything to read, as it is written there. A new one goes here too.
const ASKED: &[(&[&str], &[&str])] = &[
    (
        &[
            "log",
            "-m",
            "--full-history",
            "--raw",
            "-z",
            "--no-abbrev",
            "--no-renames",
            "--no-show-signature",
            "--format=",
            "HEAD",
            "^refs/heads/side",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-m",
            "--raw",
            "-z",
            "--no-abbrev",
            "--no-renames",
            "--no-show-signature",
            "--format=",
            "HEAD",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-z",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
            "HEAD",
        ],
        &["Mareas/Corazón.md"],
    ),
    (
        &[
            "log",
            "-z",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
            "--grep=^Vivarium-Recovery: abc$",
            "--grep=^Vivarium-Named: abc$",
            "HEAD",
        ],
        &[],
    ),
    (
        &["log", "-z", "--no-show-signature", "--format=%H", "HEAD"],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
        ],
        &["Mareas/Corazón.md"],
    ),
    (
        &[
            "log",
            "-1",
            "--format=%H",
            "--fixed-strings",
            "--grep",
            "Recovery: abc",
            "HEAD",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
        ],
        &["Mareas/index.md"],
    ),
    (
        &["log", "--no-show-signature", "--format=%ct%x00%s"],
        &["Mareas"],
    ),
    (
        &[
            "log",
            "--no-show-signature",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "-z",
            "--format=%x01%ct%x00%s",
        ],
        &["Mareas"],
    ),
    (
        &[
            "log",
            "--raw",
            "--no-abbrev",
            "--format=%ct",
            "--no-show-signature",
            "-n",
            "200",
            "HEAD",
        ],
        &["Mareas/Theo.md"],
    ),
    (
        &[
            "log",
            "--no-show-signature",
            "-M30%",
            "--name-status",
            "-z",
            "--format=%x01%H%x00%ct",
        ],
        &["Mareas"],
    ),
    (
        &[
            "log",
            "-m",
            "--full-history",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "--no-show-signature",
            "--format=",
            "HEAD",
        ],
        &["Mareas/Lena.md"],
    ),
    (
        &[
            "log",
            "-z",
            "-n",
            "200",
            "--no-merges",
            "--no-renames",
            "--no-show-signature",
            "--date=format-local:%Y-%m-%d",
            "--raw",
            "--no-abbrev",
            "--format=%x01%H%x00%ct%x00%cd%x00%(trailers:key=Vivarium-Device,valueonly)",
            "HEAD",
        ],
        &[],
    ),
    (
        &[
            "log",
            "--merges",
            "-n",
            "200",
            "--no-show-signature",
            "--date=format-local:%Y-%m-%d",
            "--format=%x01%H%x00%ct%x00%cd%x00%P",
            "HEAD",
        ],
        &[],
    ),
    (
        &[
            "-c",
            "core.quotePath=false",
            "log",
            "--no-renames",
            "--diff-filter=D",
            "--name-only",
            "--format=%x01%H %ct",
            "HEAD",
            "--",
            ":(glob)*/index.md",
        ],
        &[],
    ),
    (
        &[
            "log",
            "--reverse",
            "--topo-order",
            "--format=%H %T %P",
            "HEAD",
        ],
        &[],
    ),
    (
        &[
            "log",
            "--reverse",
            "--topo-order",
            "--format=%H %T %P",
            "HEAD",
            "^refs/heads/side",
        ],
        &[],
    ),
    (
        &[
            "log",
            "--reverse",
            "-z",
            "-M",
            "--diff-filter=R",
            "--name-status",
            "--no-show-signature",
            "--format=",
            "HEAD",
            "refs/heads/side",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--date=raw",
            "--format=%an%x00%ae%x00%ad%x00%B",
            "HEAD^",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%(trailers:key=Vivarium-Device,valueonly)",
            "HEAD~2",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--format=%ct%x00%(trailers:key=Vivarium-Device,valueonly)",
            "HEAD^",
        ],
        &[],
    ),
    (
        &[
            "log",
            "-1",
            "--format=%(trailers:key=Vivarium-Device-Id,valueonly)",
            "HEAD~2",
        ],
        &[],
    ),
    (&["log", "-1", "--format=%ct", "HEAD"], &[]),
    (&["rev-list", "HEAD"], &[]),
    (&["rev-list", "--no-merges", "HEAD"], &[]),
    (
        &["rev-list", "--no-merges", "HEAD", "^refs/heads/side"],
        &[],
    ),
    (&["rev-list", "--first-parent", "--reverse", "HEAD"], &[]),
    (&["rev-list", "--objects", "--missing=print", "HEAD"], &[]),
    (
        &[
            "diff-tree",
            "-r",
            "-z",
            "-M",
            "--diff-filter=R",
            "--name-status",
            "refs/heads/side",
            "HEAD",
        ],
        &[],
    ),
    (&["ls-tree", "-r", "-z", "HEAD"], &[]),
    (&["ls-tree", "-r", "-z", "--full-tree", "HEAD"], &[]),
    (&["ls-tree", "-r", "-z", "-l", "--full-tree", "HEAD"], &[]),
    (&["ls-tree", "-r", "-z", "--name-only", "HEAD"], &[]),
    (
        &["ls-tree", "-r", "-z", "--name-only", "--full-tree", "HEAD"],
        &[],
    ),
    (&["ls-tree", "-r", "--name-only", "-z", "HEAD"], &["Mareas"]),
    (
        &["ls-tree", "-z", "HEAD", "--", "Mareas/index.md", "none.md"],
        &[],
    ),
    (
        &["ls-tree", "-z", "--full-tree", "HEAD", "--", "Mareas"],
        &[],
    ),
    (&["cat-file", "blob", "HEAD:./Mareas/Corazón.md"], &[]),
    (&["cat-file", "blob", "HEAD^:./Mareas/index.md"], &[]),
    (&["cat-file", "blob", "HEAD:./Mareas/none.md"], &[]),
    (&["cat-file", "-e", "HEAD:./Mareas/index.md"], &[]),
    (&["rev-parse", "HEAD^{tree}"], &[]),
    (&["rev-parse", "--verify", "--quiet", "HEAD"], &[]),
    (&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"], &[]),
    (&["rev-parse", "--show-object-format"], &[]),
    (&["symbolic-ref", "--quiet", "HEAD"], &[]),
    (&["merge-base", "HEAD", "refs/heads/side"], &[]),
    (
        &["merge-base", "--is-ancestor", "refs/heads/side", "HEAD"],
        &[],
    ),
    (
        &["merge-base", "--is-ancestor", "HEAD", "refs/heads/side"],
        &[],
    ),
    (
        &[
            "for-each-ref",
            "--format=%(refname)%00%(committerdate:unix)%00%(contents:subject)",
            "refs/vivarium/devices/",
        ],
        &[],
    ),
    (&["ls-files", "--stage", "-z"], &[]),
    (&["ls-files", "--stage", "--debug", "-z"], &[]),
    (
        &["ls-files", "-co", "--exclude-standard", "-z"],
        &["Mareas"],
    ),
    (&["config", "--get", "core.bare"], &[]),
];

/// The commands that are given something to read, with what they are given. `HEAD` stands for the id of the last version.
const GIVEN: &[(&[&str], &str)] = &[
    (
        &["cat-file", "--batch-check"],
        "HEAD\n1111111111111111111111111111111111111111\n",
    ),
    (
        &["hash-object", "--no-filters", "--stdin-paths"],
        "Mareas/index.md\nMareas/Theo.md\n",
    ),
    (&["hash-object", "--no-filters", "--stdin"], "Iris y Nora\n"),
    (
        &["hash-object", "-w", "--no-filters", "--stdin"],
        "Iris y Theo\n",
    ),
    (&["mktree"], ""),
    (
        &["mktree"],
        "100644 blob e7cbf23393be2627ce9cca60d665b15e65cec320\t0\n",
    ),
];

/// What may differ without saying anything else: how alike the two sides of a move are, past the half that makes it one, the order of
/// the two halves of `ls-files -co`, and what is not read: the objects that are here where only the missing ones are, and all that
/// `--debug` says of a file but its flags.
fn comparable(args: &[&str], out: Vec<u8>) -> Vec<u8> {
    if args.contains(&"--missing=print") {
        let told = String::from_utf8_lossy(&out);
        let missing: String = told.lines().filter(|line| line.starts_with('?')).collect();
        return missing.into_bytes();
    }
    if args.contains(&"--debug") {
        let told = String::from_utf8_lossy(&out);
        let read = |line: &str| match line.split_once('\0') {
            Some((file, _)) => Some(file.to_owned()),
            None => Some(line.split_once("flags: ")?.1.to_owned()),
        };
        let read: Vec<String> = told.lines().filter_map(read).collect();
        return read.join("\n").into_bytes();
    }
    let mut fields: Vec<&[u8]> = out.split(|byte| *byte == 0).collect();
    if args.contains(&"-co") {
        fields.sort_unstable();
    }
    for field in &mut fields {
        let moved = field
            .strip_prefix(b"\nR")
            .or_else(|| field.strip_prefix(b"R"));
        if moved.is_some_and(|score| score.len() == 3 && score >= b"050".as_slice()) {
            *field = b"R";
        }
    }
    fields.join(&0)
}

/// What each git says, when it is not the same.
fn difference(args: &[&str], paths: &[&str], [git, here]: [Option<Vec<u8>>; 2]) -> Option<String> {
    let [git, here] = [git, here].map(|out| out.map(|out| comparable(args, out)));
    let show = |out: Option<Vec<u8>>| out.map(|out| String::from_utf8_lossy(&out).into_owned());
    (git != here).then(|| {
        let (git, here) = (show(git), show(here));
        format!("{args:?} {paths:?}\n  git  {git:?}\n  here {here:?}")
    })
}

#[test]
fn e132_libgit2_says_what_the_macs_git_says() -> Tested {
    let folder = tempfile::tempdir()?;
    history(folder.path())?;
    let git = Git::new(folder.path());
    let asked = ASKED.iter().filter_map(|(args, paths)| {
        let here = run(folder.path(), args, paths, Writing::default());
        difference(args, paths, [git.read(args, paths), here])
    });
    let head = mac(&git, &["rev-parse", "HEAD"], 1_700_000_001)?;
    let given = GIVEN.iter().filter_map(|(args, input)| {
        let input = input.replace("HEAD", &head);
        let writing = Writing {
            input: Some(input.as_bytes()),
            ..Writing::default()
        };
        let here = run(folder.path(), args, &[], writing);
        difference(args, &[], [git.write(args, &[], writing), here])
    });
    let differ: Vec<String> = asked.chain(given).collect();
    assert!(differ.is_empty(), "{}", differ.join("\n"));
    Ok(())
}

/// An option passed over would make another command of it, and its answer would be taken for git's.
#[test]
fn what_the_phones_git_does_not_know_is_refused_and_said() -> Tested {
    let folder = tempfile::tempdir()?;
    history(folder.path())?;
    let refused = |args: &[&str]| run(folder.path(), args, &[], Writing::default()).is_none();
    for (args, said) in [
        (
            &["log", "--author=Nora", "--format=%H", "HEAD"][..],
            "log --author",
        ),
        (&["log", "--diff-filter=A", "HEAD"], "log --diff-filter"),
        (&["ls-tree", "-t", "HEAD"], "ls-tree -t"),
        (
            &["--literal-pathspecs", "ls-tree", "HEAD"],
            "--literal-pathspecs command",
        ),
        (&["stash", "list"], "stash command"),
    ] {
        assert!(refused(args), "{args:?}");
        let heard = trouble_log::heard();
        let last = heard.last().ok_or("nothing noted")?;
        let (command, option) = said.split_once(' ').ok_or("two words")?;
        assert!(last.contains(command) && last.contains(option), "{last}");
        assert!(!last.contains("Nora"), "{last}");
    }
    // What an option is given is not read as one, whatever it begins with.
    let search = ["log", "-1", "--format=%s", "--grep", "--close", "HEAD"];
    assert_eq!(
        run(folder.path(), &search, &[], Writing::default()),
        Some(Vec::new())
    );
    Ok(())
}
