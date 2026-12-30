//! # LibraryStore::Test::Model::a_plain_cell_escapes_html_and_when_keeps_comments: a plain cell escapes html and when keeps comments
//!
//! ## Contract
//!
//! - `Fn` pins the `a_plain_cell_escapes_html_and_when_keeps_comments` case as
//!   authored.

#[test]
fn Fn() {

	let Text = Projective::Render::Render::Fn(
		"Store",

		"Probe",

		"working-tree",

		&["When", "Why"],

		&[vec![
			String::from(
				"ContextKeyExpr.and(\n\t// note, with ( paren\n\tA,\n\tB\n)",
			),

			String::from("Element/<X>/ prefix"),
		]],
	);

	assert!(
		Text.contains("`// note, with ( paren`"),

		"a comment stays one code span: {Text}"
	);

	assert!(
		Text.contains("&lt;X>"),

		"a placeholder renders instead of vanishing as a tag: {Text}"
	);
}

use std::path::Path;

use crate::Support::Shared::Scratch::Fn as Scratch;
