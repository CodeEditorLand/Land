//! # Reactor::Codec::Shape::Parse::Parse_Param_Shapes: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Param_Shapes` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse the parameter list of a function type into parameter shapes.
pub(super) fn Fn(Inner: &str, Depth: usize) -> Vec<Shape> {
	let mut Shapes: Vec<Shape> = Vec::new();

	for Piece in Split_Top_Level(Inner, &[',']) {
		let Piece = Piece.trim();

		if Piece.is_empty() {
			continue;
		}

		// Rest marker: `...args: any[]`.
		let Piece =
			Piece.strip_prefix("...").map(str::trim_start).unwrap_or(Piece);

		let Type_Text = match Find_Top_Level_Colon(Piece) {
			Some(Colon) => Piece[Colon + 1..].trim(),

			None => Piece,
		};

		if Type_Text.is_empty() {
			Shapes.push(Shape::Unknown);
		} else {
			Shapes.push(Parse_At(Type_Text, Depth));
		}
	}

	Shapes
}


use super::Parse_At::Fn as Parse_At;
use super::Find_Top_Level_Colon::Fn as Find_Top_Level_Colon;
use super::Split_Top_Level::Fn as Split_Top_Level;

use super::super::Shape;
