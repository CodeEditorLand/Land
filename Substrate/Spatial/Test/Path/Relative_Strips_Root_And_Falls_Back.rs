//! # Spatial::Test::Path::Relative_Strips_Root_And_Falls_Back: relative strips root and falls back

#[test]
fn Fn() {
	let Root = Path::new("/tmp/root");

	let File = Root.join("a").join("b.rs");

	assert_eq!(Relative(Root, &File).as_deref(), Some("a/b.rs"));

	assert_eq!(Relative(Path::new("/elsewhere"), &File), None);

	assert_eq!(Relative_Or(Root, &File), "a/b.rs");

	assert_eq!(Relative_Or(Path::new("/elsewhere"), &File), "/tmp/root/a/b.rs");
}

use std::path::Path;

use Spatial::Path::{
	Relative::Fn as Relative,
	Relative_Or::Fn as Relative_Or,
	Slash::Fn as Slash,
	Slug::Fn as Slug,
	Strip_Suffix::Fn as Strip_Suffix,
};
