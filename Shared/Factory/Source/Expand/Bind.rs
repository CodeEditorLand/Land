//! # Factory::Expand::Bind: resolve build-time `Bind("key")` calls
//!
//! ## What this is
//!
//! Detects a whole-call `Bind("key")` and asks the `Provider` for its token
//! pieces before falling back to `Lexicon::Table::Expand`.
//!
//! ## Why it exists
//!
//! Build-time values are the one place expansion leaves the static lexicon;
//! keeping the key parser and provider lookup separate leaves `Expand` as the
//! token-stream rewriter.
//!
//! ## What it refuses
//!
//! - A malformed `Bind` call: refused with the expected string-literal shape.
//! - An unknown key: refused by key when the provider returns `Ok(None)`.

use Lexicon::Piece::{Delimiter, Leaf, Piece};

use Lexicon::Table::Table;

use crate::Provider::Provider;

/// Expand one lexeme call, resolving a whole-call `Bind("key")` through the
/// provider first.
pub(crate) fn Expand(
	Table:&Table,

	Pieces:&[Piece],

	Provider:&dyn Provider,
) -> Result<Vec<Piece>, String> {

	if let Some(Key) = Key(Pieces)? {
		return match Provider.Resolve(&Key)? {
			Some(Value) => Ok(Value),

			None => Err(format!("no provider value for `Bind(\"{Key}\")`")),
		};
	}

	Table.Expand(Pieces)
}

/// Extract the key from a whole-call `Bind("key")`, if that is the call.
fn Key(Pieces:&[Piece]) -> Result<Option<String>, String> {

	let Significant:Vec<&Piece> = Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Name = match Significant.first() {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.as_str(),

		_ => return Ok(None),
	};

	if Name != "Bind" {
		return Ok(None);
	}

	let Group = match Significant.get(1) {
		Some(Piece::Group(Group))

			if matches!(Group.Delimiter, Delimiter::Parenthesis) =>
		{
			Group
		},

		_ => {
			return Err(String::from(
				"`Bind` expects one parenthesised string key",
			));
		},
	};

	let Inner:Vec<&Piece> = Group
		.Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Text = match Inner.as_slice() {
		[Piece::Leaf(Leaf)] if Leaf.Is_Literal() => Leaf.Text.as_str(),

		_ => {
			return Err(String::from("`Bind` expects one string literal key"));
		},
	};

	let Key = Text
		.strip_prefix('"')
		.and_then(|Each| Each.strip_suffix('"'))
		.ok_or_else(|| String::from("`Bind` expects a string literal key"))?;

	Ok(Some(Key.to_string()))
}
