//! # Style::Blank::TypeScript::Line_Of: the line a byte offset belongs to
//!
//! ## Contract
//!
//! - `Fn(Starts:&[usize], At:usize) -> usize` MUST return the line a byte
//!   offset belongs to.
//!
//! ## Limits
//!
//! - Offsets before the first line start map to line zero.

pub(super) fn Fn(Starts: &[usize], At: usize) -> usize {
	match Starts.partition_point(|Each| *Each <= At) {
		0 => 0,

		Index => Index - 1,
	}
}
