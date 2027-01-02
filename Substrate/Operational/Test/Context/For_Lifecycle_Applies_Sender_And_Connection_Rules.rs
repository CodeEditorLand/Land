//! # Operational::Test::Context::For_Lifecycle_Applies_Sender_And_Connection_Rules: `For_Lifecycle::Fn` MUST apply the sender/connection rules for `Init`, `Upgrade`, `Connected`, `Disconnected`, `Scheduled` and the unknown fallback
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

		assert_eq!(Out.Body.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Body.Database, "store-owner");

		assert!(Out.Body.Connection.is_empty(), "{Phase} has no connection");
	}

	for Phase in ["Connected", "Disconnected"] {
		let Out = For_Lifecycle(Phase, "store-owner", "conn-9");

		assert_eq!(Out.Body.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Body.Database, "store-owner");

		assert_eq!(
			Out.Body.Connection, "conn-9",
			"{Phase} keeps the connection"
		);
	}

	let Scheduled = For_Lifecycle("Scheduled", "store-owner", "conn-9");

	assert_eq!(Scheduled.Body.Sender, "store-owner");

	assert_eq!(Scheduled.Body.Database, "store-owner");

	assert!(Scheduled.Body.Connection.is_empty());

	let Unknown = For_Lifecycle("Unknown", "store-owner", "conn-9");

	assert_eq!(Unknown.Body.Database, "store-owner");

	assert!(Unknown.Body.Sender.is_empty());

	assert!(Unknown.Body.Connection.is_empty());
}

use Operational::Context::For_Lifecycle::Fn as For_Lifecycle;
