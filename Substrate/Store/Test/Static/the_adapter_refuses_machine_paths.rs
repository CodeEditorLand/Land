//! # LibraryStore::Test::Static::the_adapter_refuses_machine_paths: the adapter refuses machine paths
//!
//! ## Contract
//!
//! - `Fn` pins the `the_adapter_refuses_machine_paths` case as authored.

#[test]
fn Fn() {

	let Good = LibraryStore::Knowledge::Adapter::Type {
		Apply:String::from("apply"),

		Derive:String::from("derive"),

		Element:String::from("Maintain"),

		Gate:String::from("gate"),

		ID:String::from("Maintain"),

		Metric:String::from("metric"),

		Phases:vec![String::from("derive"), String::from("gate")],

		Root:String::from("Element/Maintain"),
	};

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&Good
		)
		.is_ok(),

		"a relative element root is valid"
	);

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&LibraryStore::Knowledge::Adapter::Type {
				Root:String::from("/Users/x/Land"),
				..Good.clone()
			}
		)
		.is_err(),

		"an absolute root is refused"
	);

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&LibraryStore::Knowledge::Adapter::Type {
				Root:String::from("~/Land"),
				..Good.clone()
			}
		)
		.is_err(),

		"a home root is refused"
	);

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&LibraryStore::Knowledge::Adapter::Type {
				Root:String::from("C:\\Users\\x\\Land"),
				..Good.clone()
			}
		)
		.is_err(),

		"a Windows absolute root is refused"
	);

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&LibraryStore::Knowledge::Adapter::Type {
				Root:String::from("C:/Land"),
				..Good.clone()
			}
		)
		.is_err(),

		"a drive-letter root is refused"
	);

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(
			std::path::Path::new("."),

			&LibraryStore::Knowledge::Adapter::Type {
				Phases:Vec::new(),
				..Good.clone()
			}
		)
		.is_err(),

		"an adapter without phases is refused"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
