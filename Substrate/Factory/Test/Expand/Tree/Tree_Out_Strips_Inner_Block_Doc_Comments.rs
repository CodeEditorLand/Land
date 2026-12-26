//! # Factory::Test::Expand::Tree::Tree_Out_Strips_Inner_Block_Doc_Comments: block doc stripping
//!
//! ## Contract
//!
//! - A crate root listed in `Roots` loses its leading inner block doc comments
//!   (including nested ones), inner line doc comments and inner attributes,
//!   while its ordinary items stay; this also holds after a lexeme call forces
//!   the file through token rewriting.

#[test]
fn Fn() {
	let Root = Temp_Root("TreeStrip");

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	fs::create_dir_all(&Authored).expect("authored dir");

	fs::write(
		Authored.join("Library.rs"),

		"/*! crate docs /* nested */ still docs ] */\n#![allow(dead_code)]\n//! line docs [with] brackets\npub fn Value() -> i32 { T!(Or(None, 1)) }\n",
	)
	.expect("library");

	let Summary =
		Tree::Out::Fn(&Authored, &Out, &["Library.rs"]).expect("tree expands");

	assert_eq!(Summary.Authored, 1);

	let Generated =
		fs::read_to_string(Out.join("Library.rs")).expect("generated");

	assert!(!Generated.contains("crate docs"), "{Generated}");

	assert!(!Generated.contains("still docs"), "{Generated}");

	assert!(!Generated.contains("line docs"), "{Generated}");

	assert!(!Generated.contains('#'), "{Generated}");

	assert!(Has(&Generated, "pub fn Value() -> i32"), "{Generated}");

	assert!(Has(&Generated, "(None).unwrap_or(1)"), "{Generated}");

	let _ = fs::remove_dir_all(&Root);
}

use std::fs;

use Factory::Tree;

use crate::Support::{Has::Fn as Has, TempRoot::Fn as Temp_Root};
