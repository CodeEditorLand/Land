//! # LibraryStore::Flow::Reducer::Active: the outermost reducer currently executing (empty outside any `Run`)

/// The outermost reducer currently executing (empty outside any `Run`).
pub fn Fn() -> String {
	S!(Running.with(|Cell| Cell.borrow().first().cloned()) |> Default)
}

use super::{Running, *};
