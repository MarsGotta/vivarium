//! The store on a real folder: what several subjects of its tests ask of it.

mod interrupted;
mod saving;
mod waiting;

use std::os::unix::fs::{PermissionsExt, symlink};
use std::time::Duration;

use super::*;

fn leftovers(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for item in fs::read_dir(dir)? {
        names.push(item?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}
