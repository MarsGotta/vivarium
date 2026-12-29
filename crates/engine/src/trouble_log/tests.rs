use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use super::files::{ALL_MOST, Book, FILE_MOST, Stamp, prune, whole};
use super::screen::line_of;
use super::{Level, Line, ScreenTrouble, clean, error_kind, git_kind, panics};

/// A phrase that stands for her words: nothing made of it may reach a file.
const MARK: &str = "Nora guarda la llave ZAFIRO";

fn noon() -> Stamp {
    Stamp::of(1_798_459_200, 3_600, 123)
}

fn write_all(folder: &Path, lines: &[(Level, Line)]) -> String {
    let mut book = Book::new(folder.to_owned());
    for (level, line) in lines {
        book.write(&noon(), *level, line, Instant::now());
    }
    book.close_repeats(None);
    whole(folder)
}

fn marked_troubles() -> Vec<ScreenTrouble> {
    let ids: Vec<(String, String)> = ["workId", "branchId", "id", "title", "query", "text", "name"]
        .map(|key| (key.to_owned(), MARK.to_owned()))
        .to_vec();
    vec![
        ScreenTrouble::Failed {
            command: MARK.to_owned(),
            code: MARK.to_owned(),
            detail: Some(format!("{MARK} (os error {MARK})")),
            ids: ids.clone(),
            ms: 12,
        },
        ScreenTrouble::Slow {
            command: "save_branch".to_owned(),
            ids,
            ms: 6_000,
        },
        ScreenTrouble::Unexpected {
            caught: MARK.to_owned(),
            name: MARK.to_owned(),
            message: MARK.to_owned(),
            stack: format!("{MARK}\n{MARK}@app://x/{MARK}:1:2\nat {MARK} ({MARK}:3:4)"),
        },
        ScreenTrouble::Unexpected {
            caught: "error".to_owned(),
            name: "TypeError".to_owned(),
            message: format!("undefined is not an object (evaluating '\"{MARK}\"')"),
            stack: String::new(),
        },
    ]
}

#[test]
fn nothing_of_hers_reaches_the_file_through_any_kind_of_line() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let mut lines: Vec<(Level, Line)> = marked_troubles().iter().map(line_of).collect();
    lines.push((
        Level::Error,
        Line::named("x", MARK).code(MARK).id("work", MARK),
    ));
    for text in [
        MARK.to_owned(),
        format!("Sk-{}", "ZAFIRO"),
        format!("{MARK}@correo.example"),
    ] {
        lines.push((Level::Warn, Line::new("x", "y").id("id", &text)));
        let composed: Box<dyn std::any::Any + Send> = Box::new(text.clone());
        lines.push((
            Level::Error,
            Line::new("panic", "rust").safe("says", panics::said(composed.as_ref())),
        ));
        lines.push((
            Level::Error,
            Line::new("git", "commit").word("says", git_kind(&text)),
        ));
        lines.push((
            Level::Error,
            Line::new("run", "end").word("kind", error_kind(&text)),
        ));
    }
    let written = write_all(folder.path(), &lines);
    for word in ["ZAFIRO", "llave", "correo"] {
        assert!(
            !written.contains(word),
            "{word} reached the file:\n{written}"
        );
    }
    assert!(written.contains("command save_branch · slow"), "{written}");
    Ok(())
}

#[test]
fn a_failed_command_says_what_failed_where_and_how_long_it_took() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let failed = ScreenTrouble::Failed {
        command: "save_branch".to_owned(),
        code: "io".to_owned(),
        detail: Some("Permission denied (os error 13)".to_owned()),
        ids: vec![
            ("workId".to_owned(), "mareas".to_owned()),
            (
                "branchId".to_owned(),
                "branches/ep1/ch-02/part-1.md".to_owned(),
            ),
        ],
        ms: 12,
    };
    let written = write_all(folder.path(), &[line_of(&failed)]);
    assert_eq!(
        written,
        format!(
            "{} ERROR command save_branch · io · work=mareas branch=branches/ep1/ch-02/part-1.md os-error=13 · 12 ms\n",
            noon().text
        )
    );
    Ok(())
}

#[test]
fn a_screen_error_keeps_the_engines_words_and_the_places_in_the_code() {
    let error = ScreenTrouble::Unexpected {
        caught: "error".to_owned(),
        name: "TypeError".to_owned(),
        message: "undefined is not an object (evaluating 'this.view.title')".to_owned(),
        stack: "open@tauri://localhost/main-AB12.js:3:45\n@tauri://localhost/main-AB12.js:9:1"
            .to_owned(),
    };
    let text = line_of(&error).1.text("t", Level::Error, 1);
    assert!(text.contains("evaluating 'this.view.title'"), "{text}");
    assert!(
        text.contains("at=open@main-AB12.js:3:45 at=@main-AB12.js:9:1"),
        "{text}"
    );
}

