//! # Identity::Snapshot::File: digest one working-tree file
//!
//! ## Contract
//!
//! - `Fn(<At>) ->
//!   Error::Result::ErrorResultType<Option<Digest::IdentityDigest>>`: the
//!   digest of one file's working-tree bytes, or none when it is gone.
//!
//! ## Limits
//!
//! - Only `NotFound` becomes `None`; other IO failures are refused.

/// The digest of one file's working-tree bytes, or none when it is gone.
///
/// A path git lists can be absent by the time it is read - another process
/// deletes it, or it was staged and then removed. Absent is a fact the entry
/// can state; a permission or encoding failure is not, so only `NotFound`
/// becomes `None`.
pub(super) fn Fn(
	At: &Path,
) -> super::super::Error::Result::ErrorResultType<
	Option<super::super::Digest::IdentityDigest>,
> {
	let Bytes = M!(Take_Ok(std::fs::read(At), Each, Each, {
		match Each.kind() {
			std::io::ErrorKind::NotFound => return Ok(None),

			_ => {
				return Err(super::super::Error::IdentityErrorEnum::IO(
					format!("{}: {Each}", At.display()),
				));
			},
		}
	}));

	Ok(Some(super::super::Digest::IdentityDigest::Fn(&Bytes)))
}

use std::path::Path;
