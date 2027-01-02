//! # Hosted::Process::Capture::Capture: bounded stream bytes with total and truncation facts
//!
//! ## Contract
//!
//! - `Bytes`: the bytes kept, never more than the configured `OutputLimit`.
//! - `Total`: every byte read from the stream, including bytes not kept.
//! - `Truncated`: `true` once a byte arrived that did not fit.
//! - `Push(&mut self, Bytes, Limit)`: appends up to `Limit` total kept bytes,
//!   advances `Total` by the full slice length and sets `Truncated` when the
//!   slice overflows the remaining room. A zero limit keeps nothing and marks
//!   any non-empty slice truncated.
//! - `Count(&mut self, Bytes)`: advances `Total` by the full slice length
//!   without keeping or truncating bytes, for `Output::Discard` and
//!   `Output::Stream` streams.
//! - `Text(&self) -> String`: lossy UTF-8 decoding of `Bytes`.
//! - `Len(&self) -> usize` and `Is_Empty(&self) -> bool`: the kept length.
//!
//! ## Limits
//!
//! - Bounded bytes only: chunk boundaries and line splitting stay with the
//!   caller, and `Text` replaces invalid UTF-8 instead of refusing it.

/// Bounded captured bytes plus the totals that explain truncation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capture {
	/// Bytes kept, at most the configured limit.
	pub Bytes: Vec<u8>,

	/// Every byte read from the stream, kept or not.
	pub Total: u64,

	/// Whether any byte was dropped because the limit was reached.
	pub Truncated: bool,
}

impl Capture {
	/// An empty capture.
	pub fn New() -> Self { Self::default() }

	/// Appends `Bytes` under a total kept-bytes `Limit`.
	pub fn Push(&mut self, Bytes: &[u8], Limit: usize) {
		self.Total = self.Total.saturating_add(Bytes.len() as u64);

		let Room = Limit.saturating_sub(self.Bytes.len());

		if Room == 0 {
			if !Bytes.is_empty() {
				self.Truncated = true;
			}

			return;
		}

		let Take = Bytes.len().min(Room);

		self.Bytes.extend_from_slice(&Bytes[..Take]);

		if Take < Bytes.len() {
			self.Truncated = true;
		}
	}

	/// Counts `Bytes` in `Total` without keeping or truncating any bytes.
	pub fn Count(&mut self, Bytes: &[u8]) {
		self.Total = self.Total.saturating_add(Bytes.len() as u64);
	}

	/// Lossy UTF-8 text of the kept bytes.
	pub fn Text(&self) -> String {
		String::from_utf8_lossy(&self.Bytes).into_owned()
	}

	/// Kept byte count.
	pub fn Len(&self) -> usize { self.Bytes.len() }

	/// Whether no bytes were kept.
	pub fn Is_Empty(&self) -> bool { self.Bytes.is_empty() }
}
