//! # Spatial::Test::Path::Slug_Replaces_Listed_Characters: slug replaces listed characters

#[test]
fn Fn() {
	assert_eq!(
		Slug("Node/fs.read$Sync", &['/', '.', '$']),
		"Node_fs_read_Sync"
	);

	assert_eq!(Slug("receipt:r3/a.b", &['/', ':', '.']), "receipt_r3_a_b");
}

use std::path::Path;

use Spatial::Path::{
	Relative::Fn as Relative,
	Relative_Or::Fn as Relative_Or,
	Slash::Fn as Slash,
	Slug::Fn as Slug,
	Strip_Suffix::Fn as Strip_Suffix,
};
