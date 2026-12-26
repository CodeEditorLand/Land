//! # Operational::Context::Type::Anonymous: the host-invoked context
//!
//! ## Contract
//!
//! - `Anonymous() -> Struct` MUST return the host-invoked context: no sender,
//!   no connection, no auth, zero seed.
//!
//! ## Limits
//!
//! - Empty strings and zero seed only.

impl super::Struct {

	/// The host-invoked context: no sender, no connection, no auth.
	pub fn Anonymous() -> Self {
		Self {
			Auth:String::new(),

			Connection:String::new(),

			Database:String::new(),

			Seed:0,

			Sender:String::new(),

			Timestamp:String::new(),
		}
	}
}
