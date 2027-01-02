//! # TestSupport::Scratch::Target: unique scratch directory guard with a Target directory
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Label>) -> Guard`: creates a unique scratch directory guard
//!   through `Scratch::Unique::Fn` and creates `<Root>/Target` before returning
//!   it.
//!
//! ## Limits
//!
//! - Suffix is process-local; the guard removes the whole root on drop.

/// Create a unique scratch directory guard with a `Target` directory inside it.
pub fn Fn(Prefix: &str, Label: &str) -> Temp::Guard {
	let Guard = Unique::Fn(Prefix, Label);

	std::fs::create_dir_all(Guard.Root.join("Target"))
		.expect("create target directory");

	Guard
}

use super::{Temp, Unique};
