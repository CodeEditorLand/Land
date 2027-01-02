//! # LibraryStore::Flow::Connection::Defaults_Decl: the declared reducer-to-reducer edges of the freezer pipeline

/// The declared reducer-to-reducer edges of the freezer pipeline.
///
/// `Freeze::Run` composes the three stages in one transaction: derive the
/// variant's constants, seal the lock, verify the seal. The edges are data so
/// the pipeline is inspectable, replayable and gated by
/// `Every_Connection_Names_A_Reducer` and `Connection_Acyclic`.
pub(super) fn Fn() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Freeze::Run/Freeze::Derive"),

			From: String::from("Freeze::Run"),

			To: String::from("Freeze::Derive"),

			Kind: String::from("Compose"),

			Order: 1,
		},
		Type {
			ID: String::from("Freeze::Run/Lock::Write"),

			From: String::from("Freeze::Run"),

			To: String::from("Lock::Write"),

			Kind: String::from("Compose"),

			Order: 2,
		},
		Type {
			ID: String::from("Freeze::Run/Lock::Verify"),

			From: String::from("Freeze::Run"),

			To: String::from("Lock::Verify"),

			Kind: String::from("Compose"),

			Order: 3,
		},
	]
}

use super::*;
