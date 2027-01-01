//! # LibraryStore::Test::Join::Service_Boundaries_Join_Only_When_The_Service_Exists: Service Boundaries Join Only When The Service Exists
//!
//! ## Contract
//!
//! - `Fn` pins the `Service_Boundaries_Join_Only_When_The_Service_Exists` case
//!   as authored.

#[test]
fn Fn() {
	let Boundary = LibraryStore::Interface::Boundary::Type {
		Channels: vec![String::from("statusbar:set")],

		Holes: 0,

		Proxies: Vec::new(),

		Schemas: Vec::new(),

		Service: String::from("Svc/Statusbar"),
	};

	assert!(
		LibraryStore::Inventory::Join::Service_Boundaries::Fn(
			&[Boundary.clone()],
			&[]
		)
		.is_empty()
	);

	let Service = Service::Type {
		Dependents: 0,

		Derivation: String::from("oxc:service"),

		ID: String::from("Svc/Statusbar"),

		Line: Some(9),

		Module: String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Resolution: Service::Resolution {
			Evidence: String::from("registerSingleton(...)"),

			Key: String::from("ID"),

			Mechanism: String::from("registerSingleton"),

			Module: String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side: String::from("browser"),

		SourceSHA256: None,

		Symbol: String::from("StatusbarService"),

		Type: String::new(),
	};

	let Rows = LibraryStore::Inventory::Join::Service_Boundaries::Fn(
		&[Boundary],
		&[Service],
	);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].ID, "Boundary/boundary/Svc/Statusbar");

	assert_eq!(Rows[0].Signature, "statusbar:set");

	assert_eq!(Rows[0].Owner, "StatusbarService");
}

use std::path::Path;

use LibraryStore::Contract::{Command, Proxy, Route, Schema, Service};
