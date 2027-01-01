use super::*;

fn thing(kind: Kind, blocks: Vec<Block>) -> Thing {
    Thing {
        kind,
        title: "Lena, la del faro".to_owned(),
        added: "2026-12-27".to_owned(),
        origin: "faro.srt".to_owned(),
        media: None,
        more: Vec::new(),
        pages: None,
        blocks,
    }
}

#[test]
fn subtitles_keep_when_and_who() {
    let blocks = from_subtitles(
        "1\n00:00:05,000 --> 00:00:08,000\nNora: ¿Cuándo enciendes el faro?\n\n2\n00:03:21,100 --> 00:03:25,000\n<v Lena>Cuando cae la tarde.\n",
    );
    let written = compose(&thing(Kind::Interview, blocks));
    assert!(
        written.contains("\n[00:05] **Nora**: ¿Cuándo enciendes el faro? ^l0001\n"),
        "{written}"
    );
    let read = parse(&written);
    assert_eq!(read.lines[1].time.as_deref(), Some("03:21"));
    assert_eq!(read.lines[1].speaker.as_deref(), Some("Lena"));
    assert_eq!(read.lines[1].text, "Cuando cae la tarde.");
    assert_eq!(facts(&written).kind, Kind::Interview);
}

#[test]
fn a_text_is_an_interview_only_when_its_lines_say_who_speaks() {
    let (kind, _) = from_text("Nora: ¿Llueve?\nLena: A ratos.\n");
    assert_eq!(kind, Kind::Interview);
    let (kind, blocks) =
        from_text("Nota: regar poco.\nEl faro se enciende de noche.\nY se apaga.\n");
    assert_eq!(kind, Kind::Document);
    assert_eq!(blocks.len(), 3);
}

#[test]
fn text_from_outside_forms_no_markdown() {
    let blocks = from_paragraphs(&[
        "![x](http://a) <script> [y](z) *w* ^l9".to_owned(),
        "# no".to_owned(),
        "1. no".to_owned(),
    ]);
    let written = compose(&thing(Kind::Web, blocks));
    assert!(
        !written.contains(" [x](") && !written.contains(" <script"),
        "{written}"
    );
    let read = parse(&written);
    assert_eq!(read.lines[0].text, "![x](http://a) <script> [y](z) *w* ^l9");
    assert_eq!(read.lines[1].text, "# no");
    assert_eq!(read.lines[2].text, "1. no");
}

#[test]
fn attributing_and_underlining_change_only_their_line() {
    let written = compose(&thing(
        Kind::Transcript,
        from_subtitles("00:00:05.000 --> 00:00:06.000\nBuenas.\n"),
    ));
    let named = attribute(&written, "l0001", Some("Theo"), None).unwrap_or_default();
    assert!(
        named.contains("\n[00:05] **Theo**: Buenas. ^l0001\n"),
        "{named}"
    );
    let marked = underline(&named, "l0001", true);
    assert_eq!(facts(&marked).underlined, vec!["l0001".to_owned()]);
    assert_eq!(underline(&marked, "l0001", false), named);
}

#[test]
fn underlining_writes_inside_a_header_the_author_closed_with_dots() {
    let source = "---\ntype: Material\n...\n\nOtra ^l0001\n";
    let marked = underline(source, "l0001", true);
    assert_eq!(
        marked,
        "---\ntype: Material\nx-vivarium-underlined: \"l0001\"\n...\n\nOtra ^l0001\n"
    );
    assert_eq!(underline(&marked, "l0001", false), source);
}

#[test]
fn underlining_ends_its_line_as_the_file_ends_its_own() {
    let source = "---\r\ntype: Material\r\n---\r\n\r\nOtra ^l0001\r\n";
    assert_eq!(
        underline(source, "l0001", true),
        "---\r\ntype: Material\r\nx-vivarium-underlined: \"l0001\"\r\n---\r\n\r\nOtra ^l0001\r\n"
    );
}

#[test]
fn a_name_from_a_file_is_a_name_or_nothing() {
    let blocks = from_subtitles(
        "00:00:01.000 --> 00:00:02.000\n<v ![x](http://a)>Hola.\n\n00:00:03.000 --> 00:00:04.000\n<v **Nora**>Adiós.\n",
    );
    let written = compose(&thing(Kind::Transcript, blocks));
    let read = parse(&written);
    assert!(
        read.lines.iter().all(|line| line.speaker.is_none()),
        "{written}"
    );
    assert_eq!(read.lines[1].text, "Adiós.");
}

#[test]
fn the_picture_link_never_leaves_its_folder_or_breaks() {
    let link = |media: &str| {
        let mut picture = thing(Kind::Image, Vec::new());
        picture.media = Some(media.to_owned());
        compose(&picture)
    };
    assert!(link("a.assets/faro (1).png").contains("![](a.assets/faro%20%281%29.png)"));
    for bad in [
        "/etc/x.png",
        "../x.png",
        "a/../x.png",
        "http://a/x.png",
        "a\nb.png",
        "file:x",
    ] {
        let written = link(bad);
        assert!(
            !written.contains("![](") && !written.contains("x-vivarium-media"),
            "{bad}: {written}"
        );
    }
}

