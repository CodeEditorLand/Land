//! # Factory::Declaration::ParseFields: parse declaration fields
//!
//! ## Contract
//!
//! - `Fn(<Pieces>) -> Result<Vec<Binding::DeclarationBinding>, String>`: parses
//!   comma-separated `Name: value` fields inside the braces.
//! - A field not `Name: value` MUST be refused with its position.
//!
//! ## Limits
//!
//! - A field with no value is refused naming the field.

/// Parse comma-separated `Name: value` fields inside the braces.
pub(super) fn Fn(
	Pieces: &[Piece],
) -> Result<Vec<super::Binding::DeclarationBinding>, String> {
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

				if !(match Pieces.get(Index) {
					Some(Piece::Leaf(Leaf)) if Leaf.Text == ":" => true,

					_ => false,
				}) {
					return Err(format!(
						"declaration field `{Name}` must be `Name: value`"
					));
				}

				Index += 1;

				let mut Value: Vec<Piece> = Vec::new();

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

				let Text = Lexical::Lexeme::Render::Text::Fn(&Value)
					.trim()
					.to_string();

				if Text.is_empty() {
					return Err(format!(
						"declaration field `{Name}` has no value"
					));
				}

				Field.push(super::Binding::DeclarationBinding {
					Name,
					Value: Text,
				});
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

use Lexical::Lexeme::Piece::LexemePiece as Piece;
