//! # Spatial::Cell::Embed::Key_Of: the canonical key of a text
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Levels>) -> String` MUST return the canonical 16-hex cell key
//!   of `Text` at `Levels` levels under the face-0 root.
//!
//! ## Limits
//!
//! - Deterministic address of a name in the store.

/// The canonical 16-hex cell key of `Text` at `Levels` levels under the
/// face-0 root: the deterministic address of a name in the store.
pub fn Fn(Text: &str, Levels: u8) -> String {
	super::super::Address::Key::Fn(super::Cell_Of_Hash::Fn(
		super::Hash::Fn(Text),
		Levels,
	))
}
