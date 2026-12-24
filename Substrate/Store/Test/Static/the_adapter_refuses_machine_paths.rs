//! # LibraryStore::Test::Static::the_adapter_refuses_machine_paths: the adapter refuses machine paths
//!
//! ## Contract
//!
//! - `Fn` pins the `the_adapter_refuses_machine_paths` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;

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
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &Good)
			.is_ok(),
		"a relative element root is valid"
	);

	let Machine = LibraryStore::Knowledge::Adapter::Type {
		Root:String::from("/Users/x/Land"),
		..Good.clone()
	};

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &Machine)
			.is_err(),
		"an absolute root is refused"
	);

	let Home = LibraryStore::Knowledge::Adapter::Type {
		Root:String::from("~/Land"),
		..Good.clone()
	};

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &Home)
			.is_err(),
		"a home root is refused"
	);

	let Windows = LibraryStore::Knowledge::Adapter::Type {
		Root:String::from("C:\\Users\\x\\Land"),
		..Good.clone()
	};

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &Windows)
			.is_err(),
		"a Windows absolute root is refused"
	);

	let Drive = LibraryStore::Knowledge::Adapter::Type {
		Root:String::from("C:/Land"),
		..Good.clone()
	};

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &Drive)
			.is_err(),
		"a drive-letter root is refused"
	);

	let No_Phases =
		LibraryStore::Knowledge::Adapter::Type { Phases:Vec::new(), ..Good.clone() };

	assert!(
		LibraryStore::Knowledge::Adapter::Validate(std::path::Path::new("."), &No_Phases)
			.is_err(),
		"an adapter without phases is refused"
	);
}
