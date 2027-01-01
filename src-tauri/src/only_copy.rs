//! One copy of the app at a time. The Finder and the Dock bring the open one to the front by themselves, but a copy kept in another
//! folder, or `open -n`, starts a second one: it would note that the first did not close, and take the port the author's devices know.

use std::fs::{DirBuilder, File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use crate::mac::finder;
use crate::record;

/// The file the open copy keeps locked. It says which app that copy is.
const LOCK: &str = "open";
/// How many times a copy looks before it gives up, a tenth of a second apart: the one she has just closed may still be ending.
const LOOKS: usize = 20;

/// The lock lasts for as long as its file is open, which is as long as the app.
static HELD: OnceLock<File> = OnceLock::new();

/// Whether this copy is the only one. When it is not, the other comes to the front.
pub(crate) fn is_only() -> bool {
    // An app that cannot say it is open opens all the same.
    let Some(mut file) = record::folder().and_then(|folder| lock_file(&folder)) else {
        return true;
    };
    for _ in 0..LOOKS {
        if !matches!(file.try_lock(), Err(TryLockError::WouldBlock)) {
            say_which(&mut file);
            let _ = HELD.set(file);
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    show_the_other(&mut file);
    false
}

fn lock_file(folder: &Path) -> Option<File> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .ok()?;
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .open(folder.join(LOCK))
        .ok()
}

/// Writes in the file which app this copy is. Without it a second one still ends; it only cannot bring this one to the front.
fn say_which(file: &mut File) {
    let app = std::env::current_exe()
        .ok()
        .and_then(|program| app_of(&program));
    let name = app.unwrap_or_default();
    let _ = file
        .set_len(0)
        .and_then(|()| file.write_all(name.as_os_str().as_encoded_bytes()));
}

fn show_the_other(file: &mut File) {
    let mut app = String::new();
    if file.read_to_string(&mut app).is_ok() && !app.is_empty() {
        // macOS brings to the front an app that is open already. One that it cannot show stays where it is.
        let _ = finder::open(Path::new(&app));
    }
}

/// The app a program is in, which is what macOS opens.
fn app_of(program: &Path) -> Option<PathBuf> {
    program
        .ancestors()
        .find(|folder| folder.extension().is_some_and(|name| name == "app"))
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_of_a_program_is_the_bundle_that_holds_it() {
        let program = Path::new("/Applications/Vivarium.app/Contents/MacOS/vivarium");
        assert_eq!(
            app_of(program),
            Some(PathBuf::from("/Applications/Vivarium.app"))
        );
        assert_eq!(app_of(Path::new("/obra/target/debug/vivarium")), None);
    }
}
