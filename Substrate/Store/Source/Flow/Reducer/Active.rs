//! # LibraryStore::Flow::Reducer::Active

/// The outermost reducer currently executing (empty outside any `Run`).
pub fn Fn() -> String {
	S!(Running.with(|Cell| Cell.borrow().first().cloned()) |> Default)
}

use super::*;
use super::Running;
