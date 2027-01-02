//! # LibraryStore::Flow::Stream::Cursor: the highest committed sequence number, or 0 when the log is empty

/// The highest committed sequence number, or 0 when the log is empty.
pub fn Fn(Store: &Path) -> Result<u64, String> {
	if !Store.exists() {
		return Ok(0);
	}

	Ok(crate::Flow::Commitlog::Read(Store)?
		.iter()
		.map(|Each| Each.Seq)
		.max()
		.unwrap_or(0))
}

use super::*;
