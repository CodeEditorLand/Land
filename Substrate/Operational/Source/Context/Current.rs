//! # Operational::Context::Current: the current invocation context
//!
//! ## Contract
//!
//! - `Fn() -> Type::OperationalContextRow` MUST return the current invocation context, or
//!   `Anonymous` outside any `With`.
//!
//! ## Limits
//!
//! - Reads the thread-local context only.

/// The current invocation context, or `Anonymous` outside any `With`.
pub fn Fn() -> super::Type::OperationalContextRow {

	super::Support::Local::Active
		.with(|Cell| Cell.borrow().clone())
		.unwrap_or_else(super::Type::Anonymous::Fn)
}
