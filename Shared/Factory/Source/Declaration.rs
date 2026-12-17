//! # Factory::Declaration: generic authored declarations
//!
//! ## What this is
//!
//! Parses `Declare! { Kind Name { Field: value, ... } }` blocks out of a
//! source string into owned `Declaration` records. Kinds and field names are
//! open: the consumer decides what they mean.
//!
//! ## Why it exists
//!
//! A program written in Factory should be able to state structured
//! declarations (an item, a flag, a binding, a table, any consumer-defined
//! kind) without Factory knowing any of those domain words. The declaration
//! layer is pure data; a provider or build adapter maps the records to the
//! consumer's own model.
//!
//! ## What it refuses
//!
//! - A block that is not `Kind Name { ... }`: refused with the expected shape.
//! - A field that is not `Name: value`: refused with the field position.
//! - Source that cannot be lexed as Rust tokens: returned with the lexer's
//!   message.

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};
use Lexicon::Piece::Piece;

/// One field of a declaration: a name and its literal/token text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
	pub Name:String,

	pub Value:String,
}

/// One authored declaration: an open kind, a name and its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
	pub Kind:String,

	pub Name:String,

	pub Field:Vec<Binding>,
}

/// Every `Declare!` block in one source string, in source order.
pub fn All(Source:&str) -> Result<Vec<Declaration>, String> {
	let Stream =
		Source.parse::<Stream>().map_err(|Why| format!("lex error: {Why}"))?;

	let mut Groups:Vec<Pm_Group> = Vec::new();

	Collect(&Stream, &mut Groups);

	let mut Output = Vec::new();

	for Group in Groups {
		let Compiled = Lexicon::Piece::From_Group(&Group);

		Output.push(Parse(&Compiled.Pieces)?);
	}

	Ok(Output)
}

/// One authored error declaration: the stable code, message key and extras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error_Declaration {
	/// The error enum variant name.
	pub Name:String,

	/// The stable `Land.Owner.Domain.Condition` code.
	pub Code:String,

	/// The kebab-case message id.
	pub Message:String,

	/// Every field as authored, including `Code` and `Message`.
	pub Field:Vec<Binding>,
}

/// Every `Declare! { Error Name { Code: ..., Message: ..., ... } }` block.
pub fn Errors(Source:&str) -> Result<Vec<Error_Declaration>, String> {
	let mut Out:Vec<Error_Declaration> = Vec::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Codes:Vec<String> = Vec::new();

	for Declaration in All(Source)? {
		if Declaration.Kind != "Error" {
			continue;
		}

		let Code = Unquote(
			&Declaration
				.Field
				.iter()
				.find(|Each| Each.Name == "Code")
				.map(|Each| Each.Value.clone())
				.ok_or_else(|| {
					format!("error `{}` needs `Code: ...`", Declaration.Name)
				})?,
		);

		let Message = Unquote(
			&Declaration
				.Field
				.iter()
				.find(|Each| Each.Name == "Message")
				.map(|Each| Each.Value.clone())
				.ok_or_else(|| {
					format!("error `{}` needs `Message: ...`", Declaration.Name)
				})?,
		);

		::Report::Message::Code(&Code)?;

		::Report::Message::Check(&Message)?;

		if Names.iter().any(|Each| Each == &Declaration.Name) {
			return Err(format!(
				"error `{}` is declared twice",
				Declaration.Name
			));
		}

		if Codes.iter().any(|Each| Each == &Code) {
			return Err(format!(
				"error code `{Code}` is declared twice"
			));
		}

		Names.push(Declaration.Name.clone());

		Codes.push(Code.clone());

		Out.push(Error_Declaration {
			Name:Declaration.Name,

			Code,

			Message,

			Field:Declaration.Field,
		});
	}

	Ok(Out)
}

/// Strip one pair of surrounding quotes from a declaration literal.
fn Unquote(Value:&str) -> String {
	let Trimmed = Value.trim();

	match Trimmed.strip_prefix('"').and_then(|Each| Each.strip_suffix('"')) {
		Some(Inner) => Inner.to_string(),

		None => Trimmed.to_string(),
	}
}

/// Parse one `Kind Name { Field: value, ... }` body.
pub fn Parse(Pieces:&[Piece]) -> Result<Declaration, String> {
	let Significant:Vec<&Piece> = Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Kind = match Significant.first() {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.clone(),

		_ => {
			return Err(String::from(
				"declaration must start with `Kind Name { ... }`",
			));
		},
	};

	let Name = match Significant.get(1) {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.clone(),

		_ => {
			return Err(String::from(
				"declaration must start with `Kind Name { ... }`",
			));
		},
	};

	let Group = match Significant.get(2) {
		Some(Piece::Group(Group)) => Group,

		_ => {
			return Err(format!(
				"declaration `{Kind} {Name}` needs a `{{ ... }}` body"
			));
		},
	};

	let Field = Parse_Fields(&Group.Pieces)?;

	Ok(Declaration { Kind, Name, Field })
}

/// Parse comma-separated `Name: value` fields inside the braces.
fn Parse_Fields(Pieces:&[Piece]) -> Result<Vec<Binding>, String> {
	let mut Field = Vec::new();

	let mut Index = 0usize;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Index += 1;
			},

			Piece::Leaf(Leaf) if Leaf.Is_Ident() => {
				let Name = Leaf.Text.clone();

				Index += 1;

				while Index < Pieces.len() {
					match &Pieces[Index] {
						Piece::Leaf(Leaf) if Leaf.Trivia() => Index += 1,

						_ => break,
					}
				}

				let Colon = match Pieces.get(Index) {
					Some(Piece::Leaf(Leaf)) if Leaf.Text == ":" => true,

					_ => false,
				};

				if !Colon {
					return Err(format!(
						"declaration field `{Name}` must be `Name: value`"
					));
				}

				Index += 1;

				let mut Value:Vec<Piece> = Vec::new();

				while Index < Pieces.len() {
					match &Pieces[Index] {
						Piece::Leaf(Leaf) if Leaf.Text == "," => {
							Index += 1;

							break;
						},

						Each => {
							Value.push(Each.clone());

							Index += 1;
						},
					}
				}

				let Text = Lexicon::Render::Text(&Value).trim().to_string();

				if Text.is_empty() {
					return Err(format!(
						"declaration field `{Name}` has no value"
					));
				}

				Field.push(Binding { Name, Value:Text });
			},

			_ => {
				return Err(format!(
					"declaration field at piece {Index} must start with a name"
				));
			},
		}
	}

	Ok(Field)
}

/// Collect every `Declare ! { ... }` group in a token stream.
fn Collect(Stream:&Stream, Output:&mut Vec<Pm_Group>) {
	let Tokens:Vec<TokenTree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Is_Declare = matches!(&Tokens[Index], TokenTree::Ident(Each) if Each == "Declare");

		if Is_Declare && Index + 2 < Tokens.len() {
			let Bang = matches!(&Tokens[Index + 1], TokenTree::Punct(Each) if Each.as_char() == '!');

			if Bang {
				if let TokenTree::Group(Group) = &Tokens[Index + 2] {
					Output.push(Group.clone());

					Index += 3;

					continue;
				}
			}
		}

		if let TokenTree::Group(Group) = &Tokens[Index] {
			Collect(&Group.stream(), Output);
		}

		Index += 1;
	}
}
