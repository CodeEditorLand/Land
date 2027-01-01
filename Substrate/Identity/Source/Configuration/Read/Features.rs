//! # Identity::Configuration::Read::Features: enabled target features
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Vec<String>`: the enabled target features, sorted and
//!   deduplicated.
//!
//! ## Limits
//!
//! - Splits on `,`; drops empty entries.

/// The enabled target features, sorted and deduplicated.
pub(super) fn Fn(Value: &str) -> Vec<String> {
	let mut Out: Vec<String> = Value
		.split(',')
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}
