/// One line of a text: where its content starts and ends, and where the next line starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    pub(crate) start: usize,
    pub(crate) content_end: usize,
    pub(crate) end: usize,
}

/// Splits `text` into lines, keeping every byte accounted for: `\n` and `\r\n` end a line.
pub(crate) fn lines(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let line = line_at(text, start);
        start = line.end;
        out.push(line);
    }
    out
}

fn line_at(text: &str, start: usize) -> Line {
    match text[start..].find('\n') {
        Some(rel) => {
            let newline = start + rel;
            let carriage = newline > start && text.as_bytes()[newline - 1] == b'\r';
            Line {
                start,
                content_end: if carriage { newline - 1 } else { newline },
                end: newline + 1,
            }
        }
        None => Line {
            start,
            content_end: text.len(),
            end: text.len(),
        },
    }
}
