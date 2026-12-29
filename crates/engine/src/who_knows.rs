//! «Quién sabe qué»: who knows, suspects or does not know each secret at the end of a part, computed
//! from the secrets' own files. It keeps nothing of its own.

mod change;
mod read;
mod types;

pub(crate) use change::{Change, changed};
pub(crate) use read::{Study, read, sentence};
pub(crate) use types::declarations;
pub use types::{
    KnowsCell, KnowsMoment, KnowsPerson, KnowsSecret, KnowsState, LaterKnows, WhoKnows,
};
