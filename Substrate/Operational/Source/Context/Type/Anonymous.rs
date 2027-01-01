//! # Operational::Context::Type::Anonymous: the host-invoked context
//!
//! ## Contract
//!
//! - `Fn() -> Struct` MUST return the host-invoked context row: no sender, no
//!   connection, no auth, zero seed.
//!
//! ## Limits
//!
//! - Empty strings and zero seed only.

/// The host-invoked context row: no sender, no connection, no auth.
pub fn Fn() -> super::OperationalContextRow {
	super::New(super::Body::default())
}
