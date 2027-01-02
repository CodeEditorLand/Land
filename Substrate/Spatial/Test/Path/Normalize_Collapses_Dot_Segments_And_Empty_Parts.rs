//! # Spatial::Test::Path::Normalize_Collapses_Dot_Segments_And_Empty_Parts: normalize collapses dot segments and empty parts

#[test]
fn Fn() {
	assert_eq!(Normalize("a/b/../c"), "a/c");

	assert_eq!(Normalize("./a//b/./"), "a/b");

	assert_eq!(Normalize("/a/b"), "a/b");

	assert_eq!(Normalize("a/b/.."), "a");

	assert_eq!(Normalize(""), "");

	assert_eq!(Normalize("."), "");

	assert_eq!(Normalize("../a"), "a");

	assert_eq!(Normalize("a/../../b"), "b");

	assert_eq!(Normalize("a\\b"), "a\\b");
}

use Spatial::Path::Normalize::Fn as Normalize;
