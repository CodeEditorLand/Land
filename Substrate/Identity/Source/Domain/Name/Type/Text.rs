//! # Identity::Domain::Name::Type::Text: the domain string
//!
//! ## Contract
//!
//! - `Type::Text(&self) -> &str`: the domain string itself.
//!
//! ## Limits
//!
//! - Reads the stored namespace; does not parse it.

impl DomainNameType {

	/// The domain string itself.
	pub fn Text(&self) -> &str { &self.0 }
}

use super::DomainNameType;
