//! # Factory::Expand: authored token stream to expanded token stream
//!
//! ## What this is
//!
//! Lexes one authored Rust source string with `proc_macro2`, replaces every
//! lexeme macro call (`T!`, local lexemes, `Factory::T!`, ...) with the tokens
//! its lexicon expands to, resolves `Bind("key")` through a `Provider`, and
//! renders the result.
//!
//! ## Why it exists
//!
//! The proc-macro face and the optional build-time emitter share one expander.
//! It needs no syntax tree: a lexeme call is a token sequence, and the
//! expansion is another token sequence.
//!
//! ## What it refuses
//!
//! - Source that cannot be lexed: returned with the path.
//! - An unknown shape or atom, wrong arity, or malformed pipe: returned with
//!   the path and the lexicon's message.
//! - A `Bind` without a provider value: refused by key.

use bbtree::unsync::BBTreeMap;
use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};
use Lexicon::{
	Piece::{From_Group, To_Stream},
	Table::Table,
};

use crate::{
	Global,
	Provider::{Empty, Provider},
};

pub mod Bind;

/// Expand one authored source string into ordinary Rust source.
pub fn Fn(Source:&str, Local:&[Table], Path:&str) -> Result<String, String> {
	With(Source, Local, Path, &Empty)
}

/// Expand one authored source string with a build-time provider for `Bind`.
pub fn With(
	Source:&str,

	Local:&[Table],

	Path:&str,

	Provider:&dyn Provider,
) -> Result<String, String> {
	let Global_Table = Global::Fn()?;

	let mut Local_Map:BBTreeMap<String, Table> = BBTreeMap::new();

	for Each in Local {
		let Name = match &Each.Name {
			Some(Each) => Each.clone(),

			None => String::from("T"),
		};

		Local_Map.insert(Name, Global_Table.Merge(Each));
	}

	let Stream = Source
		.parse::<Stream>()
		.map_err(|Why| format!("{Path}: lex error: {Why}"))?;

	let mut Working = Stream;

	for _ in 0..16 {
		if !Has_Lexeme(&Working, &Local_Map) {
			break;
		}

		Working = Rewrite(Working, &Local_Map, &Global_Table, Path, Provider)?;
	}

	if Has_Lexeme(&Working, &Local_Map) {
		return Err(format!("{Path}: a lexeme call remains after expansion"));
	}

	Ok(Working.to_string())
}

/// Rewrite every lexeme call in a token stream.
fn Rewrite(
	Stream:Stream,

	Local:&BBTreeMap<String, Table>,

	Global:&Table,

	Path:&str,

	Provider:&dyn Provider,
) -> Result<Stream, String> {
	let Tokens:Vec<Pm_Tree> = Stream.into_iter().collect();

	let mut Output = Stream::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if let Some((Start, End, Name, Group)) = Call_At(&Tokens, Index, Local)
		{
			let Table = match Name.as_str() {
				"T" => Global,

				_ => {
					match Local.get(&Name) {
						Some(Each) => Each,

						None => {
							return Err(format!(
								"{Path}: local lexicon `{Name}` is not loaded"
							));
						},
					}
				},
			};

			let Pieces = From_Group(&Group);

			let Expanded = Bind::Expand(Table, &Pieces.Pieces, Provider)
				.map_err(|Why| {
					format!("{Path}: {Name}! at token {Start}: {Why}")
				})?;

			Output.extend(To_Stream(&Expanded));

			Index = End;

			continue;
		}

		if let Some((_, End)) = L_At(&Tokens, Index) {
			Index = End;

			continue;
		}

		match &Tokens[Index] {
			Pm_Tree::Group(Group) => {
				let Inner =
					Rewrite(Group.stream(), Local, Global, Path, Provider)?;

				let Delimiter = match Group.delimiter() {
					Pm_Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

					Pm_Delimiter::Brace => Pm_Delimiter::Brace,

					Pm_Delimiter::Bracket => Pm_Delimiter::Bracket,

					Pm_Delimiter::None => Pm_Delimiter::None,
				};

				let mut New = Pm_Group::new(Delimiter, Inner);

				New.set_span(Group.span());

				Output.extend(Some(Pm_Tree::Group(New)));
			},

			Each => Output.extend(Some(Each.clone())),
		}

		Index += 1;
	}

	Ok(Output)
}

/// Match a lexeme call starting at `Start`: returns `(start, end, name,
/// group)`.
fn Call_At(
	Tokens:&[Pm_Tree],

	Start:usize,

	Local:&BBTreeMap<String, Table>,
) -> Option<(usize, usize, String, Pm_Group)> {
	let mut Index = Start;

	let mut Name = match Tokens.get(Index) {
		Some(Pm_Tree::Ident(Each)) => Each.to_string(),

		_ => return None,
	};

	Index += 1;

	while matches!(Tokens.get(Index), Some(Pm_Tree::Punct(Each)) if Each.as_char() == ':')
		&& matches!(Tokens.get(Index + 1), Some(Pm_Tree::Punct(Each)) if Each.as_char() == ':')
	{
		let Some(Pm_Tree::Ident(Each)) = Tokens.get(Index + 2) else {
			break;
		};

		Name = Each.to_string();

		Index += 3;
	}

	let Is_Lexeme = Name == "T" || Local.contains_key(&Name);

	if !Is_Lexeme {
		return None;
	}

	let Bang = match Tokens.get(Index) {
		Some(Pm_Tree::Punct(Each)) if Each.as_char() == '!' => true,

		_ => false,
	};

	if !Bang {
		return None;
	}

	let Group = match Tokens.get(Index + 1) {
		Some(Pm_Tree::Group(Each)) => Each.clone(),

		_ => return None,
	};

	Some((Start, Index + 2, Name, Group))
}

/// Match `L! { ... }` at `Start`: returns `(start, end)`.
fn L_At(Tokens:&[Pm_Tree], Start:usize) -> Option<(usize, usize)> {
	let Is_L = matches!(&Tokens[Start], Pm_Tree::Ident(Each) if Each == "L");

	if !Is_L {
		return None;
	}

	let Bang = matches!(&Tokens.get(Start + 1), Some(Pm_Tree::Punct(Each)) if Each.as_char() == '!');

	let Group = matches!(&Tokens.get(Start + 2), Some(Pm_Tree::Group(_)));

	match Bang && Group {
		true => Some((Start, Start + 3)),

		false => None,
	}
}

/// Whether any lexeme macro call remains in a token stream.
fn Has_Lexeme(Stream:&Stream, Local:&BBTreeMap<String, Table>) -> bool {
	let Tokens:Vec<Pm_Tree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if Call_At(&Tokens, Index, Local).is_some() {
			return true;
		}

		if let Pm_Tree::Group(Group) = &Tokens[Index] {
			if Has_Lexeme(&Group.stream(), Local) {
				return true;
			}
		}

		Index += 1;
	}

	false
}
