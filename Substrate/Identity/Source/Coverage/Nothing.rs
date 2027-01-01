//! # Identity::Coverage::Nothing: refuse a digest where none belongs
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<(), String>`: refuses a digest stated by a coverage
//!   that has none.
//!
//! ## Limits
//!
//! - Private to `Coverage`; checks emptiness only.

/// Refuse a digest stated by a coverage that has none.
pub(super) fn Fn(Text: &str) -> Result<(), String> {
	match Text.is_empty() {
		true => Ok(()),

		false => {
			Err(format!("{Text:?} is stated for a coverage that has no digest"))
		},
	}
}
