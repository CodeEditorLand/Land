//! # Reactor::Schema::Param: one declared parameter of a signature
//!
//! ## Contract
//!
//! - `name` MUST be the parameter name text verbatim (destructuring patterns
//!   are kept as written).
//! - `ty` MUST be the declared type text verbatim, trimmed; empty when the
//!   source declares no type.
//! - `optional` MUST be true when the parameter is marked with `?`.
//! - `rest` MUST be true when the parameter is variadic (`...name`).
//!
//! ## Limits
//!
//! - Textual only: default values and decorators are not interpreted.

/// One declared parameter of a signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
	/// Parameter name verbatim.
	pub name: String,

	/// Declared type text verbatim, trimmed.
	pub ty: String,

	/// Whether the parameter is marked optional with `?`.
	pub optional: bool,

	/// Whether the parameter is variadic (`...name`).
	pub rest: bool,
}
