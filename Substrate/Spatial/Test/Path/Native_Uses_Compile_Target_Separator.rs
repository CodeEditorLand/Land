//! # Spatial::Test::Path::Native_Uses_Compile_Target_Separator: native uses compile target separator

#[test]
fn Fn() {
	#[cfg(windows)]
	{
		assert_eq!(Native("a/b/c.rs"), "a\\b\\c.rs");

		assert_eq!(Native("a\\b\\c.rs"), "a\\b\\c.rs");

		assert!(matches!(Native("a\\b"), std::borrow::Cow::Borrowed(_)));
	}

	#[cfg(not(windows))]
	{
		assert_eq!(Native("a/b/c.rs"), "a/b/c.rs");

		assert!(matches!(Native("a/b"), std::borrow::Cow::Borrowed(_)));
	}
}

use Spatial::Path::Native::Fn as Native;
