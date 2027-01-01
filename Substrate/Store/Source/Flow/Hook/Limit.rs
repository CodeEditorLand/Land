//! # LibraryStore::Flow::Hook::Limit

/// The deepest dispatch allowed before a hook that writes a hooked table
/// stops instead of recursing without bound.
pub const Const: u32 = 4;

use super::*;
