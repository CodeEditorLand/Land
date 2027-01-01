//! # Hosted::Text::Region: replace the body of one marker-delimited generated region
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Tag>, <Body>) -> Result<String, String>`: replaces the text
//!   strictly between the line `// <generated:TAG>` (or `# <generated:TAG>`)
//!   and the line `// </generated:TAG>` (or `# </generated:TAG>`) with `Body`,
//!   preserving the marker lines, their indentation, the opening comment style
//!   and every byte outside the region.
//! - `MUST` accept both `//` (JSONC/JSON5/Rust/TypeScript) and `#`
//!   (TOML/ignore-file) comment styles and require the closing marker to use
//!   the opening marker's style (mechanism: style captured at the opening
//!   marker and compared at the closing marker).
//! - Refuses a missing opening marker, a missing closing marker, a duplicate
//!   marker, a closing marker before an opening marker, a mismatched comment
//!   style and a non-empty `Body` that does not end with a newline.
//!
//! ## Limits
//!
//! - Line-oriented and literal: `Tag` is matched verbatim and no JSON/TOML
//!   parsing is performed, so the host file stays hand-authored outside the
//!   generated region.
//! - Does not create a marker; the host file declares its generated regions
//!   once.

/// Replace the body of the marker-delimited generated region `Tag` in `Source`.
///
/// # Errors
///
/// Returns a message when the region markers are missing, duplicated, out of
/// order or use mismatched comment styles, or when a non-empty `Body` does not
/// end with a newline.
pub fn Fn(Source: &str, Tag: &str, Body: &str) -> Result<String, String> {
	if !Body.is_empty() && !Body.ends_with('\n') {
		return Err(format!(
			"generated region {Tag}: body must end with a newline"
		));
	}

	let Open_Slash = format!("// <generated:{Tag}>");

	let Close_Slash = format!("// </generated:{Tag}>");

	let Open_Hash = format!("# <generated:{Tag}>");

	let Close_Hash = format!("# </generated:{Tag}>");

	let mut Cursor = 0usize;

	// (body start offset, comment style) for the one opening marker.
	let mut Open: Option<(usize, bool)> = None;

	// (closing marker line start offset, closing marker line end offset) for
	// the one closing marker.
	let mut Close: Option<(usize, usize)> = None;

	for Line in Source.split_inclusive('\n') {
		let Start = Cursor;

		let End = Cursor + Line.len();

		Cursor = End;

		let Trimmed = Line.trim();

		let Is_Open = Trimmed == Open_Slash || Trimmed == Open_Hash;

		let Is_Close = Trimmed == Close_Slash || Trimmed == Close_Hash;

		if Is_Open {
			if Open.is_some() {
				return Err(format!(
					"generated region {Tag}: duplicate opening marker"
				));
			}

			Open = Some((End, Trimmed == Open_Hash));
		} else if Is_Close {
			if Close.is_some() {
				return Err(format!(
					"generated region {Tag}: duplicate closing marker"
				));
			}

			let Some((_, Open_Hash)) = Open else {
				return Err(format!(
					"generated region {Tag}: closing marker before opening marker"
				));
			};

			if Open_Hash != (Trimmed == Close_Hash) {
				return Err(format!(
					"generated region {Tag}: comment style mismatch"
				));
			}

			Close = Some((Start, End));
		}
	}

	let Some((Body_Start, _)) = Open else {
		return Err(format!("generated region {Tag}: missing opening marker"));
	};

	let Some((Close_Start, _)) = Close else {
		return Err(format!("generated region {Tag}: missing closing marker"));
	};

	if Close_Start < Body_Start {
		return Err(format!(
			"generated region {Tag}: closing marker before opening marker"
		));
	}

	let mut Out = String::with_capacity(
		Source.len() - (Close_Start - Body_Start) + Body.len(),
	);

	Out.push_str(&Source[..Body_Start]);

	Out.push_str(Body);

	Out.push_str(&Source[Close_Start..]);

	Ok(Out)
}
