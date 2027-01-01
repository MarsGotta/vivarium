//! A panic is written with where it happened and, of what it says, only what cannot carry her words.

use std::any::Any;
use std::panic;

use super::{Level, Line, clean};

/// The beginnings of the standard library's own messages that hold only numbers or fixed words.
const STANDARD: [&str; 7] = [
    "index out of bounds",
    "range start index",
    "range end index",
    "slice index starts at",
    "attempt to ",
    "called `Option::unwrap()` on a `None` value",
    "called `Result::unwrap()` on an `Err` value",
];

/// Writes each panic, then does what was done before.
pub(super) fn watch() {
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let at = info.location().map_or_else(String::new, |at| {
            format!("{}:{}", clean::from_home(at.file()), at.line())
        });
        let line = Line::new("panic", "rust").id("at", &at);
        super::note(Level::Error, line.safe("says", said(info.payload())));
        super::flush();
        before(info);
    }));
}

/// What may be repeated of a panic's message. A literal one is the program's own; a composed one
/// may quote the text it failed on, so only the standard library's numbers are kept.
pub(super) fn said(payload: &(dyn Any + Send)) -> String {
    if let Some(literal) = payload.downcast_ref::<&'static str>() {
        return format!("\"{literal}\"");
    }
    let Some(composed) = payload.downcast_ref::<String>() else {
        return clean::OMITTED.to_owned();
    };
    if composed.starts_with("byte index ") {
        return "\"byte index not a char boundary\"".to_owned();
    }
    STANDARD
        .iter()
        .find(|known| composed.starts_with(*known))
        .map_or_else(
            || clean::OMITTED.to_owned(),
            |known| match composed.split_once(':') {
                Some((before, _)) if known.starts_with("called") => format!("\"{before}\""),
                _ if composed.contains(['"', '`']) => format!("\"{known}\""),
                _ => format!("\"{composed}\""),
            },
        )
}
