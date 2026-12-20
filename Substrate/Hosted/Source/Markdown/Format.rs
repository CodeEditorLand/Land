//! # Hosted::Markdown::Format: normalise the tables of one Markdown text
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> String`: rewrite every pipe table to its column widths
//!   with the delimiter row rebuilt, and every `<table>` block one element per
//!   line; text without a table comes back unchanged.
//! - `MUST` pad every cell to the widest cell in its column, never narrower
//!   than three dashes, and keep the author's alignment colons (mechanism:
//!   `Reflow`, `Ruler`).
//! - `MUST` treat a bar behind a backslash or inside a code span as part of the
//!   cell (mechanism: `Cells`).
//! - `MUST` leave a ragged row (cell count differs from the header) as authored
//!   (mechanism: `Row.len() != Marker.len()`).
//! - `MUST` keep every character reference as written and emit only the em quad
//!   as `&#x2001;` (mechanism: `Emit`).
//!
//! ## Limits
//!
//! - Does not touch prose outside a table.
//! - Does not reflow a `<table>` block with no closing `</table>`; the scan
//!   stops at the end of the text.
//! - Does not read or write files; the emitter writes the result.
//!
//! Because: a generator that emits Markdown tables calls this after rendering,
//! so its output is aligned by construction and the formatter never has to
//! rewrite the same file again on the next run.

use super::Align;

/// Normalise every table of one Markdown text.
pub fn Fn(Text:&str) -> String { Table(Text) }

/// The text with every pipe table aligned and every markup table rendered.
fn Table(Text:&str) -> String { Blocks(&Pipes(Text)) }

//=============================================================================//
// Pipe tables
//=============================================================================//

/// The text with every pipe table padded and its delimiter rows rebuilt.
fn Pipes(Text:&str) -> String {

	let Lines:Vec<&str> = Text.split('\n').collect();

	let mut Out:Vec<String> = Vec::new();

	let mut At = 0usize;

	while At < Lines.len() {
		if At + 1 >= Lines.len() {
			Out.push(Lines[At].to_string());

			At += 1;

			continue;
		}

		let Header = Cells(Lines[At]);

		let Marker = Marks(Lines[At + 1]);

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

		let mut Rows:Vec<Vec<String>> = vec![Header];

		let mut Stop = At + 2;

		while Stop < Lines.len() {
			let Some(Row) = Cells(Lines[Stop]) else {
				break;
			};

			if Row.len() != Marker.len() {
				break;
			}

			Rows.push(Row);

			Stop += 1;
		}

		Out.extend(Reflow(&Rows, &Marker));

		At = Stop;
	}

	Out.join("\n")
}

/// The lines one pipe table renders as.
fn Reflow(Rows:&[Vec<String>], Marker:&[Align]) -> Vec<String> {

	let mut Widths:Vec<usize> = vec![3; Marker.len()];

	for Row in Rows {
		for (Index, Cell) in Row.iter().enumerate() {
			let Wide = Cell.chars().count();

			if Wide > Widths[Index] {
				Widths[Index] = Wide;
			}
		}
	}

	let mut Lines:Vec<String> = Vec::new();

	Lines.push(Pad(&Rows[0], &Widths));

	Lines.push(Ruler(Marker, &Widths));

	for Row in Rows.iter().skip(1) {
		Lines.push(Pad(Row, &Widths));
	}

	Lines
}

/// One row, every cell padded to its column's width.
fn Pad(Row:&[String], Widths:&[usize]) -> String { super::Row(Row, Widths) }

/// The delimiter row, rebuilt at each column's width.
fn Ruler(Marker:&[Align], Widths:&[usize]) -> String {

	super::Rule(Marker, Widths)
}

