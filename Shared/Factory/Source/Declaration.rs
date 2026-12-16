//! # Factory::Declaration: generic authored declarations
//!
//! ## What this is
//!
//! Parses `Declare! { Kind Name { Field: value, ... } }` blocks out of a
//! source file into owned `Declaration` records. Kinds and field names are
//! open: the consumer decides what they mean.
//!
//! ## Why it exists
//!
//! A program written in Factory should be able to state structured
//! declarations (an item, a flag, a binding, a table, any consumer-defined kind)
//! without Factory knowing any of those domain words. The declaration layer is
//! pure data; a provider or build adapter maps the records to the consumer's
//! own model.
//!
//! ## What it refuses
//!
//! - A block that is not `Kind Name { ... }`: refused with the expected shape.
//! - A field that is not `Name: value`: refused with the field position.
//! - Source with syntax errors: returned with the parser's first error.

use syntax::{
	AstNode, Edition, SourceFile, SyntaxKind,
	ast::MacroCall,
};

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

/// Every `Declare!` block in one source file, in source order.
pub fn All(Source:&str) -> Result<Vec<Declaration>, String> {
	let Parsed = SourceFile::parse(Source, Edition::Edition2024);

	if let Some(First) = Parsed.errors().first() {
		return Err(format!("syntax error: {First:?}"));
	}

	let Tree = Parsed.tree();

	let mut Output = Vec::new();

	for Node in Tree.syntax().descendants() {
		if Node.kind() != SyntaxKind::MACRO_CALL {
			continue;
		}

		let Some(Call) = MacroCall::cast(Node) else {
			continue;
		};

		let Some(Path) = Call.path() else {
			continue;
		};

		let Text = Path.syntax().text().to_string();

		let Last = Text.rsplit("::").next().unwrap_or("");

		if Last != "Declare" {
			continue;
		}

		let Some(Token_Tree) = Call.token_tree() else {
			continue;
		};

		let Some(Group) = Lexicon::Piece::From_Node(Token_Tree.syntax()) else {
			continue;
		};

		Output.push(Parse(&Group.Pieces)?);
	}

	Ok(Output)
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
