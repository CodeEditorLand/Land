//! # Hosted::Markdown::Rule: one pipe-table delimiter row
//!
//! ## Contract
//!
//! - `Fn(<Aligns>, <Widths>) -> String`: one pipe-table delimiter row at each
//!   column's width, minimum 3.
//! - `MUST` not panic when fewer widths than aligns are given (mechanism:
//!   `unwrap_or(0)` then `.max(3)`).
//!
//! ## Limits
//!
//! - Widths below 3 are raised to 3 (the Markdown delimiter minimum).
//! - Alignment is rendered from the root `Align` enum.

/// Renders one pipe-table delimiter row at each column's width.
pub fn Fn(Aligns:&[super::Align], Widths:&[usize]) -> String {

	let mut Parts:Vec<String> = vec![String::from("|")];

	for (Index, Each) in Aligns.iter().enumerate() {
		let Wide = Widths.get(Index).copied().unwrap_or(0).max(3);

		let Dashes = match Each {
			super::Align::Plain => "-".repeat(Wide),

			super::Align::Left => format!(":{}", "-".repeat(Wide - 1)),

			super::Align::Right => format!("{}:", "-".repeat(Wide - 1)),

			super::Align::Center => format!(":{}:", "-".repeat(Wide - 2)),
		};

		Parts.push(format!(" {Dashes} |"));
	}

	Parts.join("")
}
