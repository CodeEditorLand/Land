//! # Reactor::Codec::Shape::Parse::Underscores_Between: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Underscores_Between` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether every `_` in `Text` sits between two bytes accepted by `Is_Digit`;
/// leading, trailing and repeated separators are rejected.
pub(super) fn Fn(Text: &str, Is_Digit: impl Fn(u8) -> bool) -> bool {
	let Bytes = Text.as_bytes();

	if Bytes.first() == Some(&b'_') || Bytes.last() == Some(&b'_') {
		return false;
	}

	for (Index, Byte) in Bytes.iter().enumerate() {
		if *Byte != b'_' {
			continue;
		}

		let Previous = Index.checked_sub(1).and_then(|At| Bytes.get(At));

		let Next = Bytes.get(Index + 1);

		if !Previous.is_some_and(|Byte| Is_Digit(*Byte))
			|| !Next.is_some_and(|Byte| Is_Digit(*Byte))
		{
			return false;
		}
	}

	true
}
