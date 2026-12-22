//! # Projective::Render: the shared projection renderer
//!
//! ## Contract
//!
//! - `Render` MUST emit the provenance banner, the title, revision and a
//!   Markdown table with deterministic bytes.
//! - `Table` MUST fill each column template from the row; a JSON array/object
//!   cell is code, other cells are auto.
//! - `Plan`/`Column` MUST be the only projection shape; `Render_Cells` MUST be
//!   the one table writer.
//!
//! ## Limits
//!
//! - Rendering only; domain projections and their row readers stay in their
//!   owners.
//! - No file I/O here; `File::Write`/`Gate` own that.

use Hosted::Hex::Fn as Hex;

use sha2::Digest as _;

use Tabular::Descriptor::Descriptor;

/// Render one family's rows as a table using the family's field list and title.
pub fn Family(
	Element:&str,

	Revision:&str,

	Family:&Descriptor,

	Rows:&[serde_json::Value],
) -> String {

	let Headers:Vec<&str> = Family.Field.to_vec();

	let Table:Vec<Vec<Cell>> = Rows
		.iter()
		.map(|Row| {
			Family.Field.iter().map(|Field| Cell_Of(Row, Field)).collect()
		})
		.collect();

	Render_Cells(Element, Family.Title, Revision, &Headers, &Table)
}

/// One table cell before rendering: its text and whether it is known to be
/// code. The data's own type decides: a JSON array or object is code even
/// when its strings carry spaces; everything else falls back to the
/// text-shape rule (`Is_Code`).
pub enum Cell {

	/// Decide from the text: a whitespace-free scalar is code, prose is plain.
	Auto(String),

	/// Inline code regardless of whitespace: a JSON array or object.
	Code(String),
}

/// Render one projection: a header, a Markdown table, and a content digest.
pub fn Render(
	Element:&str,

	Title:&str,

	Revision:&str,

	Headers:&[&str],

	Rows:&[Vec<String>],
) -> String {

	let Cells:Vec<Vec<Cell>> = Rows
		.iter()
		.map(|Row| Row.iter().cloned().map(Cell::Auto).collect())
		.collect();

	Render_Cells(Element, Title, Revision, Headers, &Cells)
}

/// Render one projection from typed cells: a header, a Markdown table, and a
/// content digest.
pub fn Render_Cells(
	Element:&str,

	Title:&str,

	Revision:&str,

	Headers:&[&str],

	Rows:&[Vec<Cell>],
) -> String {

	let mut Table = Hosted::Markdown::Table::New(Headers);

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
						.map(|Each| Cell_Text(Each).trim())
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
					let Raw = Cell_Text(Each);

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
							Some("Key") => Key_Lines(Raw),

							_ => When_Lines(Raw),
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

								Hosted::Markdown::InlineCode::Fn(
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
						Cell::Code(_) => true,

						Cell::Auto(_) => Is_Code(&Flat),
					};

					let Escaped = Flat.replace('|', "\\|");

					match Code_Cell {
						true => {
							Escaped
								.split("<br>")
								.map(Hosted::Markdown::InlineCode::Fn)
								.collect::<Vec<_>>()
								.join("<br>")
						},

						false => Plain(&Flat),
					}
				})
				.collect();

			Eliminated
		});
	}

	let Body = Table.Text();

	// Emit, then format: the shared table formatter runs after rendering so a
	// generated projection is aligned by construction.
	let Body = Hosted::Markdown::Format::Fn(&Body);

	let Digest = Hex(&sha2::Sha256::digest(Body.as_bytes()));

	let mut Out = Hosted::Text::Builder::New();

	Out.Text(&Hosted::Provenance::Markdown("Model from Knowledge.redb"))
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

/// The text of one cell before rendering.
fn Cell_Text(Cell:&Cell) -> &str {

	match Cell {
		Cell::Auto(Text) | Cell::Code(Text) => Text,
	}
}

