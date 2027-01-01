//! # Kernel::Identity::Unique: single matching item
//!
//! ## Contract
//!
//! - `Fn(<Items>, <ID>, <Subject>, <Noun>) -> Result<Option<&T>, String>`: the
//!   single item whose id matches, `None` when empty, or a refusal naming the
//!   subject, noun and matching ids when more than one matches.
//!
//! ## Limits
//!
//! - Uses the caller's `ID` projection; no hashing.

/// The single item whose id matches, `None` when empty, or a refusal naming
/// the subject, noun and matching ids when more than one matches.
pub fn Fn<'a, T>(
	Items: &'a [T],

	ID: impl Fn(&T) -> &str,

	Subject: &str,

	Noun: &str,
) -> Result<Option<&'a T>, String> {
	match Items {
		[] => Ok(None),

		[One] => Ok(Some(One)),

		Many => {
			let IDs: Vec<&str> = Many.iter().map(|Each| ID(Each)).collect();

			Err(format!(
				"{Subject} has {} {Noun}: {}",
				Many.len(),
				IDs.join(", ")
			))
		},
	}
}
