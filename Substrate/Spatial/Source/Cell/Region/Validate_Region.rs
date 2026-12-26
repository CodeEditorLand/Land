//! # Spatial::Cell::Region::Validate_Region: validate a comma-joined region
//!
//! ## Contract
//!
//! - `Fn(<Region>) -> Result<(), String>` MUST parse every cell in a
//!   comma-joined region, refusing the first bad key.
//!
//! ## Limits
//!
//! - Refuses on the first invalid key.

/// Parse every cell in a comma-joined region, refusing the first bad key.
pub fn Fn(Region:&str) -> Result<(), String> {

	for Cell in Region.split(',').filter(|Each| !Each.is_empty()) {
		super::super::Address::Parse_Key::Fn(Cell)?;
	}

	Ok(())
}
