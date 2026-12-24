//! # LibraryStore::Flow::Reducer::Active

use super::*;
use super::Running;

/// The outermost reducer currently executing (empty outside any `Run`).
pub fn Fn() -> String {
	S!(Running.with(|Cell| Cell.borrow().first().cloned()) |> Default)
}
