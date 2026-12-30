//! # LibraryStore::URIValue_Test::URI_Value_Decodes_File_URLs_To_Native_Paths: file URLs decode to native paths

#[test]
fn uri_value_decodes_file_urls_to_native_paths() {

	assert_eq!(
		Text::Fn("file:///home/user/a%20b"),

		Rooted::Fn("home/user/a b")
	);

	assert_eq!(
		Text::Fn("file:///C:/Users/x/a%20b"),

		Driven::Fn("C:/Users/x/a b")
	);

	assert_eq!(
		Text::Fn("file://localhost/home/user/x"),

		Rooted::Fn("home/user/x")
	);

	assert_eq!(
		Text::Fn("file:///C:/Users/x?q=1#frag"),

		Driven::Fn("C:/Users/x")
	);

	assert_eq!(Text::Fn("/home/user/a%20b"), "/home/user/a%20b");

	assert_eq!(Text::Fn("untitled:foo"), "untitled:foo");

	assert_eq!(Text::Fn("vscode-file://foo/bar"), "vscode-file://foo/bar");

	assert_eq!(
		Decode::Fn(&serde_json::json!({ "uri": "file:///C:/Users/x" })),

		Driven::Fn("C:/Users/x")
	);
}

use super::*;
