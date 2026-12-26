//! # Operational::Context::Type: who invoked a reducer
//!
//! ## Contract
//!
//! - `Struct` MUST describe the caller, time, connection, auth, store identity
//!   and RNG seed.
//!
//! ## Limits
//!
//! - A descriptive value; `Anonymous` lives in a child module.

pub mod Anonymous;

/// Who invoked a reducer, when, over which connection, under which auth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// The caller identity (`Identity`); empty for host-invoked calls.
	pub Sender:String,

	/// The invocation time (ISO-8601); empty when unknown.
	pub Timestamp:String,

	/// The client connection id; empty for init/scheduled/host calls.
	pub Connection:String,

	/// The auth context description; empty when none.
	pub Auth:String,

	/// The store's own identity; empty when unnamed.
	pub Database:String,

	/// The deterministic RNG seed for this invocation.
	pub Seed:u64,
}
