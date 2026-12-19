//! # Spatial::Test::Path: path normalisation, relative paths and slugs

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Spatial::Path::{Relative, Relative_Or, Slash, Slug, Strip_Suffix};

#[test]
fn Slash_Normalises_Separators() {
	assert_eq!(Slash("a\\b\\c.rs"), "a/b/c.rs");

	assert_eq!(Slash("a/b/c.rs"), "a/b/c.rs");
}

#[test]
fn Relative_Strips_Root_And_Falls_Back() {
	let Root = Path::new("/tmp/root");

	let File = Root.join("a").join("b.rs");

	assert_eq!(Relative(Root, &File).as_deref(), Some("a/b.rs"));

	assert_eq!(Relative(Path::new("/elsewhere"), &File), None);

	assert_eq!(Relative_Or(Root, &File), "a/b.rs");

	assert_eq!(Relative_Or(Path::new("/elsewhere"), &File), "/tmp/root/a/b.rs");
}

#[test]
fn Strip_Suffix_Removes_Only_A_Trailing_Suffix() {
	assert_eq!(Strip_Suffix("a/b.rs", ".rs"), "a/b");

	assert_eq!(Strip_Suffix("a/b.txt", ".rs"), "a/b.txt");
}

#[test]
fn Slug_Replaces_Listed_Characters() {
	assert_eq!(
		Slug("Node/fs.read$Sync", &['/', '.', '$']),
		"Node_fs_read_Sync"
	);

	assert_eq!(Slug("receipt:r3/a.b", &['/', ':', '.']), "receipt_r3_a_b");
}
