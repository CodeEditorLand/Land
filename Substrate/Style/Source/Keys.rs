//! # Style::Keys: sort the keys of object-like literals
//!
//! ## Contract
//!
//! - `Is_Script(Path:&Path) -> bool`: whether the path has a script extension
//!   (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//! - `Transform_TypeScript(Source:&str, Path:&Path) -> String`: the sorted
//!   text, or the source unchanged when it does not parse.
//! - `MUST` replace only the entry spans; every separator (comma, blank line,
//!   indentation) stays in its slot (mechanism: `Rewrite_Container`).
//! - `MUST` leave a container alone with fewer than two entries, and a TS
//!   object with a spread or computed key (mechanism: `Entries.len() >= 2`,
//!   `Valid`).
//!
//! ## Limits
//!
//! - Does not normalise spacing or indentation; Prettier and the emitters own
//!   that.
//! - Attaches only leading comment-only lines and a same-line trailing comment
//!   to an entry.
//!
//! Cohesive mechanism: `Entry`, `Container`, `Sort` and `Rewrite_Range` are
//! shared by the TypeScript sort here and the Rust `json!` sort in
//! `Maintain`, so both keep the same slot-preserving rewrite.
//!
//! Because: a literal map is read by key, so its order is noise a reader pays
//! for on every edit.

use std::path::Path;

/// One `key: value` entry: its byte range in the source and its sort key.
pub struct Entry {

	/// The first byte of the entry.
	pub Start:usize,

	/// The byte after the entry.
	pub End:usize,

	/// The key text the entry is sorted by.
	pub Key:String,
}

/// One object-like container: its entries in source order.
pub struct Container {

	/// The container's entries, in source order.
	pub Entries:Vec<Entry>,
}

/// Whether the path is a script this pass reads.
pub fn Is_Script(Path:&Path) -> bool {

	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
			true
		},

		_ => false,
	}
}

/// Sort the keys of one script source.
pub fn Transform_TypeScript(Source:&str, Path:&Path) -> String {

	let Language = match Language(Path) {
		Some(Each) => Each,

		None => return Source.to_string(),
	};

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(&Allocator, Source, Language).parse();

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return Source.to_string(),
	}

	let mut Collector = Script_Collector { Source, Containers:Vec::new() };

	oxc_ast_visit::Visit::visit_program(&mut Collector, &Parsed.program);

	let Comments:Vec<(usize, usize)> = Parsed
		.program
		.comments
		.iter()
		.map(|Each| (Each.span.start as usize, Each.span.end as usize))
		.collect();

	Sort(Source, &Comments, Collector.Containers)
}

/// The key text of a string literal token, without its quotes.
pub fn Literal_Key(Text:&str) -> Option<String> {

	let Trimmed = Text.trim_start_matches(['r', '#']);

	let Inner = Trimmed.strip_prefix('"')?.strip_suffix('"')?;

	Some(Inner.to_string())
}

/// The script AST walk: object literals whose properties are all static.
struct Script_Collector<'a> {

	Source:&'a str,

	Containers:Vec<Container>,
}

impl<'a> oxc_ast_visit::Visit<'a> for Script_Collector<'a> {

	/// Collect one object literal whose properties are all static keys, then
	/// walk its children.
	fn visit_object_expression(
		&mut self,

		Node:&oxc_ast::ast::ObjectExpression<'a>,
	) {
		if Node.properties.len() >= 2 {
			let mut Entries:Vec<Entry> = Vec::new();

			let mut Valid = true;

			for Each in &Node.properties {
				let Property = match Each {
					oxc_ast::ast::ObjectPropertyKind::ObjectProperty(Each) => {
						Each
					},

					_ => {
						Valid = false;

						break;
					},
				};

				let Key = match &Property.key {
					oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.to_string()
					},

					oxc_ast::ast::PropertyKey::StaticStringLiteral(Text) => {
						Text.value.as_str().unwrap_or("").to_string()
					},

					oxc_ast::ast::PropertyKey::StaticNumericLiteral(Number) => {
						Number.value.to_string()
					},

					_ => {
						Valid = false;

						break;
					},
				};

				Entries.push(Entry {
					End:Property.span.end as usize,

					Key,

					Start:Property.span.start as usize,
				});
			}

			match Valid && Entries.len() >= 2 {
				true => self.Containers.push(Container { Entries }),

				false => {},
			}
		}

		oxc_ast_visit::walk::walk_object_expression(self, Node);
	}
}

