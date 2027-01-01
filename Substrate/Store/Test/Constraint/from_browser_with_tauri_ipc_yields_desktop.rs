//! # LibraryStore::Test::Constraint::from_browser_with_tauri_ipc_yields_desktop: from browser with tauri ipc yields desktop
//!
//! ## Contract
//!
//! - `Fn` pins the `from_browser_with_tauri_ipc_yields_desktop` case as
//!   authored.

#[test]
fn Fn() {

	let Features = vec![
		(String::from("tauri_ipc"), true),

		(String::from("mountain_providers"), false),
	];

	let Row =
		LibraryStore::Contract::Constraint::From::Fn("Browser", &Features)
			.expect("Browser with tauri_ipc maps to a constraint row");

	assert_eq!(Row.ID, "Active");

	assert_eq!(Row.Host, "Desktop");

	assert_eq!(
		Row.Required,

		vec![
			String::from("CommandRelay"),

			String::from("Window"),

			String::from("DocumentService"),
		]
	);

	assert!(Row.Forbidden.is_empty());
}

use crate::Support::Shared::Fixture::Struct as Fixture;
