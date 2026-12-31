//! # LibraryStore::Flow::Reducer::External: a reducer handler an Element registers

/// A reducer handler an Element registers for a reducer whose derivation
/// lives in that Element rather than in this shared crate.
pub type ReducerExternal = fn(&Path) -> Result<String, String>;

use super::*;