#[test]
fn a_panic_keeps_a_literal_message_and_the_numbers_of_the_library() {
    let literal: Box<dyn std::any::Any + Send> = Box::new("the kit has no levels");
    assert_eq!(panics::said(literal.as_ref()), "\"the kit has no levels\"");
    let bounds: Box<dyn std::any::Any + Send> =
        Box::new("index out of bounds: the len is 2 but the index is 9".to_owned());
    assert!(panics::said(bounds.as_ref()).contains("the len is 2"));
    let result: Box<dyn std::any::Any + Send> = Box::new(format!(
        "called `Result::unwrap()` on an `Err` value: {MARK}"
    ));
    assert!(!panics::said(result.as_ref()).contains("ZAFIRO"));
}

#[test]
fn the_same_line_within_a_minute_is_written_once_with_how_many_times() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let mut book = Book::new(folder.path().to_owned());
    let start = Instant::now();
    for ms in 0..5 {
        let line = Line::new("cloud", "turn").code("offline").took(ms);
        book.write(&noon(), Level::Warn, &line, start);
    }
    book.close_repeats(Some(start + Duration::from_secs(30)));
    assert_eq!(whole(folder.path()).lines().count(), 1);
    book.close_repeats(Some(start + Duration::from_secs(61)));
    let written = whole(folder.path());
    assert_eq!(written.lines().count(), 2);
    assert!(
        written.ends_with("cloud turn · offline · 5 times in a minute\n"),
        "{written}"
    );
    Ok(())
}

#[test]
fn a_day_goes_on_in_another_file_and_both_are_only_hers_to_read() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let first = folder.path().join("vivarium-2026-12-28.log");
    fs::write(&first, vec![b'.'; usize::try_from(FILE_MOST).unwrap_or(0)])?;
    write_all(folder.path(), &[(Level::Info, Line::new("app", "start"))]);
    let second = folder.path().join("vivarium-2026-12-28.2.log");
    assert_eq!(fs::metadata(&second)?.permissions().mode() & 0o777, 0o600);
    assert_eq!(fs::metadata(&first)?.len(), FILE_MOST);
    Ok(())
}

#[test]
fn two_weeks_and_ten_megabytes_are_kept_and_the_oldest_go_first() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let at = |name: &str| folder.path().join(name);
    fs::write(at("vivarium-2026-12-14.log"), "old")?;
    fs::write(at("notes.txt"), "not ours")?;
    let big = vec![b'.'; usize::try_from(ALL_MOST / 2).unwrap_or(0)];
    fs::write(at("vivarium-2026-12-20.log"), &big)?;
    fs::write(at("vivarium-2026-12-21.log"), &big)?;
    prune(folder.path(), "2026-12-28");
    assert!(!at("vivarium-2026-12-14.log").exists());
    assert!(!at("vivarium-2026-12-20.log").exists());
    assert!(at("vivarium-2026-12-21.log").exists());
    assert!(at("notes.txt").exists());
    Ok(())
}

#[test]
fn a_line_is_cut_at_its_limit_and_the_home_folder_is_a_tilde() {
    let mut line = Line::new("x", "y");
    for _ in 0..300 {
        line = line.id("id", "branches/ep1/part-1.md");
    }
    assert_eq!(line.text("t", Level::Info, 1).chars().count(), 2_000);
    clean::keep_home(Path::new("/Users/nora"));
    assert_eq!(
        clean::id("/Users/nora/Mareas/index.md"),
        "~/Mareas/index.md"
    );
}

#[test]
fn a_disk_that_refuses_is_left_in_silence() -> std::io::Result<()> {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("taken");
    fs::write(&file, "a file where the folder would be")?;
    assert_eq!(
        write_all(&file, &[(Level::Info, Line::new("app", "start"))]),
        ""
    );
    Ok(())
}

#[test]
fn a_refusal_keeps_its_reason_only_when_it_is_the_programs_own_sentence() {
    let refused = |detail: String| ScreenTrouble::Failed {
        command: "save_branch".to_owned(),
        code: "invalid".to_owned(),
        detail: Some(detail),
        ids: Vec::new(),
        ms: 1,
    };
    let own = "Claude is not connected";

    let (_, line) = line_of(&refused(own.to_owned()));
    assert!(line.what_it_says().contains(&format!("why=\"{own}\"")));

    for composed in [
        format!("{own}: {MARK}"),
        MARK.to_owned(),
        "Claude".to_owned(),
    ] {
        let (_, line) = line_of(&refused(composed));
        assert!(
            !line.what_it_says().contains("why="),
            "{}",
            line.what_it_says()
        );
    }
}