/// Extend each entry over the comments the parser attached to it: the
/// comment-only lines directly above it (leading) and a same-line comment
/// after it (trailing), so comments travel with the key they document.
fn Attach_Comments(
	Source:&str,

	Comments:&[(usize, usize)],

	Entries:&mut [Entry],
) {

	let Count = Entries.len();

	for Index in 0..Count {
		let Floor = match Index {
			0 => 0,

			_ => Entries[Index - 1].End,
		};

		let mut Start = Entries[Index].Start;

		loop {
			let mut Found:Option<usize> = None;

			for (Begin, End) in Comments {
				match *End > Start || *Begin < Floor {
					true => continue,

					false => {},
				}

				let Gap = Source.get(*End..Start).unwrap_or("");

				match (Gap.chars().all(|Each| Each.is_whitespace())
					&& Gap.matches('\n').count() <= 1)

					&& Own_Line(Source, *Begin)

				{
					true => Found = Some(*Begin),

					false => {},
				}
			}

			match Found {
				Some(New) => Start = New,

				None => break,
			}
		}

		Entries[Index].Start = Start;

		let End = Entries[Index].End;

		for (Begin, Finish) in Comments {
			match *Begin < End {
				true => continue,

				false => {},
			}

			match Source
				.get(End..*Begin)
				.unwrap_or("")
				.chars()
				.all(|Each| Each == ',' || Each == ' ' || Each == '\t')

			{
				true => {
					Entries[Index].End = *Finish;

					break;
				},

				false => {},
			}
		}
	}
}

/// Whether only whitespace precedes a comment on its line.
pub fn Own_Line(Source:&str, At:usize) -> bool {

	let Head = Source.get(..At).unwrap_or("");

	match Head.rfind('\n') {
		Some(Index) => Head[Index + 1..].trim().is_empty(),

		None => Head.trim().is_empty(),
	}
}

/// Sort every collected container, nested ones included.
pub fn Sort(
	Source:&str,

	Comments:&[(usize, usize)],

	mut Containers:Vec<Container>,
) -> String {

	for Each in &mut Containers {
		Attach_Comments(Source, Comments, &mut Each.Entries);
	}

	Containers.retain(|Each| Each.Entries.len() >= 2);

	Containers.sort_by_key(|Each| Each.Entries[0].Start);

	match Containers.is_empty() {
		true => Source.to_string(),

		false => Rewrite_Range(Source, 0, Source.len(), &Containers),
	}
}

/// Rewrite one range of the source, handling containers at this level.
fn Rewrite_Range(
	Source:&str,

	Start:usize,

	End:usize,

	All:&[Container],
) -> String {

	let Range = Source.get(Start..End).unwrap_or("");

	let mut Cursor = Start;

	let mut Edits:Vec<(usize, usize, String)> = Vec::new();

	for Each in All {
		let First = Each.Entries[0].Start;

		let Last = Each.Entries[Each.Entries.len() - 1].End;

		match First < Start || Last > End || First < Cursor {
			true => continue,

			false => {},
		}

		Edits.push((
			First - Start,

			Last - Start,

			Rewrite_Container(Source, Each, All),
		));

		Cursor = Last;
	}

	Hosted::Text::Splice::Fn(Range, &Edits)
		.unwrap_or_else(|_| Range.to_string())
}

/// Rewrite one container: recursively rewrite each entry, then reorder the
/// entry texts among the existing slots.
fn Rewrite_Container(
	Source:&str,

	Container:&Container,

	All:&[Container],
) -> String {

	let Count = Container.Entries.len();

	let mut Texts:Vec<(String, String)> = Vec::with_capacity(Count);

	for Each in &Container.Entries {
		let Text = Rewrite_Range(Source, Each.Start, Each.End, All);

		Texts.push((Each.Key.clone(), Text));
	}

	let mut Order:Vec<usize> = (0..Count).collect();

	Order.sort_by(|Left, Right| Texts[*Left].0.cmp(&Texts[*Right].0));

	let mut Out = Hosted::Text::Builder::New();

	for Slot in 0..Count {
		Out.Text(&Texts[Order[Slot]].1);

		match Slot + 1 < Count {
			true => {
				Out.Text(
					Source
						.get(
							Container.Entries[Slot].End
								..Container.Entries[Slot + 1].Start,
						)
						.unwrap_or(""),
				);
			},

			false => {},
		}
	}

	Out.Finish()
}

/// The source type a path's extension names, or `None` for a non-script.
fn Language(Path:&Path) -> Option<oxc_span::SourceType> {

	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "mts" | "cts") => Some(oxc_span::SourceType::ts()),

		Some("tsx") => Some(oxc_span::SourceType::tsx()),

		Some("js" | "mjs" | "cjs") => Some(oxc_span::SourceType::unambiguous()),

		Some("jsx") => Some(oxc_span::SourceType::jsx()),

		_ => None,
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Sort the keys of a script source with a `.ts` test path.
	fn Script(Source:&str) -> String {
		Transform_TypeScript(Source, Path::new("Test.ts"))
	}

	/// A flat TypeScript object is sorted by key.
	#[test]
	fn SortsTypeScriptObjectKeys() {
		assert_eq!(
			Script("const X = { b: 1, a: 2 };\n"),

			"const X = { a: 2, b: 1 };\n"
		);
	}

	/// A nested TypeScript object is sorted at both levels.
	#[test]
	fn SortsNestedTypeScriptObjectKeys() {
		assert_eq!(
			Script("const X = { b: { y: 1, x: 2 }, a: 3 };\n"),

			"const X = { a: 3, b: { x: 2, y: 1 } };\n"
		);
	}

	/// A TypeScript object with a spread property is left alone.
	#[test]
	fn KeepsSpreadObjectAlone() {
		let Source = "const X = { b: 1, ...Y };\n";

		assert_eq!(Script(Source), Source);
	}
}
