//! # Spatial::Test::Path::Strip_Suffix_Removes_Only_A_Trailing_Suffix: strip suffix removes only a trailing suffix

#[test]
fn Fn() {
	assert_eq!(Strip_Suffix("a/b.rs", ".rs"), "a/b");

	assert_eq!(Strip_Suffix("a/b.txt", ".rs"), "a/b.txt");
}

use std::path::Path;

use Spatial::Path::{
	Relative::Fn as Relative,
	Relative_Or::Fn as Relative_Or,
	Slash::Fn as Slash,
	Slug::Fn as Slug,
	Strip_Suffix::Fn as Strip_Suffix,
};
