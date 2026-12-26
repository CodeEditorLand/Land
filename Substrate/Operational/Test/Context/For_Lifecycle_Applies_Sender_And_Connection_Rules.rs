//! # Operational::Test::Context::For_Lifecycle_Applies_Sender_And_Connection_Rules
//!
//! ## Contract
//!
//! - `For_Lifecycle::Fn` MUST apply the sender/connection rules for `Init`,
//!   `Upgrade`, `Connected`, `Disconnected`, `Scheduled` and the unknown
//!   fallback.
//!
//! ## Limits
//!
//! - The listed phases only.

#[test]
fn Fn() {

	for Phase in ["Init", "Upgrade"] {
		let Out = For_Lifecycle(Phase, "store-owner", "conn-1");

		assert_eq!(Out.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Database, "store-owner");

		assert!(Out.Connection.is_empty(), "{Phase} has no connection");
	}

	for Phase in ["Connected", "Disconnected"] {
		let Out = For_Lifecycle(Phase, "store-owner", "conn-9");

		assert_eq!(Out.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Database, "store-owner");

		assert_eq!(Out.Connection, "conn-9", "{Phase} keeps the connection");
	}

	let Scheduled = For_Lifecycle("Scheduled", "store-owner", "conn-9");

	assert_eq!(Scheduled.Sender, "store-owner");

	assert_eq!(Scheduled.Database, "store-owner");

	assert!(Scheduled.Connection.is_empty());

	let Unknown = For_Lifecycle("Unknown", "store-owner", "conn-9");

	assert_eq!(Unknown.Database, "store-owner");

	assert!(Unknown.Sender.is_empty());

	assert!(Unknown.Connection.is_empty());
}

use Operational::Context::For_Lifecycle::Fn as For_Lifecycle;
