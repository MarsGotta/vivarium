//! What this Mac is called: its name in Sistema › General › Información, which the copy in the cloud and the paired phones show.
//!
//! Debug builds started with `VIVARIUM_DEBUG_DEVICE` are called that, so that two checks on one computer are two devices.

use std::process::Command;

/// The computer's name, or «Mac» when it cannot be read.
pub(crate) fn name() -> String {
    #[cfg(debug_assertions)]
    if let Ok(name) = std::env::var("VIVARIUM_DEBUG_DEVICE") {
        return named(&name);
    }
    let told = Command::new("/usr/sbin/scutil")
        .args(["--get", "ComputerName"])
        .output();
    named(&told.map_or_else(
        |_| String::new(),
        |told| String::from_utf8_lossy(&told.stdout).into_owned(),
    ))
}

/// One line without control characters, never empty.
fn named(told: &str) -> String {
    let name: String = told.chars().filter(|ch| !ch.is_control()).collect();
    let name = name.trim();
    if name.is_empty() {
        "Mac".to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn e126_a_device_has_one_line_as_its_name() {
        assert_eq!(named("Mac de Nora\n"), "Mac de Nora");
        assert_eq!(named(" \n"), "Mac");
    }
}
