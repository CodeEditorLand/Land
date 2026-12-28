//! # Projective::File::Gate: verify committed projection bytes
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <File>, <Expected>) -> Result<(), String>` MUST refuse a
//!   missing or stale projection and MUST name both digests.
//!
//! ## Limits
//!
//! - Reads the projection file only; never writes it.

/// Verify that the committed projection equals what the derivation renders now.
pub fn Fn(Dir:&Path, File:&str, Expected:&str) -> Result<(), String> {

	let At = Dir.join("Model").join(File);

	let Actual = std::fs::read_to_string(&At).map_err(|Each| {
		format!("model projection {} is missing: {Each}", At.display())
	})?;

	if Actual != Expected {
		return Err(format!(
			"model projection {} is stale: re-run the Element's derivation \
			 (digest {} != {})",
			At.display(),

			super::Digest_Of::Fn(&Actual),

			super::Digest_Of::Fn(Expected)
		));
	}

	Ok(())
}

use std::path::Path;
