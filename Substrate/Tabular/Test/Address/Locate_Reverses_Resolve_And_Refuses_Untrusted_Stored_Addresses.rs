//! # Tabular::Test::Address::Locate_Reverses_Resolve_And_Refuses_Untrusted_Stored_Addresses: locate reverses resolve and refuses untrusted stored addresses

#[test]
fn Fn() {
	let Root = Scratch("locate");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert_eq!(
		Address::Locate::Fn(&Store, "Substrate/Store/Nested/Row.rs").unwrap(),
		Root.join("Substrate").join("Store").join("Nested").join("Row.rs")
	);

	assert!(Address::Locate::Fn(&Store, "").is_err());

	assert!(Address::Locate::Fn(&Store, "/absolute/row.rs").is_err());

	assert!(Address::Locate::Fn(&Store, "Substrate/../outside.rs").is_err());

	assert!(Address::Locate::Fn(&Store, ".").is_err());

	assert!(Address::Locate::Fn(&Store, "./").is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use Tabular::Storage::Address;

use crate::Support::Scratch::Fn as Scratch;
