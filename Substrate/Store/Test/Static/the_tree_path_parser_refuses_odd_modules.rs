//! # LibraryStore::Test::Static::the_tree_path_parser_refuses_odd_modules: the tree path parser refuses odd modules
//!
//! ## Contract
//!
//! - `Fn` pins the `the_tree_path_parser_refuses_odd_modules` case as authored.

#[test]
fn Fn() {

	for Module in [
		"",

		"vs",

		"vs/",

		"vs/workbench",

		"vs/workbench/contrib",

		"vs/workbench/contrib/",

		"vs/workbench/services/",

		"vs/platform/",

		"not/vs/path",

		"vs//contrib/x",

		"vs/\u{00e9}/contrib/x",
	] {
		let _ = LibraryStore::Knowledge::Tree::Of::Fn(Module);
	}

	assert!(
		LibraryStore::Knowledge::Tree::Of::Fn(
			"vs/workbench/contrib/terminal/browser/terminal.ts"
		)
		.is_some()
	);

	assert!(
		LibraryStore::Knowledge::Tree::Of::Fn(
			"vs/platform/files/common/files.ts"
		)
		.is_some()
	);

	assert!(LibraryStore::Knowledge::Tree::Of::Fn("").is_none());

	assert!(LibraryStore::Knowledge::Tree::Of::Fn("vs").is_none());

	assert!(LibraryStore::Knowledge::Tree::Of::Fn("vs/workbench").is_none());

	assert!(
		LibraryStore::Knowledge::Tree::Of::Fn("vs/workbench/contrib/")
			.is_none()
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
