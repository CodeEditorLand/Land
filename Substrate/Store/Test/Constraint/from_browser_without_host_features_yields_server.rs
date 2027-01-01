//! # LibraryStore::Test::Constraint::from_browser_without_host_features_yields_server: from browser without host features yields server
//!
//! ## Contract
//!
//! - `Fn` pins the `from_browser_without_host_features_yields_server` case as
//!   authored.

#[test]
fn Fn() {

	let Features = vec![
		(String::from("tauri_ipc"), false),

		(String::from("mountain_providers"), false),
	];

	let Row =
		LibraryStore::Contract::Constraint::From::Fn("Browser", &Features)
			.expect("Browser without host features maps to a constraint row");

	assert_eq!(Row.ID, "Active");

	assert_eq!(Row.Host, "Server");

	assert_eq!(Row.Required, vec![String::from("DocumentService")]);

	assert_eq!(Row.Forbidden, vec![String::from("Window")]);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
