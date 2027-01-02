//! # LibraryStore::Flow::Hook::Limit: the deepest dispatch allowed before a hook that writes a hooked table stops instead of recursing without bound

/// The deepest dispatch allowed before a hook that writes a hooked table
/// stops instead of recursing without bound.
pub const Const: u32 = 4;

use super::*;
