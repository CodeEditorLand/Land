//! # Projective::File: write a projection and gate its committed bytes
//!
//! ## Contract
//!
//! - `Write(<Dir>, <File>, <Text>)` MUST write `<Dir>/Model/<File>` and MUST
//!   refuse an empty file name.
//! - `Write_Changed(<At>, <Text>)` and `Write_Changed_Bytes(<At>, <Bytes>)`
//!   MUST create missing parents, write only when the bytes differ, and
//!   answer whether the file changed.
//! - `Gate(<Dir>, <File>, <Expected>)` MUST refuse a missing or stale
//!   projection and MUST name both digests.
//! - `Digest_Of(<Text>)` MUST delegate to `Connective::Digest_Of`;
//!   `Hex(<Bytes>)` MUST return lowercase hex.
//!
//! ## Limits
//!
//! - File writing and gating only; rendering and domain projections stay in
//!   their owners.

use std::path::{Path, PathBuf};

/// Write `Text` to `At`, creating missing parents, only when the bytes
/// differ; answer whether the file changed.
pub fn Write_Changed(At:&Path, Text:&str) -> Result<bool, String> {
	Write_Changed_Bytes(At, Text.as_bytes())
}

/// Write `Bytes` to `At`, creating missing parents, only when the bytes
/// differ; answer whether the file changed.
pub fn Write_Changed_Bytes(At:&Path, Bytes:&[u8]) -> Result<bool, String> {
	match std::fs::read(At) {
		Ok(Existing) if Existing == Bytes => {
			return Ok(false);
		},

		_ => {},
	}

	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			S!(Context(std::fs::create_dir_all(Parent), Parent.display()))?;
		}
	}

	S!(Context(std::fs::write(At, Bytes), At.display()))?;

	Ok(true)
}

/// Write one projection into `<Dir>/Model/<File>`.
pub fn Write(Dir:&Path, File:&str, Text:&str) -> Result<PathBuf, String> {
	if File.is_empty() {
		return Err(String::from("a model projection needs a file name"));
	}

	let Dir = Dir.join("Model");

	S!(Context(std::fs::create_dir_all(&Dir), Dir.display()))?;

	let At = Dir.join(File);

	S!(Context(std::fs::write(&At, Text), At.display()))?;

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
pub fn Digest_Of(Text:&str) -> String { Connective::Digest_Of(Text) }

/// Lowercase hex, so a digest is comparable as text.
pub fn Hex(Bytes:&[u8]) -> String { Kernel::Identity::Hex(Bytes) }
