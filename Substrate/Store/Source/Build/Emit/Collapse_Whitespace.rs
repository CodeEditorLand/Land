//! # LibraryStore::Build::Emit::Collapse_Whitespace: collapse every whitespace run to one space so text substituted into a line comment stays on one line

/// Collapse every whitespace run to one space so text substituted into a line
/// comment stays on one line.
pub(super) fn Fn(Text: &str) -> String {
	Text.split_whitespace().collect::<Vec<_>>().join(" ")
}
