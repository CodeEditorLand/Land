//! # Spatial::Test::Path::Slash_Normalises_Separators

use std::path::Path;
use Spatial::Path::{
	Relative::Fn as Relative,
	Relative_Or::Fn as Relative_Or,
	Slash::Fn as Slash,
	Slug::Fn as Slug,
	Strip_Suffix::Fn as Strip_Suffix,
};

#[test]
fn Fn() {
	assert_eq!(Slash("a\\b\\c.rs"), "a/b/c.rs");

	assert_eq!(Slash("a/b/c.rs"), "a/b/c.rs");
}
