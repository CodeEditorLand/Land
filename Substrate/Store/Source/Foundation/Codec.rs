//! # LibraryStore::Foundation::Codec: shared little-endian length-prefixed binary writer and cursor
//!
//! ## Contract
//!
//! - `Put_Count(Out, Count, Context)` writes one little-endian `u32` count;
//!   `Put_Text(Out, Text, Context)` writes a length-prefixed UTF-8 string; both
//!   refuse a count above `u32::MAX` with `"<Context>: count exceeds u32"`.
//! - `Cursor::New(Bytes, Context)` reads little-endian `u32`/`u64` integers and
//!   length-prefixed slices/text with bounds checks; `Remaining()` reports
//!   unread bytes; every failure is a `String` prefixed with `Context` (`length
//!   overflow`, `truncated`, `count exceeds remaining bytes`, `invalid UTF-8`).
//! - `MUST NOT` panic on corrupt bytes; every length and count is checked
//!   against the remaining input.
//!
//! ## Limits
//!
//! - No compression, schema evolution, magic or field validation; each codec
//!   owns its magic, kind tags and row validation.

/// Write one little-endian `u32` length/count prefix.
pub fn Put_Count(
	Out: &mut Vec<u8>,

	Count: usize,

	Context: &str,
) -> Result<(), String> {
	let Count = u32::try_from(Count)
		.map_err(|_| format!("{Context}: count exceeds u32"))?;

	Out.extend_from_slice(&Count.to_le_bytes());

	Ok(())
}

/// Write one length-prefixed UTF-8 string.
pub fn Put_Text(
	Out: &mut Vec<u8>,

	Text: &str,

	Context: &str,
) -> Result<(), String> {
	Put_Count(Out, Text.len(), Context)?;

	Out.extend_from_slice(Text.as_bytes());

	Ok(())
}

/// Bounds-checked reader over one encoded byte slice.
pub struct Cursor<'a> {
	Bytes: &'a [u8],

	Position: usize,

	Context: &'static str,
}

impl<'a> Cursor<'a> {
	/// Open a cursor at the start of `Bytes`, prefixing failures with
	/// `Context`.
	pub fn New(Bytes: &'a [u8], Context: &'static str) -> Self {
		Cursor { Bytes, Position: 0, Context }
	}

	/// Bytes not yet consumed.
	pub fn Remaining(&self) -> usize { self.Bytes.len() - self.Position }

	/// Consume exactly `Count` bytes.
	pub fn Take(&mut self, Count: usize) -> Result<&'a [u8], String> {
		let End = self
			.Position
			.checked_add(Count)
			.ok_or_else(|| format!("{}: length overflow", self.Context))?;

		if End > self.Bytes.len() {
			return Err(format!("{}: truncated", self.Context));
		}

		let Slice = &self.Bytes[self.Position..End];

		self.Position = End;

		Ok(Slice)
	}

	/// Consume one byte.
	pub fn Byte(&mut self) -> Result<u8, String> { Ok(self.Take(1)?[0]) }

	/// Consume one little-endian `u32`.
	pub fn U32(&mut self) -> Result<u32, String> {
		let Slice = self.Take(4)?;

		Ok(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
	}

	/// Consume one little-endian `u64`.
	pub fn U64(&mut self) -> Result<u64, String> {
		let Slice = self.Take(8)?;

		let mut Bytes = [0u8; 8];

		Bytes.copy_from_slice(Slice);

		Ok(u64::from_le_bytes(Bytes))
	}

	/// Consume a `u32` count and require it not to exceed the remaining bytes.
	pub fn Count(&mut self) -> Result<usize, String> {
		let Count = self.U32()? as usize;

		if Count > self.Remaining() {
			return Err(format!(
				"{}: count exceeds remaining bytes",
				self.Context
			));
		}

		Ok(Count)
	}

	/// Consume a length-prefixed byte slice.
	pub fn Slice(&mut self) -> Result<&'a [u8], String> {
		let Count = self.Count()?;

		self.Take(Count)
	}

	/// Consume a length-prefixed UTF-8 string.
	pub fn Text(&mut self) -> Result<String, String> {
		let Count = self.Count()?;

		let Slice = self.Take(Count)?;

		std::str::from_utf8(Slice)
			.map(str::to_owned)
			.map_err(|_| format!("{}: invalid UTF-8", self.Context))
	}

	/// Consume a length-prefixed UTF-8 string borrowed from the input bytes.
	pub fn Borrowed_Text(&mut self) -> Result<&'a str, String> {
		let Count = self.Count()?;

		let Slice = self.Take(Count)?;

		std::str::from_utf8(Slice)
			.map_err(|_| format!("{}: invalid UTF-8", self.Context))
	}
}
