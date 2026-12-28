//! # Hosted::Test::Behavior::URL::From_Path_And_Scheme_Follow_File_URL_Rules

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
