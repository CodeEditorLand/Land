//! # Kernel::Identity::OneOf: require a value from an allowed set
//!
//! ## Contract
//!
//! - `Fn(<Subject>, <ID>, <Field>, <Value>, <Allowed>)`: MUST refuse ``
//!   `<Subject>` `<ID>` has unknown `<Field>` `<Value>` `` when `<Value>` is
//!   not in `<Allowed>`.
//!
//! ## Limits
//!
//! - Exact string membership; no normalisation.

/// Require a value to be one of the allowed names:
/// `` `<Subject>` `<ID>` has unknown `<Field>` `<Value>` ``.
pub fn Fn(
	Subject: &str,

	ID: &str,

	Field: &str,

	Value: &str,

	Allowed: &[&str],
) -> Result<(), String> {
	if Allowed.contains(&Value) {
		return Ok(());
	}

	Err(format!("{Subject} `{ID}` has unknown {Field} `{Value}`"))
}
