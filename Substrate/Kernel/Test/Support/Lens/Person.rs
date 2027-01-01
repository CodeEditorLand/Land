//! # Kernel::Test::Support::Lens::Person: the lens subject
//!
//! ## Contract
//!
//! - `LensPerson`: a person with a `Name` string and an `Age` byte.

/// A person with a name and an age.
pub struct LensPerson {
	pub Name: String,

	pub Age: u8,
}
