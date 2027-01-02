//! # Spatial::Test::Path::Module_Normalises_Slashes_And_Leading_Dot: module normalises slashes and leading dot

#[test]
fn Fn() {
	assert_eq!(Module("a\\b\\c.rs"), "a/b/c.rs");

	assert_eq!(Module("./a/b.rs"), "a/b.rs");

	assert_eq!(Module(".\\a\\b.rs"), "a/b.rs");

	assert_eq!(Module("././a.rs"), "a.rs");
}

use Spatial::Path::Module::Fn as Module;
