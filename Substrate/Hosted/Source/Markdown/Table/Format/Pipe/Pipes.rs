//! # Hosted::Markdown::Table::Format::Pipe::Pipes: pad pipe tables
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the text with every pipe table padded and its
//!   delimiter rows rebuilt.
//!
//! ## Limits
//!
//! - Leaves a ragged row as authored.

/// The text with every pipe table padded and its delimiter rows rebuilt.
pub(in crate::Markdown::Table::Format) fn Fn(Text: &str) -> String {
	let Lines: Vec<&str> = Text.split('\n').collect();

	let mut Out: Vec<String> = Vec::new();

	let mut At = 0usize;

	while At < Lines.len() {
		if At + 1 >= Lines.len() {
			Out.push(Lines[At].to_string());

			At += 1;

			continue;
		}

		let Header = super::Cells::Fn(Lines[At]);

		let Marker = super::Marks::Fn(Lines[At + 1]);

		let (Some(Header), Some(Marker)) = (Header, Marker) else {
			Out.push(Lines[At].to_string());

			At += 1;

			continue;
		};

		if Header.is_empty() || Header.len() != Marker.len() {
			Out.push(Lines[At].to_string());

			At += 1;

			continue;
		}

		let mut Rows: Vec<Vec<String>> = vec![Header];

		let mut Stop = At + 2;

		while Stop < Lines.len() {
			let Some(Row) = super::Cells::Fn(Lines[Stop]) else {
				break;
			};

			if Row.len() != Marker.len() {
				break;
			}

			Rows.push(Row);

			Stop += 1;
		}

		Out.extend(super::Reflow::Fn(&Rows, &Marker));

		At = Stop;
	}

	Out.join("\n")
}
