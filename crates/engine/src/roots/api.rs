//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod actions;
pub(crate) mod additions;
pub(crate) mod catalogue;
pub(crate) mod convert;
pub(crate) mod links;
pub(crate) mod open_root;
pub(crate) mod page;
pub(crate) mod properties;
pub(crate) mod templates;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod views;
