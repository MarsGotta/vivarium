//! What stays on the computer.

use super::*;

/// Old versions whose paths git would quote, in folders that stay out.
fn with_quoted_paths() -> Made<Device> {
    let mac = Device::with_a_space("Mac")?;
    for path in ["redes/a\"b.md", "marca/c\\d.md"] {
        mac.write(path, "Not for the copy.\n")?;
        git(&mac.root, &["add", path])?;
    }
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "old",
    ];
    git(&mac.root, &commit)?;
    Ok(mac)
}

#[test]
pub(super) fn e116_a_path_with_a_quote_or_a_backslash_stays_out_too() -> Test {
    let remote = Remote::new()?;
    let mac = with_quoted_paths()?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let ever = remote.every_path_ever()?;
    assert!(
        !ever.contains("redes/") && !ever.contains("marca/"),
        "{ever}"
    );
    Ok(())
}

const FILM: &str = "tidewater/media/film.mov";

/// A space whose own old version holds a file too big and a folder that stays out, as a space with history of its own may.
fn with_old_history() -> Made<(Device, String)> {
    let mac = Device::with_a_space("Mac")?;
    mac.write(FILM, &"x".repeat(70_000))?;
    for args in [
        &["add", FILM, "redes/plan.md"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "old",
        ],
    ] {
        git(&mac.root, args)?;
    }
    let local = git(&mac.root, &["rev-parse", "HEAD"])?;
    Ok((mac, local))
}

fn nothing_left_out_went(remote: &Remote) -> Test {
    assert!(remote.files()?.iter().any(|file| file == PART));
    let ever = remote.every_path_ever()?;
    assert!(
        !ever.contains("film.mov") && !ever.contains("redes/"),
        "{ever}"
    );
    Ok(())
}

fn the_same_part(mac: &Device, phone: &Device) -> Test {
    assert_eq!(mac.read(PART)?, phone.read(PART)?);
    assert!(mac.status().questions.is_empty());
    assert!(mac.root.join(FILM).exists() && !phone.root.join(FILM).exists());
    Ok(())
}

#[test]
pub(super) fn e129_a_file_too_big_stays_here_even_when_an_old_version_holds_it() -> Test {
    let remote = Remote::new()?;
    let (mac, local) = with_old_history()?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let big = CloudFile {
        path: FILM.to_owned(),
        bytes: 70_000,
        why: CloudLeftWhy::TooBig,
    };
    assert_eq!(mac.status().left_out, [big]);
    nothing_left_out_went(&remote)?;
    // Her own history is as it was.
    git(
        &mac.root,
        &["merge-base", "--is-ancestor", local.trim(), "HEAD"],
    )?;
    // And two devices still meet over it.
    let phone = Device::brought("iPhone", &remote)?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    mac.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    mac.catch_up();
    phone.catch_up();
    the_same_part(&mac, &phone)?;
    nothing_left_out_went(&remote)
}

#[test]
pub(super) fn e129_a_name_git_cannot_be_told_and_a_link_stay_here_and_are_said() -> Test {
    let (_remote, mac, _phone) = pair()?;
    let odd = "tidewater/notebook/notes/two\nlines.md";
    mac.write(odd, "Words.\n")?;
    let quoted = "\"quoted\"/notes.md";
    mac.write(quoted, "Words.\n")?;
    std::os::unix::fs::symlink("index.md", mac.root.join("tidewater/elsewhere.md"))?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    let mut left: Vec<_> = mac
        .status()
        .left_out
        .into_iter()
        .map(|file| (file.path, file.why))
        .collect();
    left.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        left,
        [
            ("tidewater/elsewhere.md".to_owned(), CloudLeftWhy::Link),
            (odd.to_owned(), CloudLeftWhy::Name),
        ]
    );
    assert!(
        git(&mac.root, &["ls-files", "-z"])?.contains(quoted),
        "a quote is a name like any other"
    );
    Ok(())
}

#[test]
pub(super) fn e129_a_file_under_too_many_folders_stays_here_and_is_said() -> Test {
    let (remote, mac, _phone) = pair()?;
    let deep = format!("tidewater/{}far.md", "d/".repeat(33));
    mac.write(&deep, "Words.\n")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    let left: Vec<_> = mac
        .status()
        .left_out
        .into_iter()
        .map(|file| (file.path, file.why))
        .collect();
    assert_eq!(left, [(deep.clone(), CloudLeftWhy::Deep)]);
    assert!(!remote.files()?.contains(&deep));
    Ok(())
}
