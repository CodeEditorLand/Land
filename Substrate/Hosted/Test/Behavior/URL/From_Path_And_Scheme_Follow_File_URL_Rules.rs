//! # Hosted::Test::Behavior::URL::From_Path_And_Scheme_Follow_File_URL_Rules: file-URL conversion rules
//!
//! ## Contract
//!
//! - `URL::From_Path::Fn` MUST render a canonical `file:///` URL with
//!   percent-encoded spaces and `URL::Try_From_Path::Fn` MUST refuse a relative
//!   path.
//! - `URL::Is_File::Fn` MUST accept an upper-case `FILE:` URL only when it
//!   converts to a native path: `FILE:///tmp/a%20b` on non-Windows targets and
//!   `FILE:///C:/tmp/a%20b` on Windows targets, while a `file:` URL without a
//!   drive letter or host is rejected on Windows.
//! - `URL::Scheme::Fn` MUST fold ASCII case and refuse a Windows drive prefix.

/// File-URL conversion follows platform path rules and scheme extraction folds
/// ASCII case.
#[test]
fn Fn() {

	#[cfg(windows)]
	let Native = std::path::Path::new(r"C:\Users\demo\a b.txt");

	#[cfg(not(windows))]
	let Native = std::path::Path::new("/home/demo/a b.txt");

	let URL = From_Path(Native);

	assert!(URL.starts_with("file:///"), "{URL}");

	assert!(URL.ends_with("/a%20b.txt"), "{URL}");

	assert_eq!(Try_From_Path(std::path::Path::new("relative/a.txt")), None);

	#[cfg(windows)]
	{
		assert!(Is_File("FILE:///C:/tmp/a%20b"));

		assert!(!Is_File("FILE:///tmp/a%20b"));
	}

	#[cfg(not(windows))]
	assert!(Is_File("FILE:///tmp/a%20b"));

	assert!(!Is_File("untitled:Untitled-1"));

	assert!(!Is_File("/tmp/a"));

	assert_eq!(Scheme("FILE:///tmp/a"), Some("file".to_string()));

	assert_eq!(Scheme("  untitled:Untitled-1"), Some("untitled".to_string()));

	assert_eq!(Scheme(r"C:\Users\demo"), None);

	assert_eq!(Scheme("/tmp/a:b"), None);

	assert_eq!(Scheme("file"), None);
}

use Hosted::URL::{
	From_Path::Fn as From_Path,
	Is_File::Fn as Is_File,
	Scheme::Fn as Scheme,
	Try_From_Path::Fn as Try_From_Path,
};