/// Escape one prose cell for a Markdown table: `<` becomes an entity (a
/// placeholder like `<X>` must render, not vanish as a tag), a real entity
/// reference is neutralised, Markdown inline punctuation is backslash-escaped,
/// and `|` is escaped for the table cell boundary. Bare `&&` stays readable.
fn Plain(Text:&str) -> String {

	let mut Out = Hosted::Text::Builder::New();

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		match Each {
			'&' => {
				let mut Look = Chars.clone();

				if if Look.peek() == Some(&'#') {
					Look.next();

					let mut Digits = 0;

					while Look.peek().is_some_and(|Next| Next.is_ascii_digit())

					{
						Look.next();

						Digits += 1;
					}

					Digits > 0 && Look.peek() == Some(&';')
				} else {
					let mut Letters = 0;

					while Look
						.peek()
						.is_some_and(|Next| Next.is_ascii_alphanumeric())

					{
						Look.next();

						Letters += 1;
					}

					Letters > 0 && Look.peek() == Some(&';')
				} {
					Out.Text("&amp;");
				} else {
					Out.Char('&');
				}
			},

			'<' => {
				Out.Text("&lt;");
			},

			'|' => {
				Out.Text("\\|");
			},

			'\\' => {
				Out.Text("\\\\");
			},

			'*' | '`' | '~' => {
				Out.Char('\\');

				Out.Char(Each);
			},

			_ => {
				Out.Char(Each);
			},
		}
	}

	Out.Finish()
}

/// Break one `When` expression into `(level, text)` lines: after each `(` the
/// next part starts a new line one level deeper; after each `,` the next part
/// starts a new line at the current level; a `)` closes at the parent level.
/// Quoted text is copied verbatim; a `//` comment runs to the end of its line
/// unsplit; a source line break starts a new line at the current level.
fn When_Lines(Text:&str) -> Vec<(usize, String)> {

	Expression_Lines(Text, false)
}

/// Break one `Key` expression into `(level, text)` lines: the `When` rules,
/// plus a chord's `|` starts a new line at the current level so each key
/// part sits on its own indented line.
fn Key_Lines(Text:&str) -> Vec<(usize, String)> { Expression_Lines(Text, true) }

/// The expression line breaker behind `When_Lines` and `Key_Lines`.
fn Expression_Lines(Text:&str, Break_Pipe:bool) -> Vec<(usize, String)> {

	let mut Lines:Vec<(usize, String)> = Vec::new();

	let mut Level = 0usize;

	let mut Current = String::new();

	let mut Quote:Option<char> = None;

	let mut Escaped = false;

	let mut Comment = false;

	let Flush =
		|Lines:&mut Vec<(usize, String)>, Level:usize, Current:&mut String| {
			let Trim = Current.trim().to_string();

			if !Trim.is_empty() {
				Lines.push((Level, Trim));
			}

			Current.clear();
		};

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		if Each == '\r' {
			continue;
		}

		if Each == '\n' {
			Comment = false;

			Flush(&mut Lines, Level, &mut Current);

			continue;
		}

		if Comment {
			Current.push(Each);

			continue;
		}

		if let Some(Open) = Quote {
			Current.push(Each);

			if Escaped {
				Escaped = false;
			} else if Each == '\\' {
				Escaped = true;
			} else if Each == Open {
				Quote = None;
			}

			continue;
		}

		if Each == '/' && Chars.peek() == Some(&'/') {
			Comment = true;

			Current.push('/');

			Current.push(Chars.next().unwrap_or('/'));

			continue;
		}

		match Each {
			'\'' | '"' | '`' => {
				Quote = Some(Each);

				Current.push(Each);
			},

			'(' => {
				Current.push('(');

				// An empty argument list stays inline: `negate()`.
				let mut Look = Chars.clone();

				while Look.peek().is_some_and(|Next| Next.is_whitespace()) {
					Look.next();
				}

				if Look.peek() == Some(&')') {
					Chars = Look;

					Chars.next();

					Current.push(')');
				} else {
					Flush(&mut Lines, Level, &mut Current);

					Level += 1;
				}
			},

			',' => {
				Current.push(',');

				Flush(&mut Lines, Level, &mut Current);
			},

			'|' if Break_Pipe => {
				Flush(&mut Lines, Level, &mut Current);

				Current.push('|');
			},

			')' => {
				Flush(&mut Lines, Level, &mut Current);

				Level = Level.saturating_sub(1);

				Current.push(')');
			},

			_ => Current.push(Each),
		}
	}

	Flush(&mut Lines, Level, &mut Current);

	Lines
}

