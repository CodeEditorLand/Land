//! # Hosted::Platform::Node::Version_Key: order version directory names newest first
//!
//! ## Contract
//!
//! - `Fn(Name) -> (Option<u64>, String)`: a leading numeric component is
//!   compared as a number so `24` sorts above `9`; names without a numeric
//!   prefix fall back to lexical order.
//!
//! ## Limits
//!
//! - Only the first numeric component is parsed; the full name breaks ties.

/// Orders two version directory names newest first.
///
/// A leading numeric component is compared as a number so `24` sorts above
/// `9`; names without a numeric prefix fall back to lexical order.
pub fn Fn(Name: &str) -> (Option<u64>, String) {
	let Digits = Name
		.trim_start_matches('v')
		.split(|Each: char| !Each.is_ascii_digit())
		.next()
		.unwrap_or("");

	(
		match Digits.is_empty() {
			true => None,

			false => Digits.parse::<u64>().ok(),
		},
		Name.to_string(),
	)
}
