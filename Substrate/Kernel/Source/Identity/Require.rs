//! # Kernel::Identity::Require: require non-empty named fields
//!
//! ## Contract
//!
//! - `Fn(<Subject>, <Values>)`: MUST refuse `<Subject> needs a <Field>` when
//!   any `<Field>` value is empty.
//!
//! ## Limits
//!
//! - Checks emptiness only; does not trim.

/// Require every named field to be non-empty:
/// `<Subject> needs a <Field>`.
pub fn Fn(Subject: &str, Values: &[(&str, &str)]) -> Result<(), String> {
	for (Field, Value) in Values {
		if Value.is_empty() {
			return Err(format!("{Subject} needs a {Field}"));
		}
	}

	Ok(())
}
