//! # Factory::Test::Support::Flags::ImplProvider: provider trait for the Flags fixture
//!
//! ## Contract
//!
//! - `Resolve`: `enabled` yields `true`, `boom` returns the offline error and
//!   every other key is unknown; `Watch`: `Feature.txt`.

impl Provider::ProviderProvider for SupportFlags {
	fn Resolve(&self, Key: &str) -> Result<Option<Vec<Piece>>, String> {
		match Key {
			"enabled" => Ok(Some(vec![Piece::Leaf(Leaf::Ident("true"))])),

			"boom" => Err(String::from("boom: provider offline")),

			_ => Ok(None),
		}
	}

	fn Watch(&self) -> Vec<String> { vec![String::from("Feature.txt")] }
}

use Factory::Provider::Provider;
use Lexical::Lexeme::Piece::{
	LexemePiece as Piece,
	Token::Leaf::TokenLeaf as Leaf,
};

use super::SupportFlags;
