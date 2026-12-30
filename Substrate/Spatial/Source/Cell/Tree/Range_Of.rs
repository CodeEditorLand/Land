//! # Spatial::Cell::Tree::Range_Of: the key bounds of a text's subtree
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Levels>) -> (String, String)` MUST return the inclusive key
//!   bounds of `Text`'s subtree at `Levels` levels.
//!
//! ## Limits
//!
//! - Delegates to `Range::Fn` and `Embed::Cell_Of_Hash::Fn`.

/// The inclusive key bounds of `Text`'s subtree at `Levels` levels.
pub fn Fn(Text:&str, Levels:u8) -> (String, String) {

	super::Range::Fn(super::super::Embed::Cell_Of_Hash::Fn(
		super::super::Embed::Hash::Fn(Text),

		Levels,
	))
}
