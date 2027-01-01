//! # Hosted::Digest::Fnv64::Value: raw 64-bit FNV-1a value
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> u64`: returns the 64-bit FNV-1a value of `Bytes` (offset
//!   basis `0xcbf29ce484222325`, prime `0x00000100000001b3`).
//! - `Struct::New() -> Struct`, `Struct::Update(<Bytes>) -> &mut Struct` and
//!   `Struct::Finish() -> u64` hash ordered chunks incrementally, equal to `Fn`
//!   over the concatenated bytes.
//! - `MUST` return the same value for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: numeric consumers format it themselves; prefer
//!   `Digest::Fnv64::Fn` for the canonical lowercase hex spelling.

/// Incremental FNV-1a 64-bit state.
pub struct Fnv64ValueRow {
	Value: u64,
}

impl Fnv64ValueRow {
	/// An empty FNV-1a 64-bit state.
	pub fn New() -> Self { Self { Value: 0xCBF29CE484222325 } }

	/// Hash the next chunk in order.
	pub fn Update(&mut self, Bytes: &[u8]) -> &mut Self {
		for Byte in Bytes {
			self.Value ^= u64::from(*Byte);

			self.Value = self.Value.wrapping_mul(0x00000100000001B3);
		}

		self
	}

	/// Consume the state and return its raw 64-bit value.
	pub fn Finish(self) -> u64 { self.Value }
}

impl Default for Fnv64ValueRow {
	fn default() -> Self { Self::New() }
}

/// Raw 64-bit FNV-1a value of `Bytes`.
pub fn Fn(Bytes: &[u8]) -> u64 {
	let mut State = Fnv64ValueRow::New();

	State.Update(Bytes);

	State.Finish()
}
