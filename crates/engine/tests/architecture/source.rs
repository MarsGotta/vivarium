//! The code of the engine as text, for the tests that hold its shape: they read the source, because no compiler checks what they ask.

use std::error::Error;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

const FOR_TESTS: &str = "#[cfg(test)]";

/// A file of a crate, without what only its tests compile.
pub(crate) struct Source {
    /// The module it is, from the root of the crate.
    pub(crate) module: Vec<String>,
    /// Its code, without comments, strings and letters between quotes.
    pub(crate) code: String,
    /// The same with the strings and the letters, for what a string can break as well as a name.
    pub(crate) said: String,
}

impl Source {
    pub(crate) fn name(&self) -> String {
        self.module.join("/")
    }
}

/// The code of a file without its comments, its strings and what is only for its tests.
pub(crate) fn bare(source: &str) -> String {
    let (code, _) = plain(source);
    cut(&code, &test_items(&code))
}

/// The code twice, without comments: without its strings and letters between quotes, and with them. What is left out is blank,
/// so that a place is the same place in both.
fn plain(source: &str) -> (String, String) {
    let (mut code, mut said) = (String::new(), String::new());
    let mut rest = source;
    while let Some(next) = rest.chars().next() {
        let skip = silent(rest);
        let (piece, after) = rest.split_at(skip.unwrap_or(next.len_utf8()));
        let blank = " ".repeat(piece.len());
        code.push_str(if skip.is_some() { &blank } else { piece });
        said.push_str(if piece.starts_with("//") {
            &blank
        } else {
            piece
        });
        rest = after;
    }
    (code, said)
}

/// How much of what starts here is no code: a comment, a string or a letter between quotes.
fn silent(rest: &str) -> Option<usize> {
    if rest.starts_with("//") {
        return Some(rest.find('\n').unwrap_or(rest.len()));
    }
    if let Some(raw) = rest.strip_prefix("r#\"") {
        return Some(raw.find("\"#").map_or(rest.len(), |at| at + 5));
    }
    match rest.chars().next()? {
        '"' => Some(closing(rest, '"')),
        '\'' if rest[1..].starts_with('\\') => Some(closing(rest, '\'')),
        '\'' => {
            let letter = rest[1..].chars().next()?.len_utf8();
            rest[1 + letter..].starts_with('\'').then_some(letter + 2)
        }
        _ => None,
    }
}

/// Where what `quote` opens here ends.
fn closing(rest: &str, quote: char) -> usize {
    let mut escaped = false;
    for (at, letter) in rest.char_indices().skip(1) {
        match letter {
            '\\' if !escaped => escaped = true,
            letter if letter == quote && !escaped => return at + 1,
            _ => escaped = false,
        }
    }
    rest.len()
}

/// Where what is only for the tests stands.
fn test_items(code: &str) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find(FOR_TESTS) {
        let start = from + at;
        let after = start + FOR_TESTS.len();
        from = after + item(&code[after..]);
        found.push(start..from);
    }
    found
}

fn cut(text: &str, out: &[Range<usize>]) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut from = 0;
    for range in out {
        kept.push_str(&text[from..range.start]);
        from = range.end;
    }
    kept.push_str(&text[from..]);
    kept
}

/// How long the item that starts here is: up to its semicolon, or to the brace that closes it.
fn item(code: &str) -> usize {
    let mut depth = 0_usize;
    for (at, letter) in code.char_indices() {
        match letter {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 && letter == '}' {
                    return at + 1;
                }
            }
            ';' if depth == 0 => return at + 1,
            _ => {}
        }
    }
    code.len()
}

/// The modules in files of their own that `code`, the code of `module`, declares only for its tests.
fn only_for_tests(module: &[String], code: &str) -> Vec<Vec<String>> {
    let inside = if module == ["lib"] { &[] } else { module };
    let items = code.split(FOR_TESTS).skip(1);
    let declared = items.filter_map(|rest| {
        let (_, name) = rest[..item(rest)].split_once("mod ")?;
        Some(name.strip_suffix(';')?.to_owned())
    });
    declared.map(|name| [inside, &[name]].concat()).collect()
}

fn files(folder: &Path, found: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, found)?;
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// The files of the engine, without the ones that only test it.
pub(crate) fn sources() -> Result<Vec<Source>, Box<dyn Error>> {
    sources_of(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
}

/// The files under the `src` of a crate, without the ones that only test it.
pub(crate) fn sources_of(src: &Path) -> Result<Vec<Source>, Box<dyn Error>> {
    let (mut paths, mut out, mut tests) = (Vec::new(), Vec::new(), Vec::new());
    files(src, &mut paths)?;
    for path in paths {
        let inside = path.strip_prefix(src)?.with_extension("");
        let parts = inside.iter().map(|part| part.to_string_lossy());
        let module: Vec<String> = parts.map(std::borrow::Cow::into_owned).collect();
        let (code, said) = plain(&fs::read_to_string(&path)?);
        tests.extend(only_for_tests(&module, &code));
        let items = test_items(&code);
        let (code, said) = (cut(&code, &items), cut(&said, &items));
        out.push(Source { module, code, said });
    }
    let named = |part: &String| part == "tests" || part.ends_with("_tests");
    out.retain(|file| {
        !file.module.iter().any(named) && !tests.iter().any(|test| file.module.starts_with(test))
    });
    Ok(out)
}
