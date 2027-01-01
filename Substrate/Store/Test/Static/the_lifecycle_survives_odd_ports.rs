//! # LibraryStore::Test::Static::the_lifecycle_survives_odd_ports: the lifecycle survives odd ports
//!
//! ## Contract
//!
//! - `Fn` pins the `the_lifecycle_survives_odd_ports` case as authored.

#[test]
fn Fn() {
	for Hooks in [
		vec![],
		vec![String::from("begin")],
		vec![String::from("begin"), String::from("retire")],
		vec![String::from("a"), String::from("a")],
	] {
		let Port = LibraryStore::Workflow::Port::Type {
			Contract: String::from("c"),

			Hooks,

			ID: String::from("P"),

			Lifecycle: String::from("P"),
		};

		let _ = LibraryStore::Workflow::Port::Lifecycle::Fn(&Port);
	}

	assert!(
		LibraryStore::Workflow::Port::Lifecycle::Fn(
			&LibraryStore::Workflow::Port::Type {
				Contract: String::from("c"),

				Hooks: Vec::new(),

				ID: String::from("P"),

				Lifecycle: String::from("P"),
			}
		)
		.is_empty(),
		"no hooks, no machine"
	);

	assert!(
		LibraryStore::Workflow::Port::Validate(
			std::path::Path::new("."),
			&LibraryStore::Workflow::Port::Type {
				Contract: String::from("c"),

				Hooks: vec![String::from("begin"), String::from("begin")],

				ID: String::from("D"),

				Lifecycle: String::from("D"),
			}
		)
		.is_err(),
		"duplicate hooks are refused at write"
	);

	assert!(
		LibraryStore::Workflow::Port::Validate(
			std::path::Path::new("."),
			&LibraryStore::Workflow::Port::Type {
				Contract: String::from("c"),

				Hooks: vec![String::from("")],

				ID: String::from("B"),

				Lifecycle: String::from("B"),
			}
		)
		.is_err(),
		"empty hooks are refused at write"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
