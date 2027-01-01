//! What tells that a file has changed without reading it.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;

// Include inode and change time to catch replacements and edits that keep their modification time.
pub(crate) type FileStamp = (u64, u64, i64, i64, i64, i64);

pub(crate) fn file_stamp(meta: &Metadata) -> FileStamp {
    (
        meta.ino(),
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.ctime(),
        meta.ctime_nsec(),
    )
}
