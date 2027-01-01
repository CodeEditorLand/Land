//! # Spatial::Cell::Region::Cover: the canonical cover text
//!
//! ## Contract
//!
//! - `Fn(<Cells>) -> String` MUST sort and dedup cell keys into a canonical
//!   comma-joined cover, ignoring keys that do not parse.
//!
//! ## Limits
//!
//! - Invalid keys are skipped.

/// Sort and dedup cell keys into a canonical comma-joined cover.
pub fn Fn(Cells: &[String]) -> String {
	let mut Sorted: Vec<String> = Cells
		.iter()
		.filter(|Each| super::super::Address::Parse_Key::Fn(Each).is_ok())
		.cloned()
		.collect();

	Sorted.sort();

	Sorted.dedup();

	Sorted.join(",")
}
