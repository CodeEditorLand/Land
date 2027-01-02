//! # TestSupport::SourceTree::Trimmed: read a router and its leaves with leading inner doc comments dropped
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Relative>) -> String`: concatenates every `Leaves::Fn` leaf in
//!   sorted path order after dropping leading blank lines, inner doc comments
//!   (`//!`) and inner attributes (`#![`) so the concatenation parses as one
//!   Rust module.
//!
//! ## Limits
//!
//! - Drops only leading header lines of each leaf; the item text stays unchanged.

/// Read the router and leaves with leading inner doc comments dropped from each part.
pub fn Fn(Root: &Path, Relative: &str) -> String {
	let mut Out = String::new();

	for Leaf in Leaves::Fn(Root, Relative) {
		let mut Skipping = true;

		for Line in Leaf.Text.lines() {
			let Trim = Line.trim_start();

			if Skipping {
				if Trim.is_empty() || Trim.starts_with("//!") || Trim.starts_with("#![") {
					continue;
				}

				Skipping = false;
			}

			Out.push_str(Line);

			Out.push('\n');
		}
	}

	Out
}

use super::Leaves;

use std::path::Path;
