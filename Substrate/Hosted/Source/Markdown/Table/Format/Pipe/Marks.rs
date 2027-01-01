//! # Hosted::Markdown::Table::Format::Pipe::Marks: alignment of a delimiter row
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> Option<Vec<Markdown::Table::Align::TableAlign>>`: the
//!   alignment each cell of a delimiter row states, or none when the line is
//!   not a delimiter row.
//!
//! ## Limits
//!
//! - Delegates cell splitting to `Cells::Fn`.

/// The alignment each cell of a delimiter row states, or none when the line
/// is not a delimiter row.
pub(in crate::Markdown::Table::Format) fn Fn(
	Line: &str,
) -> Option<Vec<crate::Markdown::Table::Align::TableAlign>> {
	let Found = super::Cells::Fn(Line)?;

	if Found.is_empty() {
		return None;
	}

	let mut Out: Vec<crate::Markdown::Table::Align::TableAlign> = Vec::new();

	for Each in &Found {
		let Mark = Each.as_str();

		let Left = Mark.starts_with(':');

		let Right = Mark.ends_with(':');

		let Body = Mark.trim_matches(':');

		if Body.is_empty() || !Body.chars().all(|Each| Each == '-') {
			return None;
		}

		Out.push(match (Left, Right) {
			(true, true) => crate::Markdown::Table::Align::TableAlign::Center,

			(true, false) => crate::Markdown::Table::Align::TableAlign::Left,

			(false, true) => crate::Markdown::Table::Align::TableAlign::Right,

			(false, false) => crate::Markdown::Table::Align::TableAlign::Plain,
		});
	}

	Some(Out)
}
