//! # Operational::Context::For_Lifecycle: sender/connection rules per phase
//!
//! ## Contract
//!
//! - `Fn(Which, Owner, Connection) -> Type::OperationalContextRow` MUST give
//!   the sender/connection rules for `Init`, `Upgrade`, `Connected`,
//!   `Disconnected`, `Scheduled`.
//!
//! ## Limits
//!
//! - An unknown phase yields the anonymous context with only `Database` set.

/// The sender/connection rules per lifecycle phase: `Init`/`Upgrade` run as
/// the owner with no connection; `Connected`/`Disconnected` run as the owner
/// with the given connection id; `Scheduled` runs as the store's own identity
/// with no connection.
pub fn Fn(
	Which: &str,

	Owner: &str,

	Connection: &str,
) -> super::Type::OperationalContextRow {
	let mut Out = super::Type::Anonymous::Fn();

	Out.Body.Database = Owner.to_string();

	match Which {
		"Init" | "Upgrade" => {
			Out.Body.Sender = Owner.to_string();
		},

		"Connected" | "Disconnected" => {
			Out.Body.Sender = Owner.to_string();

			Out.Body.Connection = Connection.to_string();
		},

		"Scheduled" => {
			Out.Body.Sender = Owner.to_string();
		},

		_ => {},
	}

	Out
}
