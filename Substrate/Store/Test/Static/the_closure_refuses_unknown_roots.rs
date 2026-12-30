//! # LibraryStore::Test::Static::the_closure_refuses_unknown_roots: the closure refuses unknown roots
//!
//! ## Contract
//!
//! - `Fn` pins the `the_closure_refuses_unknown_roots` case as authored.

#[test]
fn Fn() {

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Compositions = LibraryStore::Contract::Composition::Defaults();

	let Headless = Compositions
		.iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless");

	let Desktop = Compositions
		.iter()
		.find(|Each| Each.ID == "Desktop+Sky")
		.expect("Desktop+Sky");

	let Doc = Capabilities
		.iter()
		.find(|Each| Each.ID == "DocumentService")
		.expect("DocumentService");

	assert!(
		LibraryStore::Contract::Composition::Provides_Capability::Fn(
			Headless, Doc
		),

		"the files root provides DocumentService"
	);

	let Unknown = LibraryStore::Contract::Composition::Type {
		Capabilities:Vec::new(),

		ID:String::from("Unknown"),

		Roots:vec![String::from("nope")],
	};

	assert!(
		!LibraryStore::Contract::Composition::Provides_Capability::Fn(
			&Unknown, Doc
		),

		"an unknown root provides nothing"
	);

	assert!(!LibraryStore::Contract::Composition::Provides_With::Fn(
		&Capabilities,

		&Unknown,

		"DocumentService"
	));

	assert!(LibraryStore::Contract::Composition::Provides_With::Fn(
		&Capabilities,

		&Desktop,

		"DocumentService"
	));

	assert!(
		!LibraryStore::Contract::Composition::Provides_Capability::Fn(
			&Unknown,

			&LibraryStore::Contract::Capability::Type {
				Compiled:false,

				Feature:String::from("treeless"),

				ID:String::from("Treeless"),

				Provided_By:String::from("Store"),

				Tokens:Vec::new(),

				Tree:String::new(),
			}
		),

		"a capability without a tree is not provided by roots"
	);

	assert!(
		LibraryStore::Contract::Composition::Provides::Fn(&Unknown, ""),

		"an empty capability id is always provided"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
