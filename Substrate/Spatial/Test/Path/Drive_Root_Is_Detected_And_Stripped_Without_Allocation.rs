//! # Spatial::Test::Path::Drive_Root_Is_Detected_And_Stripped_Without_Allocation: drive root is detected and stripped without allocation

#[test]
fn Fn() {
	assert_eq!(Drive_End("/C:/src/a.rs"), Some(3));

	assert_eq!(Drive_End("/C:"), Some(3));

	assert_eq!(Drive_End("C:/src/a.rs"), None);

	assert_eq!(Drive_End("/1:/src"), None);

	assert_eq!(Drive_End("/src/a.rs"), None);

	assert_eq!(Strip_Drive_Root("/C:/src/a.rs"), "C:/src/a.rs");

	assert_eq!(Strip_Drive_Root("/C:"), "C:");

	assert_eq!(Strip_Drive_Root("/tmp/a.rs"), "/tmp/a.rs");

	assert_eq!(Strip_Drive_Root("C:/src/a.rs"), "C:/src/a.rs");
}

use Spatial::Path::{
	Drive_End::Fn as Drive_End,
	Strip_Drive_Root::Fn as Strip_Drive_Root,
};
