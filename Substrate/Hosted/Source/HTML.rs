//! # Hosted::HTML: HTML prose escaping and structured elements
//!
//! ## Contract
//!
//! - `Escape(<Text>) -> String`: `<` becomes `&lt;`; an `&` that starts an
//!   entity reference (`&#<digits>;` or `&<alphanumeric>;`) becomes `&amp;`,
//!   otherwise it stays `&`.
//! - `Tag(<Tag>, <Attrs>, <Children>) -> String`: renders one element with
//!   ordered attributes and raw child markup.
//! - `Attr(<Name>, <Value>) -> Attribute`: an attribute whose value is escaped
//!   through `Escape::HTML`.
//! - `Raw_Attr(<Name>, <Value>) -> Attribute`: an attribute whose value is
//!   already safe markup.
//! - `Class(<Value>) -> Attribute`: a raw `class` attribute.
//! - `Text(<Text>) -> String`: escaped text content through `Escape::HTML`.
//! - `Raw(<Text>) -> String`: trusted markup content.
//! - `Fragment(<Children>) -> String`: concatenates child markup in order.
//!
//! ## Limits
//!
//! - `Escape` covers only what Markdown prose needs: `<` and entity-leading
//!   `&`; other HTML syntax is left to the caller.
//! - Elements always close explicitly; no markup parsing or validation is
//!   performed.

/// Escapes `<` and entity-leading `&` in prose text.
pub fn Escape(Text:&str) -> String {

	let Chars:Vec<char> = Text.chars().collect();

	let mut Parts:Vec<String> = Vec::new();

	let mut At = 0usize;

	while At < Chars.len() {
		match Chars[At] {
			'&' => {
				if Entity_At(&Chars, At + 1) {
					Parts.push(String::from("&amp;"));
				} else {
					Parts.push(String::from("&"));
				}

				At += 1;
			},

			'<' => {
				Parts.push(String::from("&lt;"));

				At += 1;
			},

			Other => {
				Parts.push(Other.to_string());

				At += 1;
			},
		}
	}

	Parts.concat()
}

/// Whether `Chars[Start..]` is `#<digits>;` or `<alphanumeric>;`.
fn Entity_At(Chars:&[char], Start:usize) -> bool {

	let mut At = Start;

	if Chars.get(At) == Some(&'#') {
		At += 1;

		let Begin = At;

		while Chars.get(At).is_some_and(|Next| Next.is_ascii_digit()) {
			At += 1;
		}

		At > Begin && Chars.get(At) == Some(&';')
	} else {
		let Begin = At;

		while Chars.get(At).is_some_and(|Next| Next.is_ascii_alphanumeric()) {
			At += 1;
		}

		At > Begin && Chars.get(At) == Some(&';')
	}
}

/// One ordered element attribute.
pub struct Attribute {

	/// Attribute name.
	pub Name:String,

	/// Attribute value, already escaped or trusted raw markup.
	pub Value:String,
}

/// An attribute whose value is escaped through `Escape::HTML`.
pub fn Attr(Name:&str, Value:&str) -> Attribute {

	Attribute { Name:Name.to_string(), Value:crate::Escape::HTML::Fn(Value) }
}

/// An attribute whose value is already safe markup.
pub fn Raw_Attr(Name:&str, Value:&str) -> Attribute {

	Attribute { Name:Name.to_string(), Value:Value.to_string() }
}

/// A raw `class` attribute.
pub fn Class(Value:&str) -> Attribute { Raw_Attr("class", Value) }

/// Escaped text content through `Escape::HTML`.
pub fn Text(Text:&str) -> String { crate::Escape::HTML::Fn(Text) }

/// Trusted raw markup content.
pub fn Raw(Text:&str) -> String { Text.to_string() }

/// Concatenates child markup in order.
pub fn Fragment(Children:&[String]) -> String { Children.concat() }

/// Renders one element with ordered attributes and raw child markup.
pub fn Tag(Tag:&str, Attrs:&[Attribute], Children:&str) -> String {

	let mut Out = String::new();

	Out.push('<');

	Out.push_str(Tag);

	for Each in Attrs {
		Out.push(' ');

		Out.push_str(&Each.Name);

		Out.push_str("=\"");

		Out.push_str(&Each.Value);

		Out.push('"');
	}

	Out.push('>');

	Out.push_str(Children);

	Out.push_str("</");

	Out.push_str(Tag);

	Out.push('>');

	Out
}
