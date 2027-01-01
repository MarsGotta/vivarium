//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod outline;
pub(crate) mod outline_edit;
pub(crate) mod outline_views;
pub(crate) mod space_documents;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod tone_guide;
pub(crate) mod views;
