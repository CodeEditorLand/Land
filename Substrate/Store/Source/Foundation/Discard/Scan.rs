//! # LibraryStore::Foundation::Discard::Scan: counts of silent nulls and typed acks

/// Counts silent null returns versus typed null acknowledgements.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DiscardScan {
	/// Raw `Ok(Value::Null)` / `Ok(json!(null))` expressions found in code.
	pub Silent: usize,

	/// `Discard::Ack::Fn` / `Discard::Ack_With::Fn` calls found in code.
	pub Typed: usize,
}