/// The cells of one row, or none when the line holds no separator.
///
/// A bar behind a backslash and a bar inside a code span are both part of
/// the cell, which is why the scan tracks the backtick run that opened the
/// span: a table row about shell pipelines is otherwise split in the wrong
/// place and silently rewritten.
fn Cells(Line:&str) -> Option<Vec<String>> {

	let Chars:Vec<char> = Line.chars().collect();

	let mut Found:Vec<String> = Vec::new();

	let mut Cell = String::new();

	let mut Bars = 0usize;

	let mut Fence = 0usize;

	let mut At = 0usize;

	while At < Chars.len() {
		let Each = Chars[At];

		if Each == '\\' && At + 1 < Chars.len() && Chars[At + 1] == '|' {
			Cell.push('\\');

			Cell.push('|');

			At += 2;

			continue;
		}

		if Each == '`' {
			let mut Run = 0usize;

			while At + Run < Chars.len() && Chars[At + Run] == '`' {
				Run += 1;
			}

			match Fence {
				0 => Fence = Run,

				_ => {
					match Run == Fence {
						true => Fence = 0,

						false => {},
					}
				},
			}

			for _ in 0..Run {
				Cell.push('`');
			}

			At += Run;

			continue;
		}

		if Each == '|' && Fence == 0 {
			Found.push(Cell.trim().to_string());

			Cell.clear();

			Bars += 1;

			At += 1;

			continue;
		}

		Cell.push(Each);

		At += 1;
	}

	Found.push(Cell.trim().to_string());

	if Bars == 0 {
		return None;
	}

	if !Found.is_empty()

		&& Found[0].is_empty()

		&& Line.trim_start().starts_with('|')

	{
		Found.remove(0);
	}

	if !Found.is_empty()

		&& Found[Found.len() - 1].is_empty()

		&& Line.trim_end().ends_with('|')

	{
		Found.pop();
	}

	Some(Found)
}

/// The alignment each cell of a delimiter row states, or none when the line
/// is not a delimiter row.
fn Marks(Line:&str) -> Option<Vec<Align>> {

	let Found = Cells(Line)?;

	if Found.is_empty() {
		return None;
	}

	let mut Out:Vec<Align> = Vec::new();

	for Each in &Found {
		let Mark = Each.as_str();

		let Left = Mark.starts_with(':');

		let Right = Mark.ends_with(':');

		let Body = Mark.trim_matches(':');

		if Body.is_empty() || !Body.chars().all(|Each| Each == '-') {
			return None;
		}

		Out.push(match (Left, Right) {
			(true, true) => Align::Center,

			(true, false) => Align::Left,

			(false, true) => Align::Right,

			(false, false) => Align::Plain,
		});
	}

	Some(Out)
}

//=============================================================================//
// Markup tables
//=============================================================================//

/// The em quad a table uses as a spacer, and the entity it is written as.
const Quad:&str = "\u{2001}";

/// The entity the em quad is written back as.
const Entity:&str = "&#x2001;";

/// The double quote byte, spelled numerically so no bare quote is written.
const Double:u8 = 0x22;

/// The single quote byte, spelled numerically so no bare quote is written.
const Single:u8 = 0x27;

/// The text with every `<table>` block re-rendered.
fn Blocks(Text:&str) -> String {

	let mut Out = crate::Text::Builder::New();

	let mut At = 0usize;

	while let Some(Start) = Find(Text, At, "<table") {
		let After = Start + 6;

		let Named = match Text[After..].chars().next() {
			Some(Each) => !(Each.is_alphanumeric() || Each == '_'),

			None => true,
		};

		if !Named {
			Out.Text(&Text[At..After]);

			At = After;

			continue;
		}

		let Stop = match Find(Text, After, "</table>") {
			Some(End) => End + "</table>".len(),

			None => break,
		};

		Out.Text(&Text[At..Start]);

		match Parse(&Text[Start..Stop]) {
			Some(Root) => {
				Out.Text(&crate::Line::Join(&Render(&Root, 0)));
			},

			None => {
				Out.Text(&Text[Start..Stop]);
			},
		}

		At = Stop;
	}

	Out.Text(&Text[At..]);

	Out.Finish()
}

/// The first position of `Pattern` at or after `From`.
fn Find(Text:&str, From:usize, Pattern:&str) -> Option<usize> {

	Text[From..].find(Pattern).map(|At| From + At)
}

/// One element or text node of a markup table.
struct Node {

	/// The lowercased element name, or empty for a text node.
	Name:String,

