//! # Identity::Schema::Value: the schema number
//!
//! ## Contract
//!
//! - `Type::Value(&self) -> u32`: returns the schema number.
//!
//! ## Limits
//!
//! - Reads the stored number only.

impl IdentitySchema {

	/// The number itself.
	pub fn Value(&self) -> u32 { self.0 }
}

use super::IdentitySchema;
