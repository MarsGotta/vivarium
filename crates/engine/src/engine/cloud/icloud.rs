//! Whether a folder is inside iCloud, which may rename or double the repository's files.

use std::path::Path;

/// The attributes macOS puts on a folder iCloud keeps, Desktop and Documents among them.
const PROVIDER: &str = "com.apple.file-provider-domain-id";
const DESKTOP: &str = "com.apple.icloud.desktop";

/// Whether the path is inside iCloud Drive by its place.
fn by_place(path: &Path) -> bool {
    let text = path.to_string_lossy();
    text.contains("/Library/Mobile Documents/") || text.contains("/Library/CloudStorage/iCloud")
}

/// Whether the folder itself says iCloud keeps it.
fn marked(folder: &Path) -> bool {
    let mut value = [0_u8; 512];
    let provider = rustix::fs::getxattr(folder, PROVIDER, &mut value[..])
        .is_ok_and(|size| String::from_utf8_lossy(&value[..size]).contains("CloudDocs"));
    provider || rustix::fs::getxattr(folder, DESKTOP, &mut value[..]).is_ok()
}

/// Whether the folder, or where it would be, is inside iCloud.
pub(super) fn holds(folder: &Path) -> bool {
    let real = folder
        .ancestors()
        .find_map(|above| {
            let real = above.canonicalize().ok()?;
            Some(real.join(folder.strip_prefix(above).ok()?))
        })
        .unwrap_or_else(|| folder.to_path_buf());
    by_place(&real) || real.ancestors().any(marked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e119_a_folder_inside_icloud_drive_is_told_apart() {
        let drive = Path::new("/Users/nora/Library/Mobile Documents/com~apple~CloudDocs/Space");
        assert!(holds(drive));
        assert!(!holds(Path::new("/Users/nora/Space")));
    }
}
