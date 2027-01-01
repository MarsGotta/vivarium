//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod add_tree;
pub(crate) mod finder;
pub(crate) mod left_behind;
pub(crate) mod new_tree;
pub(crate) mod open_space;
pub(crate) mod open_work;
pub(crate) mod settings;
pub(crate) mod space;
pub(crate) mod species;
#[cfg(test)]
mod tests;
pub(crate) mod trees;
