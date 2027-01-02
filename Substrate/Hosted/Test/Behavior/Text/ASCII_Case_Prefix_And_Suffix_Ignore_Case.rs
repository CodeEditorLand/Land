//! # Hosted::Test::Behavior::Text::ASCII_Case_Prefix_And_Suffix_Ignore_Case: ASCII case prefix and suffix ignore case

#[test]
fn Fn() {
	assert!(!Ends("editor.land", ".EDITOR.LAND"));

	assert!(Ends("www.editor.land", ".EDITOR.LAND"));

	assert!(Ends("ext.VSIX", ".vsix"));

	assert!(!Ends("noteditor.land", ".editor.land"));

	assert!(!Ends("a", ".rs"));

	assert!(Starts("FILE:///x", "file://"));

	assert!(Starts("HTTPS://x", "https://"));

	assert!(!Starts("xfile://", "file://"));

	assert!(Ends("abc", ""));

	assert!(Starts("abc", ""));
}

use Hosted::Text::{
	Ends_Ignore_ASCII_Case::Fn as Ends,
	Starts_Ignore_ASCII_Case::Fn as Starts,
};
