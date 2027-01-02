//! # TestSupport::SourceTree::Read: read a router file and its module tree as one text
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Relative>) -> String`: concatenates every `Leaves::Fn` leaf text
//!   in sorted path order, each followed by a newline.
//!
//! ## Limits
//!
//! - Reads only; unreadable files are skipped by `Leaves::Fn`.

/// Read `<Root>/<Relative>.rs` plus every `.rs` file under `<Root>/<Relative>/` as one text.
pub fn Fn(Root: &Path, Relative: &str) -> String {
	let mut Out = String::new();

	for Leaf in Leaves::Fn(Root, Relative) {
		Out.push_str(&Leaf.Text);

		Out.push('\n');
	}

	Out
}

use super::Leaves;

use std::path::Path;
