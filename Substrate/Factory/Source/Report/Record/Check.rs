//! # Factory::Report::Record::Check: check one record
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: refuses a record that does not carry
//!   the seven expansion fields, a shape name or a call-site path, or whose
//!   fields are not single-line.
//!
//! ## Limits
//!
//! - Checks presence and field shape only; no format validation.

/// Check that the record names its shape and call site.
pub fn Fn(Record:&super::Struct) -> Result<(), String> {

	if Record.Body.Fields.len() != super::FIELD_COUNT {
		return Err(format!(
			"expansion record has {} fields; expected {}",

			Record.Body.Fields.len(),

			super::FIELD_COUNT
		));
	}

	Evidential::Record::Row::Validate_Record(&Record.Body)?;

	if super::Shape(Record).is_empty() {
		return Err(String::from("expansion record has no shape name"));
	}

	if super::Here(Record).is_empty() {
		return Err(format!(
			"expansion record for `{}` has no call-site path",

			super::Shape(Record)
		));
	}

	Ok(())
}
