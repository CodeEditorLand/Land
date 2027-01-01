//! # Identity::Error: the four ways a capture can fail
//!
//! ## Contract
//!
//! - `IdentityErrorEnum`: the context's failure type with four variants: `Git`,
//!   `IO`, `Command` and `Refused`, each carrying one reason string.
//! - `Result::ErrorResultType<T>`: the context's result alias, `Result<T,
//!   Enum>`.
//! - `MUST` flatten every failure to a message `String` (mechanism: variant
//!   payloads are `String`, not foreign error types).
//! - Refuses a fifth variant and a wrapped foreign error (mechanism: closed
//!   enum; no source type).
//!
//! ## Limits
//!
//! - Does not wrap `git2` or `std` errors or expose a cause chain.
//! - Does not implement `Display` or `std::error::Error`; callers print the
//!   stored message.
//!
//! Because: this context is compiled into both the library and the build
//! script (`Configuration/Build.rs`) by `#[path]`, and the build script has
//! no `crate::Runtime`.
//!
//! Cohesive mechanism: `IdentityErrorEnum` and `Result::ErrorResultType` are
//! the one failure type and its result alias.

/// A capture failure, with the reason the caller reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityErrorEnum {
	/// A repository could not be opened, read or resolved.
	Git(String),

	/// A file could not be read, written or found.
	IO(String),

	/// A program the capture depends on could not be run.
	Command(String),

	/// The capture will not state a fact it cannot establish.
	Refused(String),
}

pub mod Result {
	//! # Identity::Error::Result: the type every capture returns
	//!
	//! ## Contract
	//!
	//! - `Type<T>`: `std::result::Result<T,
	//!   Identity::Error::IdentityErrorEnum>`.
	//! - `MUST` name the one result type every capture returns (mechanism: `pub
	//!   type Type<T>`).
	//! - Refuses a boxed error and a second alias (mechanism: the alias fixes
	//!   the error to `IdentityErrorEnum`).
	//!
	//! ## Limits
	//!
	//! - Does not box or erase the error type; the reason is the
	//!   `IdentityErrorEnum` message.
	//! - Does not catch a panic; callers return `Err` instead of panicking.
	//!
	//! Because: every signature in this context says whether a capture
	//! established a fact or why it could not, and one alias keeps a second
	//! failure shape from describing the same failure.

	/// A capture result: the value, or the reason there is none.
	pub type ErrorResultType<T> =
		std::result::Result<T, super::IdentityErrorEnum>;
}