/// Pieces that Markdown and the line's own form could read as something else.
const NASTY: [&str; 33] = [
    "a",
    "ñ",
    " ",
    "*",
    "**",
    "\\",
    "[",
    "]",
    "(",
    ")",
    "<",
    ">",
    "!",
    "#",
    "-",
    "+",
    "=",
    "~",
    "`",
    "_",
    "|",
    "^",
    " ^l0001",
    ": ",
    " → **",
    "[03:14] ",
    "1.",
    "\"",
    "---",
    "<img src=x>",
    "](http://a)",
    "{",
    "&lt;",
];

/// A fixed run of pseudo-random texts, so a failure repeats.
fn texts() -> impl FnMut() -> String {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % 997).unwrap_or(0)
    };
    move || {
        let length = 1 + next() % 12;
        let text: String = (0..length).map(|_| NASTY[next() % NASTY.len()]).collect();
        crate::canon::squeeze(&text)
    }
}

/// Every mark that could make markup is escaped, or is one the file's form writes itself.
fn forms_no_markup(written: &str) -> bool {
    let body = crate::front::frontmatter::split(written).body;
    let mut escaped = false;
    body.chars().all(|c| {
        let bare = !escaped && "[]<`".contains(c);
        escaped = !escaped && c == '\\';
        !bare
    })
}

#[test]
fn what_comes_from_outside_is_the_same_text_however_often_it_is_written() {
    let mut any = texts();
    for round in 0..3000 {
        let (speaker, words, other, title) = (any(), any(), any(), any());
        if [&speaker, &words, &other, &title]
            .iter()
            .any(|text| text.is_empty())
        {
            continue;
        }
        let mut made = thing(
            Kind::Interview,
            vec![
                Block::Heading(title.clone()),
                Block::Line {
                    time: (round % 2 == 0).then(|| "00:05".to_owned()),
                    speaker: (round % 3 > 0).then(|| speaker.clone()),
                    addressee: None,
                    text: words.clone(),
                },
            ],
        );
        made.title.clone_from(&title);
        let written = compose(&made);
        let read = parse(&written);
        assert_eq!(read.title, title, "{written}");
        assert_eq!(read.scenes[0].title, title, "{written}");
        assert_eq!(read.lines[0].text, words, "{written}");
        assert_eq!(
            read.lines[0].speaker,
            (round % 3 > 0).then(|| speaker.clone()),
            "{written}"
        );
        assert!(
            forms_no_markup(&written.replace("[00:05] ", "")),
            "{written}"
        );

        survives_being_attributed(&written, &made, &words, &speaker, &other);
    }
}

fn survives_being_attributed(written: &str, made: &Thing, words: &str, speaker: &str, other: &str) {
    let named = attribute(written, "l0001", Some(other), Some(speaker)).unwrap_or_default();
    let read = parse(&named);
    assert_eq!(read.lines[0].text, words, "{named}");
    assert_eq!(read.lines[0].speaker.as_deref(), Some(other), "{named}");
    assert_eq!(read.lines[0].addressee.as_deref(), Some(speaker), "{named}");
    assert!(forms_no_markup(&named.replace("[00:05] ", "")), "{named}");
    let again = attribute(&named, "l0001", made_speaker(made), None).unwrap_or_default();
    assert_eq!(again, written);
}

fn made_speaker(thing: &Thing) -> Option<&str> {
    match thing.blocks.last() {
        Some(Block::Line { speaker, .. }) => speaker.as_deref(),
        _ => None,
    }
}

#[test]
fn a_line_that_says_to_whom_keeps_both_names() {
    let (_, blocks) = from_text("Iris → Nora: ¿Qué llave?\nNora: La de la barca.\n");
    let written = compose(&thing(Kind::Interview, blocks));
    assert!(
        written.contains("**Iris** → **Nora**: ¿Qué llave? ^l0001"),
        "{written}"
    );
}

#[test]
fn e163_a_thing_written_again_keeps_what_the_author_added_to_its_header() {
    let old = "---\ntype: Material\ntitle: \"A\"\nx-vivarium-context: never\nmine:\n  - uno\n---\n\n# A\n";
    let new = "---\ntype: Material\ntitle: \"A\"\n---\n\n# A\n\nOtra ^l0001\n";
    let kept = keeping_entries(old, new);
    assert_eq!(
        kept,
        "---\ntype: Material\ntitle: \"A\"\nx-vivarium-context: never\nmine:\n  - uno\n---\n\n# A\n\nOtra ^l0001\n"
    );
    assert!(kept_back(&kept));
    assert!(!kept_back(new));
    assert!(kept_back("---\ntitle: [\n---\n"));
}