/// Whether one flat cell is code-like from its text alone: an identifier,
/// path, expression or scalar with no whitespace, and not a bare number or
/// dash. A JSON array or object is code by its type (`Cell::Code`), never by
/// parsing its rendered text.
fn Is_Code(Text:&str) -> bool {

	!Text.chars().any(char::is_whitespace)

		&& !Text
			.chars()
			.all(|Each| Each.is_ascii_digit() || Each == '.' || Each == '-')
}

/// One column of a projection: the header and a template with `{Field}`
/// placeholders.
pub struct Column<'a> {

	pub Header:&'a str,

	pub Template:&'a str,
}

/// A projection plan: what an owner declares; `Table` assembles the table from
/// it.
///
/// The owner names its columns and templates (domain knowledge stays with the
/// owner); this module owns rendering, digesting and gating.
pub struct Plan<'a> {

	pub Element:&'a str,

	pub Title:&'a str,

	/// The destination the projection is rendered for (`app`, `headless`,
	/// `inspection`, `revision`), or empty when destination-neutral.
	pub Destination:&'a str,

	/// The selection (`Composition+Host`) the projection was rendered
	/// under, or empty when selection-neutral.
	pub Selection:&'a str,

	pub Columns:&'a [Column<'a>],
}

/// Render one declared family's table from its descriptor: headers are the
/// family's field names and the title is the family's `Title`.

pub fn Table(Plan:&Plan, Revision:&str, Rows:&[serde_json::Value]) -> String {

	let Headers:Vec<&str> =
		Plan.Columns.iter().map(|Each| Each.Header).collect();

	let Table:Vec<Vec<Cell>> = Rows
		.iter()
		.map(|Row| {
			Plan.Columns.iter().map(|Each| Fill(Each.Template, Row)).collect()
		})
		.collect();

	Render_Cells(Plan.Element, Plan.Title, Revision, &Headers, &Table)
}

/// Substitute `{Field}` placeholders from one record value; a missing or null
/// field is `-`. A substituted JSON array or object makes the cell code.
fn Fill(Template:&str, Row:&serde_json::Value) -> Cell {

	let mut Out = Hosted::Text::Builder::New();

	let mut Code = false;

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		Out.Text(&Rest[..Open]);

		let After = &Rest[Open + 1..];

		let Close = S!(Let_Some(After.find('}'), Close, {
			Out.Text(&Rest[Open..]);

			return Cell::Auto(Out.Finish());
		}));

		let Field = &After[..Close];

		if matches!(
			Row.get(Field),

			Some(serde_json::Value::Array(_))
				| Some(serde_json::Value::Object(_))
		) {
			Code = true;
		}

		Out.Text(&Value_Of(Row, Field));

		Rest = &After[Close + 1..];
	}

	Out.Text(Rest);

	match Code {
		true => Cell::Code(Out.Finish()),

		false => Cell::Auto(Out.Finish()),
	}
}

/// One field of a record value as a typed cell: a JSON array or object is
/// code by its type (its strings may carry spaces); every other value is
/// decided from its text.
pub fn Cell_Of(Row:&serde_json::Value, Field:&str) -> Cell {

	match Row.get(Field) {
		Some(serde_json::Value::Array(_))

		| Some(serde_json::Value::Object(_)) => Cell::Code(Value_Of(Row, Field)),

		_ => Cell::Auto(Value_Of(Row, Field)),
	}
}

/// One field of a record value as text.
fn Value_Of(Row:&serde_json::Value, Field:&str) -> String {

	match Row.get(Field) {
		Some(serde_json::Value::String(Each)) => Each.clone(),

		Some(serde_json::Value::Number(Each)) => Each.to_string(),

		Some(serde_json::Value::Bool(Each)) => Each.to_string(),

		Some(serde_json::Value::Null) | None => String::from("-"),

		Some(Other) => Other.to_string(),
	}
}
