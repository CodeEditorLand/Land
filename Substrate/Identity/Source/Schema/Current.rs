//! # Identity::Schema::Current: the schema a new capture writes
//!
//! ## Contract
//!
//! - `Type::Current`: schema 2, the version a new capture writes.
//!
//! ## Limits
//!
//! - Fixed at 2.

impl IdentitySchema {
	/// The schema a new capture writes.
	pub const Current: IdentitySchema = IdentitySchema(2);
}

use super::IdentitySchema;
