//! # Hosted::Markdown::Table::Format::Markup::Void: childless HTML elements
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> bool`: whether `Name` is an element that never has
//!   children.
//!
//! ## Limits
//!
//! - A fixed tag list.

/// Whether `Name` is an element that never has children.
pub(in crate::Markdown::Table::Format) fn Fn(Name: &str) -> bool {
	const Tags: [&str; 14] = [
		"area", "base", "br", "col", "embed", "hr", "img", "input", "link",
		"meta", "param", "source", "track", "wbr",
	];

	Tags.contains(&Name)
}
