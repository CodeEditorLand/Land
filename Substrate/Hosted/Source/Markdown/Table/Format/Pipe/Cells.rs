//! # Hosted::Markdown::Table::Format::Pipe::Cells: split one pipe-table row
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> Option<Vec<String>>`: the cells of one row, or none when
//!   the line holds no separator.
//! - `MUST` treat a bar behind a backslash or inside a code span as part of the
//!   cell (mechanism: the backtick-run fence scan).
//!
//! ## Limits
//!
//! - Splits only; does not escape cell text.

/// The cells of one row, or none when the line holds no separator.
///
/// A bar behind a backslash and a bar inside a code span are both part of
/// the cell, which is why the scan tracks the backtick run that opened the
/// span: a table row about shell pipelines is otherwise split in the wrong
/// place and silently rewritten.
pub(in crate::Markdown::Table::Format) fn Fn(
	Line: &str,
) -> Option<Vec<String>> {
	let Chars: Vec<char> = Line.chars().collect();

	let mut Found: Vec<String> = Vec::new();

	let mut Cell = String::new();

	let mut Bars = 0usize;

	let mut Fence = 0usize;

	let mut At = 0usize;

	while At < Chars.len() {
		let Each = Chars[At];

		if Each == '\\' && At + 1 < Chars.len() && Chars[At + 1] == '|' {
			Cell.push('\\');

			Cell.push('|');

			At += 2;

			continue;
		}

		if Each == '`' {
			let mut Run = 0usize;

			while At + Run < Chars.len() && Chars[At + Run] == '`' {
				Run += 1;
			}

			match Fence {
				0 => Fence = Run,

				_ => {
					match Run == Fence {
						true => Fence = 0,

						false => {},
					}
				},
			}

			for _ in 0..Run {
				Cell.push('`');
			}

			At += Run;

			continue;
		}

		if Each == '|' && Fence == 0 {
			Found.push(Cell.trim().to_string());

			Cell.clear();

			Bars += 1;

			At += 1;

			continue;
		}

		Cell.push(Each);

		At += 1;
	}

	Found.push(Cell.trim().to_string());

	if Bars == 0 {
		return None;
	}

	if !Found.is_empty()
		&& Found[0].is_empty()
		&& Line.trim_start().starts_with('|')
	{
		Found.remove(0);
	}

	if !Found.is_empty()
		&& Found[Found.len() - 1].is_empty()
		&& Line.trim_end().ends_with('|')
	{
		Found.pop();
	}

	Some(Found)
}
