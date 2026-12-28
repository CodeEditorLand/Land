//! # LibraryStore::Test::Constraint::from_mountain_yields_desktop_and_three_required: from mountain yields desktop and three required
//!
//! ## Contract
//!
//! - `Fn` pins the `from_mountain_yields_desktop_and_three_required` case as
//!   authored.

#[test]
fn Fn() {

	let Features = vec![(String::from("tauri_ipc"), true)];

	let Row =
		LibraryStore::Contract::Constraint::From::Fn("Mountain", &Features)
			.expect("Mountain maps to a constraint row");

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
