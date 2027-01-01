//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod block_move;
pub(crate) mod comments;
pub(crate) mod landing;
pub(crate) mod media;
pub(crate) mod named_version;
pub(crate) mod open_files;
pub(crate) mod outside;
pub(crate) mod outside_files;
pub(crate) mod part;
pub(crate) mod part_cover;
pub(crate) mod point_of_view;
pub(crate) mod read_only;
pub(crate) mod recorder;
pub(crate) mod redone;
pub(crate) mod scenes;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod thumbnail;
pub(crate) mod versions;
