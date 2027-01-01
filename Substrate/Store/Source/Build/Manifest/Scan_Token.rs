//! # LibraryStore::Build::Manifest::Scan_Token: bounded streaming token scan of one file
//!
//! ## Contract
//!
//! - `Fn(File, Needles) -> io::Result<(u64, Vec<bool>)>`: reads one file in
//!   bounded 64 KiB chunks and returns its total byte length plus, aligned with
//!   `Needles`, whether each needle occurs as a contiguous byte substring
//!   anywhere in the file, including across chunk boundaries.
//! - An empty needle never occurs (`false`), matching the old in-memory scan.
//! - `MUST` keep at most one chunk plus `longest_needle - 1` overlap bytes in
//!   memory and `MUST` retry interrupted reads.
//! - `MUST` return the underlying I/O error unchanged so callers keep their
//!   `Context` error text.
//!
//! ## Limits
//!
//! - Memory is bounded by the chunk size plus the longest needle; needles are
//!   short build tokens, so overlap stays small.
//! - Raw byte matching only: no UTF-8 validation or decoding.

/// Scan one file for every needle in bounded chunks.
pub(super) fn Fn(
	File: &Path,

	Needles: &[&str],
) -> std::io::Result<(u64, Vec<bool>)> {
	let Encoded: Vec<&[u8]> =
		Needles.iter().map(|Each| Each.as_bytes()).collect();

	let Longest = Encoded.iter().map(|Each| Each.len()).max().unwrap_or(0);

	let Overlap = Longest.saturating_sub(1);

	let Chunk = 64 * 1024;

	let mut Buffer: Vec<u8> = Vec::with_capacity(Chunk + Overlap);

	let mut Read_Buffer = vec![0u8; Chunk];

	let mut Found: Vec<bool> = vec![false; Encoded.len()];

	let mut Total = 0u64;

	let mut Handle = std::fs::File::open(File)?;

	loop {
		let Read = match std::io::Read::read(&mut Handle, &mut Read_Buffer) {
			Ok(Read) => Read,

			Err(Why) if Why.kind() == std::io::ErrorKind::Interrupted => {
				continue;
			},

			Err(Why) => return Err(Why),
		};

		if Read == 0 {
			break;
		}

		Total += Read as u64;

		Buffer.extend_from_slice(&Read_Buffer[..Read]);

		for (Index, Needle) in Encoded.iter().enumerate() {
			if Found[Index] || Needle.is_empty() {
				continue;
			}

			if Buffer.windows(Needle.len()).any(|Each| Each == *Needle) {
				Found[Index] = true;
			}
		}

		if Overlap > 0 {
			let Keep = Overlap.min(Buffer.len());

			let Start = Buffer.len() - Keep;

			Buffer.drain(..Start);
		} else {
			Buffer.clear();
		}
	}

	Ok((Total, Found))
}

use std::path::Path;
