//! # LibraryStore::Derived::TextRow: lossless length-prefixed text encoding of one typed row
//!
//! ## Contract
//!
//! - `Encode(<Fields>) -> String` MUST encode an ordered text field list as
//!   `"<byte-length>:<value>"` pairs, so arbitrary field text (delimiters,
//!   separators, non-ASCII) round-trips without delimiter guessing.
//! - `Decode(<Text>, <Count>) -> Result<Vec<String>, String>` MUST decode
//!   exactly `Count` fields, refusing a missing or non-numeric length, a field
//!   overrunning the text, invalid UTF-8 and trailing bytes.
//!
//! ## Limits
//!
//! - One typed row per string; lengths are UTF-8 byte lengths parsed as decimal
//!   `usize`. No compression and no schema evolution.

/// Encodes an ordered field list as one length-prefixed text row.
pub fn Encode(Fields: &[&str]) -> String {
	let mut Out = String::new();

	for Field in Fields {
		Out.push_str(&format!("{}:{Field}", Field.len()));
	}

	Out
}

/// Decodes one length-prefixed text row into exactly `Count` fields.
pub fn Decode(Text: &str, Count: usize) -> Result<Vec<String>, String> {
	let Bytes = Text.as_bytes();

	let mut Position = 0usize;

	let mut Fields: Vec<String> = Vec::with_capacity(Count);

	for _ in 0..Count {
		let Colon = Text[Position..].find(':').ok_or_else(|| {
			format!("text-row: missing field length in `{Text}`")
		})? + Position;

		let Length: usize = Text[Position..Colon].parse().map_err(|_| {
			format!("text-row: invalid field length in `{Text}`")
		})?;

		let Start = Colon + 1;

		let End =
			Start
				.checked_add(Length)
				.filter(|End| *End <= Bytes.len())
				.ok_or_else(|| format!("text-row: field overruns `{Text}`"))?;

		let Value = std::str::from_utf8(&Bytes[Start..End])
			.map_err(|_| format!("text-row: field is not UTF-8 in `{Text}`"))?;

		Fields.push(Value.to_string());

		Position = End;
	}

	if Position != Bytes.len() {
		return Err(format!("text-row: trailing bytes in `{Text}`"));
	}

	Ok(Fields)
}
