//! # Projective::Render::Render_Cells: the one table writer
//!
//! ## Contract
//!
//! - `Fn(Element, Title, Revision, Headers, Rows) -> String` MUST render one
//!   projection from typed cells: a header, a Markdown table, and a content
//!   digest.
//! - `MUST` align all-numeric columns right, render JSON array/object cells as
//!   inline code and keep prose plain with Markdown escaping.
//!
//! ## Limits
//!
//! - No file I/O; the caller owns writing and gating.

/// Render one projection from typed cells: a header, a Markdown table, and a
/// content digest.
pub fn Fn(
	Element:&str,

	Title:&str,

	Revision:&str,

	Headers:&[&str],

	Rows:&[Vec<super::Cell::Enum>],
) -> String {

	let mut Table = Hosted::Markdown::Table::Table::Struct::New(Headers);

	// A column whose cells are all numbers is right-aligned; every other
	// column is left-aligned. GitHub reads the alignment from the separator.
	let Align:Vec<&str> = Headers
		.iter()
		.enumerate()
		.map(|(Index, _)| {
			let mut Numeric = false;

			match (!Rows.is_empty()
				&& Rows.iter().all(|Row| {
					let Cell = Row
						.get(Index)
						.map(|Each| super::Text::Cell_Text::Fn(Each).trim())
						.unwrap_or("");

					if Cell.is_empty() || Cell == "-" {
						return true;
					}

					let Number = Cell.parse::<f64>().is_ok();

					Numeric |= Number;

					Number
				}))

				&& Numeric
			{
				true => "---:",

				false => "---",
			}
		})
		.collect();

	Table = Table.Align(&Align);

	for Row in Rows {
		Table = Table.Row(&{
			let Eliminated:Vec<String> = Row
				.iter()
				.enumerate()
				.map(|(Index, Each)| {
					let Raw = super::Text::Cell_Text::Fn(Each);

					// A cell is one line: collapse embedded whitespace (a
					// multi-line expression in the pinned source carried CRLF
					// and tabs into the table and broke every row it touched).
					let Flat:String =
						Raw.split_whitespace().collect::<Vec<_>>().join(" ");

					if Flat.is_empty() {
						return String::from("-");
					}

					// The `When` and `Key` columns are expressions: broken at
					// `(` and `,` (and `|` for a chord) and indented per
					// nesting level, then rendered as inline code with `<br>`
					// line breaks and `&nbsp;` indentation (GitHub-safe). They
					// read the raw text so source line breaks and `//` comments
					// survive.
					let Column = Headers.get(Index).copied();

					if Column == Some("When") || Column == Some("Key") {
						return (match Column {
							Some("Key") => super::Text::Key_Lines::Fn(Raw),

							_ => super::Text::When_Lines::Fn(Raw),
						})
						.iter()
						.map(|(Level, Line)| {
							// A chord's continuation (`| ...`) sits one
							// tab deeper than the part it continues.
							let Depth = match Column == Some("Key")

								&& Line.starts_with('|')

							{
								true => *Level + 1,

								false => *Level,
							};

							let Pad = "&nbsp;".repeat(Depth * 4);

							format!(
								"{Pad}{}",

								Hosted::Markdown::Inline::InlineCode::Fn(
									&Line.replace('|', "\\|")
								)
							)
						})
						.collect::<Vec<_>>()
						.join("<br>");
					}

					// A code-like cell (an identifier, path, expression or
					// scalar) is rendered as inline code so GitHub shows it in
					// monospace; prose stays plain. A typed JSON array/object
					// is code by its type, spaces or not.
					let Code_Cell = match Each {
						super::Cell::Enum::Code(_) => true,

						super::Cell::Enum::Auto(_) => {
							super::Text::Is_Code::Fn(&Flat)
						},
					};

					let Escaped = Flat.replace('|', "\\|");

					match Code_Cell {
						true => {
							Escaped
								.split("<br>")
								.map(Hosted::Markdown::Inline::InlineCode::Fn)
								.collect::<Vec<_>>()
								.join("<br>")
						},

						false => super::Text::Plain::Fn(&Flat),
					}
				})
				.collect();

			Eliminated
		});
	}

	let Body = Table.Text();

	// Emit, then format: the shared table formatter runs after rendering so a
	// generated projection is aligned by construction.
	let Body = Hosted::Markdown::Table::Format::Fn(&Body);

	let Digest = Hex(&sha2::Sha256::digest(Body.as_bytes()));

	let mut Out = Hosted::Text::Builder::Struct::New();

	Out.Text(&Hosted::Provenance::Markdown::Fn("Model from Knowledge.redb"))
		.Text("\n\n# ")
		.Text(Element)
		.Text(" - ")
		.Text(Title)
		.Text("\n\nrevision: `")
		.Text(Revision)
		.Text("`\n\ndigest: `")
		.Text(&Digest)
		.Text("`\n\n")
		.Text(&Body);

	Out.Finish()
}

use Hosted::Hex::Fn as Hex;

use sha2::Digest as _;
