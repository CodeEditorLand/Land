//! # Reactor::Codec::Shape::Parse::Decode_Hex: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Decode_Hex` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Decode exactly `Count` hexadecimal digits starting at `Start`.
pub(super) fn Fn(Text: &str, Start: usize, Count: usize) -> Option<(u32, usize)> {
	let Bytes = Text.as_bytes();

	let End = Start.checked_add(Count)?;

	let Slice = Bytes.get(Start..End)?;

	let mut Value = 0u32;

	for &Byte in Slice {
		Value = Value * 16
			+ (match Byte {
				b'0'..=b'9' => u32::from(Byte - b'0'),

				b'a'..=b'f' => u32::from(Byte - b'a') + 10,

				b'A'..=b'F' => u32::from(Byte - b'A') + 10,

				_ => return None,
			});
	}

	Some((Value, End))
}
