//! # LibraryStore::Test::Context::lifecycle_phases_have_sender_and_connection_rules: lifecycle phases have sender and connection rules
//!
//! ## Contract
//!
//! - `Fn` pins the `lifecycle_phases_have_sender_and_connection_rules` case as
//!   authored.

#[test]
fn Fn() {

	let Init = Context::For_Lifecycle::Fn("Init", "store-owner", "conn-1");

	assert_eq!(Init.Body.Sender, "store-owner");

	assert!(Init.Body.Connection.is_empty());

	assert_eq!(Init.Body.Database, "store-owner");

	let Connected =
		Context::For_Lifecycle::Fn("Connected", "store-owner", "conn-9");

	assert_eq!(Connected.Body.Sender, "store-owner");

	assert_eq!(Connected.Body.Connection, "conn-9");

	let Scheduled =
		Context::For_Lifecycle::Fn("Scheduled", "store-owner", "conn-9");

	assert_eq!(Scheduled.Body.Sender, "store-owner");

	assert!(Scheduled.Body.Connection.is_empty());
}

use std::path::PathBuf;

use Operational::Context;

use LibraryStore::Flow::Reducer;

use crate::Support::Shared::Scratch::Fn as Scratch;
