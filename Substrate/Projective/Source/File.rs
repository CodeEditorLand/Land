//! # Projective::File: write a projection and gate its committed bytes
//!
//! ## Contract
//!
//! - `Write(<Dir>, <File>, <Text>)` MUST write `<Dir>/Model/<File>` through
//!   `Hosted::File::Write_Changed` and MUST refuse an empty file name.
//! - `Gate(<Dir>, <File>, <Expected>)` MUST refuse a missing or stale
//!   projection and MUST name both digests.
//! - `Digest_Of(<Text>)` MUST delegate to `Compositional::Graph::Digest_Of`;
//!   `Hex(<Bytes>)` MUST return lowercase hex.
//!
//! ## Limits
//!
//! - File writing and gating only; rendering and domain projections stay in
//!   their owners.

use std::path::{Path, PathBuf};

/// Write one projection into `<Dir>/Model/<File>` through
/// `Hosted::File::Write_Changed`.
pub fn Write(Dir:&Path, File:&str, Text:&str) -> Result<PathBuf, String> {

	if File.is_empty() {
		return Err(String::from("a model projection needs a file name"));
	}

	let At = Dir.join("Model").join(File);

	Hosted::File::WriteChanged::Fn(&At, Text)?;

	Ok(At)
}

/// Verify that the committed projection equals what the derivation renders now.
pub fn Gate(Dir:&Path, File:&str, Expected:&str) -> Result<(), String> {

	let At = Dir.join("Model").join(File);

	let Actual = std::fs::read_to_string(&At).map_err(|Each| {
		format!("model projection {} is missing: {Each}", At.display())
	})?;

	if Actual != Expected {
		return Err(format!(
			"model projection {} is stale: re-run the Element's derivation \
			 (digest {} != {})",
			At.display(),

			Digest_Of(&Actual),

			Digest_Of(Expected)
		));
	}

	Ok(())
}

/// The SHA-256 of a whole text, as hex.
pub fn Digest_Of(Text:&str) -> String { Compositional::Graph::Digest_Of(Text) }

/// Lowercase hex, so a digest is comparable as text.
pub fn Hex(Bytes:&[u8]) -> String { Kernel::Identity::Hex(Bytes) }
