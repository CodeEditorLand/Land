//! # Eliminate::Stage::Emit::Form::Stamp: prepend the provenance banner

/// Prepend the provenance banner for the file kind in place.
pub(super) fn Fn(
	At: &Path,

	mut Text: String,

	Producer: &str,

	Code: bool,
) -> String {
	match Code {
		true => {
			let Banner = Hosted::Provenance::Line::Fn(Producer);

			let mut Offset = 0usize;

			for Line in Text.split_inclusive('\n') {
				if !Line.starts_with("//!") {
					break;
				}

				Offset += Line.len();
			}

			let mut Insert = String::with_capacity(Banner.len() + 2);

			// A module doc block whose last line has no trailing newline would
			// otherwise swallow the banner into the comment.
			if Offset > 0 && !Text[..Offset].ends_with('\n') {
				Insert.push('\n');
			}

			Insert.push_str(&Banner);

			Insert.push('\n');

			Text.insert_str(Offset, &Insert);

			Text
		},

		false => {
			match At.extension().and_then(|Each| Each.to_str()) {
				Some("md") => {
					let Banner = Hosted::Provenance::Markdown::Fn(Producer);

					let mut Insert = String::with_capacity(Banner.len() + 2);

					Insert.push_str(&Banner);

					Insert.push_str("\n\n");

					Text.insert_str(0, &Insert);

					Text
				},

				_ => Text,
			}
		},
	}
}

use std::path::Path;
