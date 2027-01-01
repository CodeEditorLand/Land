//! # Identity::Schema::ImplDisplay: display a schema
//!
//! ## Contract
//!
//! - `impl Display for Schema::IdentitySchema`: writes the schema number.
//!
//! ## Limits
//!
//! - No prefix or formatting.

impl std::fmt::Display for super::IdentitySchema {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}", self.0)
	}
}
