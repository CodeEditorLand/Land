//! # Operational::Context::For_Lifecycle: sender/connection rules per phase
//!
//! ## Contract
//!
//! - `Fn(Which, Owner, Connection) -> Type::Struct` MUST give the
//!   sender/connection rules for `Init`, `Upgrade`, `Connected`,
//!   `Disconnected`, `Scheduled`.
//!
//! ## Limits
//!
//! - An unknown phase yields the anonymous context with only `Database` set.

/// The sender/connection rules per lifecycle phase: `Init`/`Upgrade` run as
/// the owner with no connection; `Connected`/`Disconnected` run as the owner
/// with the given connection id; `Scheduled` runs as the store's own identity
/// with no connection.
pub fn Fn(Which:&str, Owner:&str, Connection:&str) -> super::Type::Struct {

	let mut Out = super::Type::Struct::Anonymous();

	Out.Database = Owner.to_string();

	match Which {
		"Init" | "Upgrade" => {
			Out.Sender = Owner.to_string();
		},

		"Connected" | "Disconnected" => {
			Out.Sender = Owner.to_string();

			Out.Connection = Connection.to_string();
		},

		"Scheduled" => {
			Out.Sender = Owner.to_string();
		},

		_ => {},
	}

	Out
}
