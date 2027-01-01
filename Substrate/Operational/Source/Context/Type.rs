//! # Operational::Context::Type: who invoked a reducer
//!
//! ## Contract
//!
//! - `OperationalContextRow` is the canonical `Carrier::Container<ContextKind>`
//!   row: its typed fields `Sender`, `Timestamp`, `Connection`, `Auth`,
//!   `Database` and `Seed` live in `Body`, its identity is `NoticeID` and its
//!   origin is the `Operational::Context` generator.
//! - `New(Body)` builds the canonical context row; `Anonymous::Fn()` builds the
//!   host-invoked row.
//!
//! ## Limits
//!
//! - A descriptive row; `Anonymous` lives in a child module.

pub mod Anonymous;

/// Typed body of one invocation-context Container row.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Body {
	/// The caller identity (`Identity`); empty for host-invoked calls.
	pub Sender: String,

	/// The invocation time (ISO-8601); empty when unknown.
	pub Timestamp: String,

	/// The client connection id; empty for init/scheduled/host calls.
	pub Connection: String,

	/// The auth context description; empty when none.
	pub Auth: String,

	/// The store's own identity; empty when unnamed.
	pub Database: String,

	/// The deterministic RNG seed for this invocation.
	pub Seed: u64,
}

::Carrier::Define_Container_Kind!(ContextKind, "Context", Body);

/// Canonical invocation-context Container row alias.
pub type OperationalContextRow = ::Carrier::Container<ContextKind>;

/// Builds one context row with its stable identity and origin.
pub fn New(Body: Body) -> OperationalContextRow {
	let ID = if Body.Sender.is_empty() && Body.Connection.is_empty() {
		String::from("context/anonymous")
	} else {
		format!("context/{}:{}", Body.Sender, Body.Connection)
	};

	let mut Row = ContextKind::Row_Of(ID, Body);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Operational::Context"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