	/// The element's attributes as `(key, value)` pairs, in source order.
	Attrs:Vec<(String, String)>,

	/// True when the element closes in place and has no children.
	SelfClosing:bool,

	/// The element's child nodes, in source order.
	Children:Vec<Node>,

	/// The node's text, when it is a text node.
	Text:Option<String>,
}

/// The tree one `<table>` block parses into, or none when it has no root.
fn Parse(Source:&str) -> Option<Node> {

	let mut Root:Option<Node> = None;

	let mut Stack:Vec<Node> = Vec::new();

	let mut At = 0usize;

	while At < Source.len() {
		if !Source[At..].starts_with('<') {
			let End = match Source[At..].find('<') {
				Some(End) => At + End,

				None => Source.len(),
			};

			let Text = Source[At..End].to_string();

			Append(&mut Root, &mut Stack, Literal(Text));

			At = End;

			continue;
		}

		if Source[At..].starts_with("<!--") {
			At = match Source[At..].find("-->") {
				Some(End) => At + End + 3,

				None => Source.len(),
			};

			continue;
		}

		if Source[At..].starts_with("<!") || Source[At..].starts_with("<?") {
			At = match Source[At..].find('>') {
				Some(End) => At + End + 1,

				None => Source.len(),
			};

			continue;
		}

		let Some(Stop) = End(Source, At) else {
			break;
		};

		if Source[At..].starts_with("</") {
			let Name = Source[At + 2..Stop].trim().to_ascii_lowercase();

			let Matches = match Stack.last() {
				Some(Top) => Top.Name == Name,

				None => false,
			};

			if Matches {
				Shut(&mut Root, &mut Stack);
			}

			At = Stop + 1;

			continue;
		}

		let Opened = Element(&Source[At + 1..Stop]);

		Append(&mut Root, &mut Stack, Opened);

		At = Stop + 1;
	}

	Root
}

/// One text node.
fn Literal(Text:String) -> Node {

	Node {
		Attrs:Vec::new(),

		Children:Vec::new(),

		Name:String::new(),

		SelfClosing:false,

		Text:Some(Text),
	}
}

/// The index of the `>` that ends the tag opening at `At`.
///
/// Quotes are tracked because a `>` inside an attribute value is legal
/// markup and is not the end of the tag.
fn End(Source:&str, At:usize) -> Option<usize> {

	let Bytes = Source.as_bytes();

	let mut At = At;

	let mut Quote = 0u8;

	while At < Bytes.len() {
		let Each = Bytes[At];

		if Quote == 0 {
			if Each == Double || Each == Single {
				Quote = Each;
			} else if Each == b'>' {
				return Some(At);
			}
		} else if Each == Quote {
			Quote = 0;
		}

		At += 1;
	}

	None
}

/// The element one start tag opens.
fn Element(Body:&str) -> Node {

	let Bytes = Body.as_bytes();

	let mut At = 0usize;

	while At < Bytes.len()

		&& !Bytes[At].is_ascii_whitespace()

		&& Bytes[At] != b'/'
	{
		At += 1;
	}

	let Name = Body[..At].to_ascii_lowercase();

	let mut SelfClosing = false;

	let mut Attrs:Vec<(String, String)> = Vec::new();

	while At < Bytes.len() {
		let Each = Bytes[At];

		if Each.is_ascii_whitespace() {
			At += 1;

			continue;
		}

		if Each == b'/' {
			SelfClosing = true;

			At += 1;

			continue;
		}

		let Start = At;

		while At < Bytes.len()

			&& !Bytes[At].is_ascii_whitespace()

			&& Bytes[At] != b'='
			&& Bytes[At] != b'/'
		{
			At += 1;
		}

		let Key = Body[Start..At].to_ascii_lowercase();

		let mut Look = At;

		while Look < Bytes.len() && Bytes[Look].is_ascii_whitespace() {
			Look += 1;
		}

		let mut Value = String::new();

		if Look < Bytes.len() && Bytes[Look] == b'=' {
			At = Look + 1;

			while At < Bytes.len() && Bytes[At].is_ascii_whitespace() {
				At += 1;
			}

			if At < Bytes.len() && (Bytes[At] == Double || Bytes[At] == Single)

			{
				let Quote = Bytes[At];

				At += 1;

				let Start = At;

				while At < Bytes.len() && Bytes[At] != Quote {
					At += 1;
				}

				Value = Body[Start..At].to_string();

				At += 1;
			} else {
				let Start = At;

				while At < Bytes.len()

					&& !Bytes[At].is_ascii_whitespace()

					&& Bytes[At] != b'/'
				{
					At += 1;
				}

				Value = Body[Start..At].to_string();
			}
		}

		if Key.is_empty() {
			continue;
		}

		Attrs.push((Key, Value));
	}

	Node {
		Attrs,

		SelfClosing:SelfClosing || Void(&Name),

		Children:Vec::new(),

		Name,

		Text:None,
	}
}

