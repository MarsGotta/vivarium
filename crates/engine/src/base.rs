//! What every domain needs and knows nothing of writing: errors, the log of what goes wrong, names, who did something.

pub(crate) mod assistants;
pub(crate) mod base64;
pub(crate) mod error;
pub(crate) mod locks;
pub(crate) mod names;
pub(crate) mod picture;
pub(crate) mod random;
pub(crate) mod reads;
#[cfg(test)]
pub(crate) mod test_folder;
pub(crate) mod tls;
pub(crate) mod trouble_log;
pub(crate) mod who;
