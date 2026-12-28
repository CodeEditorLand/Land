//! # Eliminate::Stage::Emit::Form::Stamp: prepend the provenance banner

/// Prepend the provenance banner for the file kind.
pub(super) fn Fn(At:&Path, Text:String, Producer:&str, Code:bool) -> String {

	match Code {
		true => {
			let Banner = Hosted::Provenance::Line::Fn(Producer);

			let Lines:Vec<&str> = Text.split_inclusive('\n').collect();

			let mut After = 0usize;

			while After < Lines.len() && Lines[After].starts_with("//!") {
				After += 1;
			}

			let mut Out = String::new();

			for Each in &Lines[..After] {
				Out.push_str(Each);
			}

			// A module doc block whose last line has no trailing newline would
			// otherwise swallow the banner into the comment.
			if After > 0 && !Out.ends_with('\n') {
				Out.push('\n');
			}

			Out.push_str(&Banner);

			Out.push('\n');

			for Each in &Lines[After..] {
				Out.push_str(Each);
			}

			Out
		},

		false => {
			match At.extension().and_then(|Each| Each.to_str()) {
				Some("md") => {
					let Banner = Hosted::Provenance::Markdown::Fn(Producer);

					format!("{Banner}\n\n{Text}")
				},

				_ => Text,
			}
		},
	}
}

use std::path::Path;