/// Whether `Name` is an element that never has children.
fn Void(Name:&str) -> bool {

	const Tags:[&str; 14] = [
		"area", "base", "br", "col", "embed", "hr", "img", "input", "link",

		"meta", "param", "source", "track", "wbr",
	];

	Tags.contains(&Name)
}

/// Add one node to the tree the stack is building.
fn Append(Root:&mut Option<Node>, Stack:&mut Vec<Node>, Node:Node) {

	match Node.SelfClosing || Node.Text.is_some() {
		true => {
			match Stack.last_mut() {
				Some(Parent) => Parent.Children.push(Node),

				None => *Root = Some(Node),
			}
		},

		false => Stack.push(Node),
	}
}

/// Close the innermost open element, into its parent or into the root.
fn Shut(Root:&mut Option<Node>, Stack:&mut Vec<Node>) {

	let Some(Done) = Stack.pop() else {
		return;
	};

	match Stack.last_mut() {
		Some(Parent) => Parent.Children.push(Done),

		None => *Root = Some(Done),
	}
}

/// The lines one node renders as, one tab per level of depth.
fn Render(Node:&Node, Depth:usize) -> Vec<String> {

	let mut Lines:Vec<String> = Vec::new();

	let Indent = "\t".repeat(Depth);

	match &Node.Text {
		Some(Text) => {
			let Stripped = Strip(Text);

			if !Stripped.is_empty() {
				Lines.push(format!("{}{}", Indent, Emit(&Stripped)));
			}

			return Lines;
		},

		None => {},
	}

	match Node.SelfClosing {
		true => {
			Lines.push(format!(
				"{}{}",

				Indent,

				super::Tag(&Node.Name, &Node.Attrs, true)
			));

			return Lines;
		},

		false => {},
	}

	let Only = Node.Children.len() == 1 && Node.Children[0].Text.is_some();

	match Only {
		true => {
			let Child = Node.Children[0].Text.as_deref().unwrap_or("");

			let Stripped = Strip(Child);

			let Open = format!(
				"{}{}",

				Indent,

				super::Tag(&Node.Name, &Node.Attrs, false)
			);

			match Stripped.is_empty() {
				true => {
					Lines.push(Open);

					Lines.push(format!("{}</{}>", Indent, Node.Name));
				},

				false => {
					Lines.push(Open);

					Lines.push(format!("{}	{}", Indent, Emit(&Stripped)));

					Lines.push(format!("{}</{}>", Indent, Node.Name));
				},
			}
		},

		false => {
			Lines.push(format!(
				"{}{}",

				Indent,

				super::Tag(&Node.Name, &Node.Attrs, false)
			));

			for Each in &Node.Children {
				Lines.extend(Render(Each, Depth + 1));
			}

			Lines.push(format!("{}</{}>", Indent, Node.Name));
		},
	}

	Lines
}

/// One element's attributes, every value quoted, in source order.
fn Attributes(Attrs:&[(String, String)]) -> String { super::Attributes(Attrs) }

/// The text without the whitespace around it, keeping the em quad.
fn Strip(Text:&str) -> String {

	Text.trim_matches(|Each:char| Each.is_ascii_whitespace()).to_string()
}

/// The text with the em quad written as the entity the source carries.
fn Emit(Text:&str) -> String { Text.replace(Quad, Entity) }
