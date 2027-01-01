//! # Identity::Configuration::Read::Optional: one optional variable
//!
//! ## Contract
//!
//! - `Fn(<Stated>, <Name>) -> Option<String>`: one optional variable, or none
//!   when the inventory omits or does not state it.
//!
//! ## Limits
//!
//! - Private to `Configuration::Read`.

/// One optional variable, or none when the inventory omits or does not state
/// it.
pub(super) fn Fn(
	Stated: &[(String, Option<String>)],

	Name: &str,
) -> Option<String> {
	Stated.iter().find(|Each| Each.0 == Name).and_then(|Each| Each.1.clone())
}
