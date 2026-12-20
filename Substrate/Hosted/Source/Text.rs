//! # Hosted::Text: canonical text composition and source splicing
//!
//! ## Contract
//!
//! - `Builder::New() -> Builder`: an empty text accumulator.
//! - `Builder::Text(<Value>) -> &mut Builder`: appends `<Value>`.
//! - `Builder::Line(<Value>) -> &mut Builder`: appends `<Value>` and a newline.
//! - `Builder::Char(<Value>) -> &mut Builder`: appends one character.
//! - `Builder::Finish() -> String`: consumes the builder and returns the text.
//! - `Join(<Parts>, <Separator>) -> String`: joins parts with one separator.
//! - `Splice(<Source>, <Edits>) -> Result<String, String>`: applies sorted
//!   `(start, end, replacement)` byte edits, refusing overlap or an
//!   out-of-range span.
//! - `Replace_Case_Insensitive(<Text>, <From>, <To>) -> String`: replaces every
//!   case-insensitive occurrence of `<From>` with `<To>`.
//!
//! ## Limits
//!
//! - `Splice` expects edits sorted by start; callers sort before calling.
//! - No formatting or parsing of the text is performed.

/// Accumulates text through one canonical interface.
#[derive(Default)]
pub struct Builder {

	Parts:Vec<String>,
}

impl Builder {

	/// An empty builder.
	pub fn New() -> Self { Self::default() }

	/// Appends one text fragment.
	pub fn Text(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}

	/// Appends one text fragment followed by a newline.
	pub fn Line(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(format!("{Value}\n"));

		self
	}

	/// Appends one character.
	pub fn Char(&mut self, Value:char) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}

	/// Consumes the builder and returns the accumulated text.
	pub fn Finish(self) -> String { self.Parts.join("") }
}

/// Joins text parts with one separator.
pub fn Join(Parts:&[String], Separator:&str) -> String { Parts.join(Separator) }

/// Applies sorted byte edits, refusing overlap or an out-of-range span.
pub fn Splice(
	Source:&str,

	Edits:&[(usize, usize, String)],
) -> Result<String, String> {

	let mut Last = 0usize;

	for (Start, End, _) in Edits {
		match *Start < Last
			|| *End < *Start
			|| *End > Source.len()

			|| !Source.is_char_boundary(*Start)

			|| !Source.is_char_boundary(*End)

		{
			true => return Err("overlapping or out-of-range edit".to_string()),

			false => {},
		}

		Last = *End;
	}

	let mut Out = Builder::New();

	let mut Cursor = 0usize;

	for (Start, End, Replacement) in Edits {
		Out.Text(Source.get(Cursor..*Start).unwrap_or(""));

		Out.Text(Replacement);

		Cursor = *End;
	}

	Out.Text(Source.get(Cursor..).unwrap_or(""));

	Ok(Out.Finish())
}

/// Replaces every case-insensitive occurrence of `From` with `To`.
pub fn Replace_Case_Insensitive(Text:&str, From:&str, To:&str) -> String {

	if From.is_empty() {
		return Text.to_string();
	}

	let Lower = Text.to_ascii_lowercase();

	let Needle = From.to_ascii_lowercase();

	let mut Out = Builder::New();

	let mut At = 0usize;

	while At < Text.len() {
		if Lower[At..].starts_with(&Needle) {
			Out.Text(To);

			At += From.len();

			continue;
		}

		let Each = Text[At..].chars().next().unwrap_or('\0');

		Out.Char(Each);

		At += Each.len_utf8();
	}

	Out.Finish()
}
