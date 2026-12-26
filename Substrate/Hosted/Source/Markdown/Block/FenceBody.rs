//! # Hosted::Markdown::Block::FenceBody: a `.md` asset's fenced body
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: strips a leading fenced code block opening line
//!   and its closing fence line from a `.md` asset, preserving one trailing
//!   newline; content after the closing fence (such as Reference Links) is
//!   ignored. Unfenced text is returned trimmed with one newline.
//! - `MUST` return an empty string for an empty body (mechanism: early return).
//!
//! ## Limits
//!
//! - Recognises only a leading ```` ``` ```` line and the first following ````
//!   ``` ```` fence line; it does not validate the language tag.
//! - Does not unescape the body.

/// Strips a leading fenced code block opening line and its closing fence line,
/// preserving one trailing newline; content after the closing fence is
/// ignored. Unfenced text is trimmed with one newline.
pub fn Fn(Text:&str) -> String {

	let Trimmed = Text.trim_start_matches('\n');

	let Body = match Trimmed.strip_prefix("```") {
		Some(Rest) => {
			match Rest.split_once('\n') {
				Some((_, After)) => {
					let mut End = After.len();

					let mut Offset = 0usize;

					for Line in After.split_inclusive('\n') {
						let Content = Line.trim_end_matches(['\r', '\n']);

						let Fence = Content.trim_start();

						if Fence.starts_with("```")

							&& Fence.chars().all(|Each| Each == '`')

						{
							End = Offset;

							break;
						}

						Offset += Line.len();
					}

					&After[..End]
				},

				None => "",
			}
		},

		None => Trimmed,
	};

	let Body = Body.trim_end();

	let Body = match Trimmed.starts_with("```") {
		true => Body,

		false => Body.strip_suffix("```").unwrap_or(Body).trim_end(),
	};

	if Body.is_empty() {
		return String::new();
	}

	format!("{Body}\n")
}
