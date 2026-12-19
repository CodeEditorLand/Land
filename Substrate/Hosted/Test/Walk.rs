//! # Hosted::Test::Walk: directory listing and recursive walking

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Walk;

#[test]
fn Walk_Lists_Files_Entries_And_Directories() {
	let Root =
		std::env::temp_dir().join(format!("HostedWalk-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("A")).unwrap();

	std::fs::create_dir_all(Root.join("B")).unwrap();

	std::fs::write(Root.join("A").join("One.rs"), "fn A() {}\n").unwrap();

	std::fs::write(Root.join("A").join("Two.txt"), "text").unwrap();

	std::fs::write(Root.join("B").join("Three.rs"), "fn B() {}\n").unwrap();

	let Rust = Walk::Files(&Root, Some("rs"));

	assert_eq!(Rust.len(), 2);

	assert!(Rust.iter().all(|Item| {
		Item.extension().and_then(|Each| Each.to_str()) == Some("rs")
	}));

	assert_eq!(Rust, Walk::Files(&Root, Some("rs")));

	let All = Walk::Files(&Root, None);

	assert_eq!(All.len(), 3);

	assert_eq!(Walk::Entries(&Root).len(), 2);

	assert_eq!(Walk::Directories(&Root), 2);

	assert!(Walk::Entries(&Root.join("missing")).is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}
