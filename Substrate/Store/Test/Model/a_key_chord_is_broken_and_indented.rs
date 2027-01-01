//! # LibraryStore::Test::Model::a_key_chord_is_broken_and_indented: a key chord is broken and indented
//!
//! ## Contract
//!
//! - `Fn` pins the `a_key_chord_is_broken_and_indented` case as authored.

#[test]
fn Fn() {

	let Text = Projective::Render::Render::Fn(
		"Store",

		"Probe",

		"working-tree",

		&["Key"],

		&[vec![String::from(
			"KeyMod.CtrlCmd | KeyMod.Shift | KeyCode.LeftArrow",
		)]],
	);

	assert!(
		Text.contains(
			"`KeyMod.CtrlCmd`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| \
			 KeyMod.Shift`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| KeyCode.LeftArrow`"
		),

		"a chord breaks one key part per indented line: {Text}"
	);
}

use std::path::Path;

use crate::Support::Shared::Scratch::Fn as Scratch;
