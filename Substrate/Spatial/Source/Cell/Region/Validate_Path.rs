//! # Spatial::Cell::Region::Validate_Path: validate a `>`-joined path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<(), String>` MUST parse every cell in a `>`-joined
//!   path, refusing the first bad key.
//!
//! ## Limits
//!
//! - Refuses on the first invalid key.

/// Parse every cell in a `>`-joined path, refusing the first bad key.
pub fn Fn(Path: &str) -> Result<(), String> {
	for Cell in super::Path_Cells::Fn(Path) {
		super::super::Address::Parse_Key::Fn(&Cell)?;
	}

	Ok(())
}
