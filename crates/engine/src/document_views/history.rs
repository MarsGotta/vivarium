//! The day a decision was first marked as decided, read from the file's versions (DocVistaTexto: «14 nov, del
//! historial»). A decision whose marker says no day («(decidido)») has none of its own: the first version, counting back
//! from the newest, that no longer has it decided gives the day by the version after it.
//!
//! The versions are read once for each revision of the file and the answer is kept under `.vivarium/cache/`, named by
//! the hash of the file's path, its revision and the titles asked about, so a view never walks the versions twice for
//! the same bytes. The cache can be made again; nothing here writes the author's folder besides it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::{Document, MentionNames, ViewWords, decided_titles, view_blocks};

use crate::store::{self, Directory};

/// The most versions read back for one view: a decision older than these has no day, and none is made up.
const WALK: usize = 300;

/// When each of `titles` first stood as decided in the versions of `file`, in seconds since 1970. A title the versions
/// do not settle (it was decided before the versions that are kept, or the history cannot be read) has no entry.
///
/// `revision` is the hash of the bytes the view was read from.
pub(crate) fn decided_since(
    root: &Path,
    file: &Path,
    revision: &str,
    words: &ViewWords,
    titles: &[String],
) -> BTreeMap<String, u32> {
    if titles.is_empty() {
        return BTreeMap::new();
    }
    let Ok(directory) = Directory::open(root) else {
        return BTreeMap::new();
    };
    let relative = cache_path(file, revision, titles);
    if let Some(kept) = directory
        .read(&relative)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<BTreeMap<String, u32>>(&bytes).ok())
    {
        return kept;
    }
    let (found, current) = walk(root, file, revision, words, titles);
    // Kept only when the newest version is the bytes the view shows: a save the versions have not recorded yet could
    // still change the answer.
    if current && let Ok(json) = serde_json::to_vec(&found) {
        let _ = store::create_cache_file(&directory, &relative, &json);
    }
    found
}

fn cache_path(file: &Path, revision: &str, titles: &[String]) -> std::path::PathBuf {
    let mut key = file.to_string_lossy().into_owned();
    key.push('\0');
    key.push_str(revision);
    for title in titles {
        key.push('\0');
        key.push_str(title);
    }
    Path::new(".vivarium/cache/decided-days").join(format!("{}.json", store::hash(key.as_bytes())))
}

/// Walks the versions from the newest back, for as long as a title stays decided. Returns what it found, and whether
/// the newest version holds exactly the bytes the view was read from.
fn walk(
    root: &Path,
    file: &Path,
    revision: &str,
    words: &ViewWords,
    titles: &[String],
) -> (BTreeMap<String, u32>, bool) {
    let mut found = BTreeMap::new();
    let Some(versions) = store::list(root, file) else {
        return (found, false);
    };
    let mut open: BTreeSet<&str> = titles.iter().map(String::as_str).collect();
    let mut current = false;
    for (at, version) in versions.iter().enumerate() {
        if open.is_empty() {
            break;
        }
        if at == WALK {
            // Not settled: what is still open has no day.
            for title in &open {
                found.remove(*title);
            }
            return (found, current);
        }
        let Some(bytes) = store::bytes_of(root, &version.id, file) else {
            return (found, current);
        };
        if at == 0 {
            current = store::hash(&bytes) == revision;
        }
        let decided: BTreeSet<String> = String::from_utf8(bytes)
            .map(|source| {
                let document = Document::parse(source);
                let blocks = view_blocks(&document, words, &MentionNames::default());
                decided_titles(&blocks, words).into_iter().collect()
            })
            .unwrap_or_default();
        open.retain(|title| {
            if decided.contains(*title) {
                found.insert((*title).to_owned(), version.at);
                true
            } else {
                false
            }
        });
    }
    (found, current)
}
