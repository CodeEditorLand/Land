//! # Style::Blank::TypeScript::Starts: the byte offset each line starts at
//!
//! ## Contract
//!
//! - `Fn(Lines:&[&str]) -> Vec<usize>` MUST return the byte offset each line
//!   starts at.
//!
//! ## Limits
//!
//! - Counts one newline byte per line.

pub(super) fn Fn(Lines: &[&str]) -> Vec<usize> {
	let mut Starts = Vec::with_capacity(Lines.len());

	let mut Offset = 0usize;

	for Line in Lines {
		Starts.push(Offset);

		Offset += Line.len() + 1;
	}

	Starts
}
